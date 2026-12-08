# 2. Hospedagem na VPS Oracle atrás do Caddy

Data: 2026-12-08. Status: aceito.

## Contexto
Opções avaliadas: Vercel (Docker em runtime beta + Postgres do Marketplace), Laravel Cloud (US$ 5/mês) e a VPS Oracle Always Free do dono (~1 GB RAM, sem swap, x86_64).

## Decisão
- App + Postgres num `compose.yml` próprio na VPS. Estimativa: ~100–200 MB de RAM.
- **Caddy** num compose de infra separado, com rede Docker compartilhada, servindo HTTPS automático para este e futuros apps.
- DNS: registro A `amigosequeto.lugom.dev` → IP da VPS, no hPanel da Hostinger.
- A imagem é buildada fora da VPS (máquina do dono) e enviada sem registry (`docker save | ssh ... docker load`).

## Consequências
- HTTPS é obrigatório: PWA exige contexto seguro e o link secreto não pode trafegar em claro.
- Portas 80/443 precisam estar abertas na Security List da Oracle. Portas publicadas pelo Docker não dependem de regra no iptables.
- Backup e disponibilidade ficam com o dono.
