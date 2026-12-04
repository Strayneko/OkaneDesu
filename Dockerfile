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
    cargo build --release && cp target/release/myfinance /usr/local/bin/myfinance

FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates \
    && rm -rf /var/lib/apt/lists/* \
    && useradd --system --home /app app
WORKDIR /app
COPY --from=server /usr/local/bin/myfinance /usr/local/bin/myfinance
COPY --from=assets /app/public ./public
COPY resources/views ./resources/views
RUN mkdir -p storage && chown app storage
USER app
ENV APP_ENV=production SERVER_HOST=0.0.0.0 SERVER_PORT=8000
EXPOSE 8000
CMD ["myfinance"]
