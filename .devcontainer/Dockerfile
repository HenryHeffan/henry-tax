# Sandbox for people and agents working on henry-tax.
# Everything here downloads at build time, before the network limits apply.
FROM ghcr.io/astral-sh/uv:latest AS uv

FROM node:22-bookworm

RUN apt-get update && apt-get install -y --no-install-recommends \
      build-essential ca-certificates curl dnsutils gh git iptables jq less \
      pkg-config poppler-utils procps qpdf ripgrep sudo \
    && npx --yes playwright install-deps chromium \
    && rm -rf /var/lib/apt/lists/*

ENV PLAYWRIGHT_BROWSERS_PATH=/opt/playwright
RUN npx --yes playwright@1.66.1 install chromium

# Claude Code. Rebuild the container to update it.
RUN npm install -g @anthropic-ai/claude-code@latest

# Python, used only for comparing results with other tax engines.
COPY --from=uv /uv /uvx /usr/local/bin/

# The outbound proxy runs as its own user, the only one allowed on the network.
RUN useradd --system --no-create-home --shell /usr/sbin/nologin egress
COPY egress-proxy.mjs allowed-hosts.txt /opt/sandbox/
COPY start-sandbox.sh /usr/local/sbin/start-sandbox
RUN chmod 0755 /usr/local/sbin/start-sandbox \
    && chmod -R a+rX,go-w /opt/sandbox \
    && echo 'node ALL=(root) NOPASSWD: /usr/local/sbin/start-sandbox ""' > /etc/sudoers.d/sandbox \
    && chmod 0440 /etc/sudoers.d/sandbox

# Folders that become volumes must already belong to the node user.
RUN install -d -o node -g node /home/node/.claude /home/node/target /workspace

USER node
ENV PATH=/home/node/.cargo/bin:/home/node/.local/bin:$PATH

RUN curl --proto '=https' --tlsv1.2 -fsSL https://sh.rustup.rs \
      | sh -s -- -y --profile minimal \
          --default-toolchain 1.101.0 \
          --component clippy,rustfmt,rust-src,rust-analyzer,llvm-tools \
          --target wasm32-unknown-unknown
RUN curl --proto '=https' --tlsv1.2 -fsSL \
      https://raw.githubusercontent.com/cargo-bins/cargo-binstall/main/install-from-binstall-release.sh | bash \
    && cargo binstall --no-confirm --locked \
      cargo-nextest cargo-deny cargo-insta cargo-llvm-cov cargo-mutants wasm-bindgen-cli
RUN uv python install 3.12

WORKDIR /workspace
