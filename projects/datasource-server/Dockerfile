FROM rust:bookworm AS builder
WORKDIR /workspace
COPY . .
RUN cargo build --locked --release -p datasource-server --bin datasource-server

FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates && rm -rf /var/lib/apt/lists/* && useradd --create-home --uid 10001 app
COPY --from=builder /workspace/target/release/datasource-server /usr/local/bin/datasource-server
USER 10001
ENV BIND_ADDR=0.0.0.0:8080
EXPOSE 8080
ENTRYPOINT ["/usr/local/bin/datasource-server"]
