# The site, built and served: `docker build -t frus-website .` then `docker run -p 8080:80 frus-website`.
#
# 1. The playground's preview and the New Year card, frus built for the browser, against frus's `FRUS_REF`.
# 2. The site, with the docs copied from that same checkout of frus.
# 3. nginx serving the static files.

ARG FRUS_REF=master

FROM rust:1-bookworm AS playground
ARG FRUS_REF
RUN rustup target add wasm32-unknown-unknown \
 && cargo install wasm-bindgen-cli --version 0.2.129 --locked
# frus beside the site, where the playground's path dependencies expect it.
RUN git clone --depth 1 --branch "$FRUS_REF" https://github.com/frus-rs/frus.git /src/frus
COPY playground /src/frus-website/playground
COPY greeting /src/frus-website/greeting
WORKDIR /src/frus-website/playground
RUN cargo build --lib --target wasm32-unknown-unknown --profile web-release \
 && wasm-bindgen --target web --no-typescript --out-dir /out/pkg \
      target/wasm32-unknown-unknown/web-release/frus_playground.wasm
WORKDIR /src/frus-website/greeting
RUN cargo build --lib --target wasm32-unknown-unknown --profile web-release \
 && wasm-bindgen --target web --no-typescript --out-dir /out/greeting-pkg \
      target/wasm32-unknown-unknown/web-release/frus_greeting.wasm

FROM node:22-bookworm-slim AS site
# git: the example downloads are packed from a frus release tag (scripts/package-examples.mjs).
RUN apt-get update && apt-get install -y --no-install-recommends git ca-certificates \
 && rm -rf /var/lib/apt/lists/*
WORKDIR /src/frus-website
COPY package.json package-lock.json ./
RUN npm ci --no-audit --no-fund
COPY . .
COPY --from=playground /src/frus /src/frus
COPY --from=playground /out/pkg static/playground-app/pkg
COPY --from=playground /out/greeting-pkg static/greeting-app/pkg
# Their loading progress needs the wasm's real size: the server sends it compressed.
RUN for app in playground greeting; do \
      size=$(stat -c %s static/$app-app/pkg/frus_${app}_bg.wasm) \
   && sed -i "s|^\( *\)<body>$|\1<body data-wasm-bytes=\"$size\">|" static/$app-app/index.html \
   || exit 1; \
    done
# The docs sync reads the checkout above, not the network. Then each large file is compressed
# ahead of time, more tightly than the server would on the fly.
RUN FRUS_REPO=/src/frus npm run build && node scripts/precompress.mjs build

FROM nginx:1.27-alpine
COPY deploy/nginx.conf /etc/nginx/conf.d/default.conf
COPY --from=site /src/frus-website/build /usr/share/nginx/html
EXPOSE 80
# The host sends traffic to a new container once this answers, and keeps the old one until then.
HEALTHCHECK --interval=10s --timeout=3s --start-period=5s --retries=3 \
  CMD wget -q -O /dev/null http://127.0.0.1/ || exit 1
