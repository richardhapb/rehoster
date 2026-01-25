FROM rust:slim-bullseye AS builder
WORKDIR /app
COPY . .
RUN cargo build --release

FROM debian:bullseye-slim
WORKDIR /app

COPY --from=builder /app/target/release/rehoster /usr/local/bin/rehoster

EXPOSE 10000

CMD ["rehoster", "proxy"]
