# 1. Laravel Rust + Postgres, renderizado no servidor

Data: 2026-12-08. Status: aceito.

## Contexto
O dono quer experimentar o Laravel Rust (framework oficial do Laravel em Rust, beta, sobre Axum/Tokio). A ideia inicial era um front-end falando direto com o Firestore.

## Decisão
- Backend em **Laravel Rust**, com templates renderizados no servidor e JS mínimo.
- Banco **PostgreSQL**. O ORM do Laravel Rust suporta Postgres, MySQL e SQLite, mas não Firestore.
- O front nunca fala com o banco: as regras de privacidade ficam no servidor.

## Consequências
- Firestore descartado. Supabase/RLS também: não é necessário com um backend.
- Framework em beta: as APIs podem mudar. Fixar versões.
- Compilar Rust exige máquina com memória (não a VPS).
