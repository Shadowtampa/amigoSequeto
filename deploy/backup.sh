#!/usr/bin/env bash
# Roda na VPS: guarda o banco e as fotos, mantendo 14 dias.
set -euo pipefail
umask 077
cd "$(dirname "$0")"
dia=$(date +%F)
docker compose exec -T db pg_dump -U sequeto sequeto | gzip > "backups/banco-$dia.sql.gz"
docker compose exec -T app tar -C /app/storage/app -czf - public > "backups/fotos-$dia.tar.gz"
find backups -name '*.gz' -mtime +14 -delete
echo "Backup de $dia feito."
