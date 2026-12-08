#!/usr/bin/env bash
# Prepara a VPS uma única vez: pastas, .env com segredos novos, swap e backup diário.
# Uso: deploy/primeira-vez.sh [host-ssh]
set -euo pipefail
cd "$(dirname "$0")/.."
host="${1:-oracle}"

read -rp "Usuário do organizador: " usuario
read -rsp "Senha do organizador (sem aspas simples): " senha; echo
[ -n "$usuario" ] && [ ${#senha} -ge 8 ] || { echo "Usuário vazio ou senha com menos de 8 caracteres." >&2; exit 1; }
case "$senha" in *\'*) echo "A senha não pode ter aspas simples." >&2; exit 1 ;; esac

ssh "$host" 'mkdir -p apps/amigosequeto/backups apps/infra'
if ssh "$host" 'test -f apps/amigosequeto/.env'; then
  echo "Já existe um .env na VPS: não vou sobrescrever."
else
  {
    sed -e "s|^APP_KEY=.*|APP_KEY=base64:$(openssl rand -base64 32)|" \
        -e "s|^POSTGRES_PASSWORD=.*|POSTGRES_PASSWORD=$(openssl rand -hex 24)|" \
        -e '/^COORDENADOR_/d' .env.example
    printf "COORDENADOR_USUARIO='%s'\nCOORDENADOR_SENHA='%s'\n" "$usuario" "$senha"
  } | ssh "$host" 'umask 077; cat > apps/amigosequeto/.env'
fi

ssh "$host" 'set -e
  if ! swapon --show | grep -q .; then
    sudo fallocate -l 2G /swapfile && sudo chmod 600 /swapfile && sudo mkswap /swapfile >/dev/null && sudo swapon /swapfile
    echo "/swapfile none swap sw 0 0" | sudo tee -a /etc/fstab >/dev/null
  fi
  linha="15 3 * * * bash \$HOME/apps/amigosequeto/backup.sh >> \$HOME/apps/amigosequeto/backups/backup.log 2>&1"
  (crontab -l 2>/dev/null | grep -v amigosequeto/backup.sh || true; echo "$linha") | crontab -'

echo "Pronto. Falta só: registro A no DNS e portas 80/443 na Security List da Oracle (veja o README)."
