FROM rust:1-trixie AS build
WORKDIR /app
# Dependencies first, so a code change does not rebuild all of them
COPY Cargo.toml Cargo.lock ./
RUN mkdir src && echo "fn main() {}" > src/main.rs && touch src/lib.rs && cargo build --release && rm -rf src
COPY build.rs ./
COPY database ./database
COPY src ./src
RUN touch src/main.rs src/lib.rs && cargo build --release

FROM debian:trixie-slim
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates curl && rm -rf /var/lib/apt/lists/* \
    && useradd --uid 10001 --create-home app
WORKDIR /app
COPY --from=build /app/target/release/amigo-sequeto ./amigo-sequeto
COPY public ./public
COPY resources ./resources
RUN mkdir -p storage/app/public storage/app/private storage/logs && chown -R app:app storage
USER app
ENV SERVER_HOST=0.0.0.0 SERVER_PORT=8000
EXPOSE 8000
HEALTHCHECK --interval=30s --timeout=5s --start-period=15s CMD curl -fsS -H "Host: $(echo "$APP_URL" | sed -E 's#https?://([^/:]+).*#\1#')" http://127.0.0.1:8000/up || exit 1
CMD ["sh", "-c", "./amigo-sequeto migrate --force && exec ./amigo-sequeto"]
