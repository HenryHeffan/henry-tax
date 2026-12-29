// A small HTTPS proxy that connects only to hosts in allowed-hosts.txt.
// It passes encrypted traffic through and never decrypts it.
import { readFileSync } from "node:fs";
import http from "node:http";
import net from "node:net";

const listFile = process.argv[2];
const port = Number(process.argv[3] ?? 3128);

const entries = readFileSync(listFile, "utf8")
  .split("\n")
  .map((line) => line.replace(/#.*/, "").trim().toLowerCase())
  .filter(Boolean);
const exact = new Set(entries.filter((e) => !e.startsWith("*.")));
const suffixes = entries.filter((e) => e.startsWith("*.")).map((e) => e.slice(1));

const allowed = (host) =>
  exact.has(host) || suffixes.some((s) => host.length > s.length && host.endsWith(s));

const server = http.createServer((_req, res) => {
  res.writeHead(403, { "content-type": "text/plain" });
  res.end("This sandbox allows HTTPS only.\n");
});

server.on("connect", (req, client, head) => {
  client.on("error", () => client.destroy());
  const match = /^([a-z0-9.-]+):(\d+)$/i.exec(req.url ?? "");
  const host = match?.[1].toLowerCase();
  if (!match || match[2] !== "443" || !allowed(host)) {
    console.log(`blocked ${JSON.stringify(req.url)}`);
    client.end(
      "HTTP/1.1 403 Forbidden\r\ncontent-type: text/plain\r\nconnection: close\r\n\r\n" +
        "Host is not in .devcontainer/allowed-hosts.txt\n",
    );
    return;
  }
  const upstream = net.connect({ host, port: 443, autoSelectFamily: true });
  let open = false;
  upstream.on("connect", () => {
    open = true;
    client.write("HTTP/1.1 200 Connection Established\r\n\r\n");
    if (head.length) upstream.write(head);
    upstream.pipe(client);
    client.pipe(upstream);
  });
  upstream.on("error", (error) => {
    console.log(`failed ${host}: ${error.code ?? error.message}`);
    if (open) client.destroy();
    else client.end("HTTP/1.1 502 Bad Gateway\r\nconnection: close\r\n\r\n");
  });
  client.on("close", () => upstream.destroy());
});

server.listen(port, "127.0.0.1", () => console.log(`listening on ${port}`));
