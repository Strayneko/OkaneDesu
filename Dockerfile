# syntax=docker/dockerfile:1

FROM oven/bun:1 AS assets
WORKDIR /app
COPY package.json bun.lock ./
RUN bun install --frozen-lockfile
COPY . .
RUN bun run build

FROM rust:1-bookworm AS server
WORKDIR /app
COPY . .
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/app/target \
    cargo build --release && cp target/release/okanedesu /usr/local/bin/okanedesu

FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates curl \
    && rm -rf /var/lib/apt/lists/* \
    && useradd --system --home /app app
WORKDIR /app
COPY --from=server /usr/local/bin/okanedesu /usr/local/bin/okanedesu
COPY --from=assets /app/public ./public
COPY resources/views ./resources/views
RUN mkdir -p storage && chown app storage
USER app
ENV APP_ENV=production SERVER_HOST=0.0.0.0 SERVER_PORT=8000
EXPOSE 8000
# /up answers before any middleware, so probing by IP isn't refused by the APP_URL host check.
HEALTHCHECK --interval=15s --timeout=3s --start-period=20s --retries=3 \
    CMD curl -fsS "http://127.0.0.1:${SERVER_PORT}/up" > /dev/null || exit 1
CMD ["okanedesu"]
