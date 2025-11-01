FROM rust:slim-bullseye AS builder
WORKDIR /app
COPY . .
RUN cargo build --release

FROM debian:bullseye-slim
WORKDIR /app

RUN apt-get update && apt-get install -y \
    iptables \
    && rm -rf /var/lib/apt/lists/*

COPY --from=builder /app/target/release/rehoster /usr/local/bin/rehoster
COPY docker-entrypoint.sh /usr/local/bin/
RUN chmod +x /usr/local/bin/docker-entrypoint.sh

EXPOSE 9999

ENTRYPOINT ["/usr/local/bin/docker-entrypoint.sh"]
CMD ["rehoster", "proxy"]
