#!/bin/bash
# Limits the container's network. Runs as root each time the container starts.
# Only the "egress" user may leave the container, and only the proxy runs as it.
set -euo pipefail
export PATH=/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin
unset HTTPS_PROXY https_proxy NO_PROXY no_proxy NODE_OPTIONS || true

PORT=3128
LOG=/var/log/egress-proxy.log

limit() {  # limit iptables|ip6tables
  local t=$1
  "$t" -P OUTPUT DROP
  "$t" -F OUTPUT
  "$t" -A OUTPUT -o lo -j ACCEPT
  "$t" -A OUTPUT -m conntrack --ctstate ESTABLISHED,RELATED -j ACCEPT
  "$t" -A OUTPUT -p udp --dport 53 -m owner --uid-owner egress -j ACCEPT
  "$t" -A OUTPUT -p tcp --dport 53 -m owner --uid-owner egress -j ACCEPT
  "$t" -A OUTPUT -p tcp --dport 443 -m owner --uid-owner egress -j ACCEPT
  "$t" -A OUTPUT -j REJECT
}

limit iptables
if grep -q . /proc/net/if_inet6 2>/dev/null; then limit ip6tables; fi

if ! pgrep -u egress -f egress-proxy.mjs >/dev/null; then
  setsid runuser -u egress -- node /opt/sandbox/egress-proxy.mjs \
    /opt/sandbox/allowed-hosts.txt "$PORT" >"$LOG" 2>&1 </dev/null &
fi
chmod 0644 "$LOG" 2>/dev/null || true
for _ in $(seq 50); do
  if (exec 3<>"/dev/tcp/127.0.0.1/$PORT") 2>/dev/null; then break; fi
  sleep 0.1
done

[ "${1:-}" = "--no-check" ] && exit 0

proxy=http://127.0.0.1:$PORT
if curl -sS -m 5 -o /dev/null https://example.com 2>/dev/null; then
  echo "SANDBOX FAILED: direct network access still works"; exit 1
fi
if curl -sS -m 5 -o /dev/null -x "$proxy" https://example.com 2>/dev/null; then
  echo "SANDBOX FAILED: the proxy allows hosts that aren't listed"; exit 1
fi
if ! curl -sS -m 15 -o /dev/null -x "$proxy" https://api.github.com/zen; then
  echo "SANDBOX FAILED: allowed hosts can't be reached. See $LOG"; exit 1
fi
echo "Sandbox ready: only hosts in allowed-hosts.txt can be reached."
