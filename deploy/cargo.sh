#!/usr/bin/env bash
# Roda cargo dentro do Docker com um Postgres descartável. Uso: deploy/cargo.sh 'cargo test'
set -euo pipefail
root=$(cd "$(dirname "$0")/.." && pwd)
cache="${XDG_CACHE_HOME:-$HOME/.cache}/amigosequeto"
mkdir -p "$cache/cargo" "$cache/target"

docker image inspect sequeto-rust-tools >/dev/null 2>&1 \
  || printf 'FROM rust:1-trixie\nRUN rustup component add clippy rustfmt\n' | docker build -t sequeto-rust-tools -
docker network inspect sequeto-test >/dev/null 2>&1 || docker network create sequeto-test >/dev/null
docker inspect sequeto-test-db >/dev/null 2>&1 || docker run -d --name sequeto-test-db --network sequeto-test \
  -e POSTGRES_PASSWORD=test -e POSTGRES_DB=sequeto_test postgres:17-alpine >/dev/null
docker start sequeto-test-db >/dev/null
until docker exec sequeto-test-db pg_isready -q -h 127.0.0.1; do :; done

exec docker run --rm --network sequeto-test -u "$(id -u):$(id -g)" \
  -e CARGO_HOME=/cargo -e CARGO_TARGET_DIR=/target -e HOME=/tmp \
  -e DB_CONNECTION=postgres -e DATABASE_URL=postgres://postgres:test@sequeto-test-db:5432/sequeto_test \
  -e APP_KEY=base64:MDEyMzQ1Njc4OWFiY2RlZjAxMjM0NTY3ODlhYmNkZWY= \
  -v "$cache/cargo:/cargo" -v "$cache/target:/target" -v "$root:/app" -w /app sequeto-rust-tools bash -c "$*"
