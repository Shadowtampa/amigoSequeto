# Amigo Sequeto 🎁

Sorteio de amigo secreto da família: PWA feita com [Laravel Rust](https://laravel.com/rust/docs/0.x) e Postgres.

- Domínio e regras: [`CONTEXT.md`](CONTEXT.md)
- Decisões: [`docs/adr/`](docs/adr/)

## Como usar

1. Entre em **Sou o organizador**.
2. Crie os **Grupos** (casais, famílias) e cadastre as **Pessoas** (foto, WhatsApp, ideias de presente).
3. Crie o evento, marque os participantes, salve e **sorteie**.
4. Envie o link de cada um pelo WhatsApp. Cadastre-se também, se for participar.

## Rodar na sua máquina (só precisa de Docker)

```bash
cp .env.example .env   # preencha; para local use APP_ENV=local e APP_URL=http://localhost:8090
docker network create web 2>/dev/null || true
docker compose -f compose.yml -f compose.local.yml up -d --build
```

Abra http://localhost:8090. `APP_KEY`: `echo "base64:$(openssl rand -base64 32)"`.

## Brincar com o código

```bash
deploy/cargo.sh 'cargo test'
deploy/cargo.sh 'cargo fmt && cargo clippy --all-targets -- -D warnings'
```

O script roda o `cargo` dentro do Docker, com um Postgres descartável. Nada de Rust instalado na máquina.
A documentação da versão exata do framework vem dentro do crate `laravel-rust`, na pasta `docs/`.

## Publicar

```bash
deploy/primeira-vez.sh oracle   # uma vez só: .env, swap, backup diário
deploy/publicar.sh oracle       # a cada mudança: builda aqui e envia a imagem
```

Fora dos scripts:

- DNS (hPanel): registro **A** `amigosequeto` → IP da VPS.
- Security List da Oracle: portas **80** e **443** liberadas.

Se o HTTPS demorar depois de criar o DNS: `ssh oracle 'cd apps/infra && docker compose restart caddy'`.

Login do organizador na VPS: `ssh oracle 'grep COORDENADOR apps/amigosequeto/.env'`.
Backups diários ficam em `~/apps/amigosequeto/backups` (na própria VPS; 14 dias).
