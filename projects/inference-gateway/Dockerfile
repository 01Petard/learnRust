FROM rust:bookworm AS builder
WORKDIR /workspace
COPY . .
RUN cargo build --locked --release -p inference-gateway --bin inference-gateway

FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates && rm -rf /var/lib/apt/lists/* && useradd --create-home --uid 10001 app
COPY --from=builder /workspace/target/release/inference-gateway /usr/local/bin/inference-gateway
USER 10001
ENV BIND_ADDR=0.0.0.0:8080
EXPOSE 8080
ENTRYPOINT ["/usr/local/bin/inference-gateway"]
