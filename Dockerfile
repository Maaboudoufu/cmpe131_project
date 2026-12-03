# build
FROM rust:1.99 AS builder
WORKDIR /app
COPY ./ /app
RUN cargo build --release

# runtime

FROM debian:trixie-slim
WORKDIR /app
COPY --from=builder /app/target/release/learnswap /usr/local/bin/learnswap
COPY --from=builder /app/static ./static
RUN mkdir -p /app/data
VOLUME ["/app/data"]
EXPOSE 3000
CMD ["/usr/local/bin/learnswap"]
