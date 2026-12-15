# syntax=docker/dockerfile:1

FROM rust:1.95-bookworm AS builder

WORKDIR /app

COPY Cargo.toml Cargo.lock ./

RUN mkdir src \
    && echo 'fn main() {}' > src/main.rs \
    && cargo build --release --locked

COPY src ./src
COPY static ./static

RUN touch src/main.rs \
    && cargo build --release --locked

FROM debian:bookworm-slim AS runtime

RUN groupadd --system --gid 10001 amigo \
    && useradd --system --uid 10001 --gid amigo --home-dir /data --shell /usr/sbin/nologin amigo \
    && mkdir -p /data \
    && chown amigo:amigo /data

WORKDIR /data

COPY --from=builder /app/target/release/amigo-invisible /usr/local/bin/amigo-invisible

ENV BIND_ADDR=0.0.0.0:3000
EXPOSE 3000

USER amigo

CMD ["amigo-invisible"]
