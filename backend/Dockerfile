FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y ca-certificates curl && rm -rf /var/lib/apt/lists/*
WORKDIR /app
COPY target/release/backend ./backend
RUN mkdir -p uploads config
EXPOSE 3000
ENV CONFIG_DIR=/app/config
CMD ["./backend"]
