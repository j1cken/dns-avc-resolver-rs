FROM rust:alpine AS builder

RUN apk add --no-cache musl-dev

WORKDIR /app

# Cache dependency compilation separately from source changes
COPY Cargo.toml Cargo.lock ./
RUN mkdir src && echo 'fn main(){}' > src/main.rs && \
    cargo build --release && \
    rm -rf src

COPY src ./src
# Touch main.rs so cargo detects the source change
RUN touch src/main.rs && cargo build --release

FROM alpine:latest

RUN addgroup -S app && adduser -S app -G app

COPY --from=builder /app/target/release/dns-avc-resolver-rs /usr/local/bin/dns-avc-resolver-rs

USER app

EXPOSE 3000

ENTRYPOINT ["/usr/local/bin/dns-avc-resolver-rs"]
