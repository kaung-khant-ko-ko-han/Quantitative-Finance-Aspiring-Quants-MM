FROM rust:1.81-slim AS builder
WORKDIR /app
COPY . .
RUN cargo build --release -p qrsdk

FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y ca-certificates && rm -rf /var/lib/apt/lists/*
COPY --from=builder /app/target/release/qrsdk /usr/local/bin/qrsdk
COPY --from=builder /app/target/release/qrsdk-tui /usr/local/bin/qrsdk-tui
EXPOSE 8080
ENTRYPOINT ["qrsdk"]
