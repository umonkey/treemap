# Build the production image for the OSM sync bot.

#############################
# PHASE 1: build the bot.
#############################

FROM docker.io/library/rust:1.97-bookworm AS builder
RUN apt-get update && apt-get install -y libssl-dev pkg-config

WORKDIR /app
COPY Cargo.toml Cargo.lock ./

# STEP 1: build only dependencies.
RUN mkdir src && echo "fn main() {}" > src/main.rs
RUN cargo build --release
RUN rm -rf src

# STEP 2: build the application.
COPY src src
COPY dev dev
RUN touch src/main.rs
RUN cargo build --release && \
    cp target/release/osm-bot /app/osm-bot-bin


#############################
# PHASE 2: build the final image.
#############################

FROM docker.io/library/debian:bookworm-slim
LABEL maintainer="hex@umonkey.net"
LABEL org.opencontainers.image.source=https://github.com/umonkey/treemap
LABEL org.opencontainers.image.description="OpenStreetMap synchronisation bot for Trees of Yerevan."

RUN apt-get update && \
    apt-get install -y ca-certificates procps sqlite3 && \
    rm -rf /var/lib/apt/lists/*

WORKDIR /app

COPY --from=builder /app/osm-bot-bin bin/osm-bot
COPY dev/schema.sql dev/schema.sql
COPY osm-bot.yaml.dist osm-bot.yaml

ENV RUST_LOG=info \
    OSM_BOT_CONFIG=/app/osm-bot.yaml

HEALTHCHECK --interval=60s --timeout=10s --start-period=60s --retries=3 \
  CMD ["/app/bin/osm-bot", "status"]

CMD ["/app/bin/osm-bot", "run"]
