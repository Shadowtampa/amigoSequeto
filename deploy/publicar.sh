#!/usr/bin/env bash
# Builda a imagem nesta máquina e publica na VPS. Uso: deploy/publicar.sh [host-ssh]
set -euo pipefail
cd "$(dirname "$0")/.."
host="${1:-oracle}"
dir=apps/amigosequeto

ssh "$host" "test -f $dir/.env" || { echo "Falta o .env na VPS. Rode antes: deploy/primeira-vez.sh $host" >&2; exit 1; }

docker build -t amigosequeto:latest .
echo "Enviando a imagem..."
docker save amigosequeto:latest | gzip | ssh "$host" 'gunzip | docker load'
scp -q compose.yml "$host:$dir/compose.yml"
scp -q deploy/infra/compose.yml deploy/infra/Caddyfile "$host:apps/infra/"
scp -q deploy/backup.sh "$host:$dir/backup.sh"
ssh "$host" "docker network inspect web >/dev/null 2>&1 || docker network create web >/dev/null
  cd ~/$dir && docker compose up -d --no-build
  cd ~/apps/infra && docker compose up -d && docker compose exec -T caddy caddy reload --config /etc/caddy/Caddyfile
  docker image prune -f >/dev/null"
echo "Publicado. Confira: https://amigosequeto.lugom.dev/up"
