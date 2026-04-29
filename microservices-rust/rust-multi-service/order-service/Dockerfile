FROM rust:1.75-slim AS builder
WORKDIR /app
COPY . .
RUN cargo build --release
EXPOSE 8094
CMD ["./target/release/order-service"]
