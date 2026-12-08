# Amigo Sequeto

Laravel for Rust (beta), server-rendered MiniJinja views, Postgres. No Node, no Inertia. Read `CONTEXT.md` first.

## Commands

- Everything runs in Docker: `deploy/cargo.sh 'cargo test'`. Do not install Rust on the host.
- Lint: `deploy/cargo.sh 'cargo fmt && cargo clippy --all-targets -- -D warnings'`.

## Framework docs

Never guess Laravel for Rust APIs. The exact version's guides are in the crate:
`~/.cache/amigosequeto/cargo/registry/src/*/laravel-rust-*/docs/`.

## Rules that must not break

- No coordinator page may expose `amigo_id` or who drew whom.
- A participant page shows only the person that participant drew.
- "Opened" is recorded by the reveal tap (POST), never by loading the page (WhatsApp previews load it).
- Changing a file listed in `public/sw.js` requires bumping the `?v=` and the cache name.
- Never commit `.env`. Migrations already deployed are never edited.
