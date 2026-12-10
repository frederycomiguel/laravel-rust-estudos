FROM rust:1-bookworm AS build
WORKDIR /app
COPY Cargo.toml Cargo.lock* ./
RUN mkdir src && echo 'fn main() {}' > src/main.rs && cargo build --release && rm -rf src target/release/carga-axum* target/release/deps/carga_axum* target/release/.fingerprint/carga-axum*
COPY src ./src
RUN touch src/main.rs && cargo build --release

FROM debian:bookworm-slim
COPY --from=build /app/target/release/carga-axum /usr/local/bin/carga-axum
EXPOSE 8000
USER nobody
CMD ["carga-axum"]
