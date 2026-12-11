FROM rust:1-slim-bookworm AS build
WORKDIR /src
COPY . .
RUN cargo build --release -p subnet-server

FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates curl && rm -rf /var/lib/apt/lists/*
COPY --from=build /src/target/release/subnet-server /usr/local/bin/subnet-server
ENV PORT=8080 UPDATES_DIR=/data/updates
EXPOSE 8080
CMD ["subnet-server"]
