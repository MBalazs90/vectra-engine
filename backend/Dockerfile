FROM rust:1-bookworm AS builder
WORKDIR /build
COPY Cargo.toml Cargo.lock ./
RUN mkdir src && echo "fn main(){}" > src/main.rs && cargo build --release 2>/dev/null; rm -rf src
COPY src/ src/
RUN touch src/main.rs && cargo build --release

FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y ca-certificates curl && rm -rf /var/lib/apt/lists/*
WORKDIR /app
COPY --from=builder /build/target/release/backend ./backend
RUN mkdir -p config
EXPOSE 3000
ENV CONFIG_DIR=/app/config
# Create /data/uploads on EFS at startup, then symlink so the app finds it at ./uploads
CMD ["sh", "-c", "mkdir -p /data/uploads && ln -sfn /data/uploads /app/uploads && exec ./backend"]
