use laravel::http::{Next, middleware};
use laravel::prelude::*;

pub const CHAVE: &str = "coordenador";

/// Só deixa passar quem fez login com as credenciais do `.env`.
#[middleware]
pub async fn coordenador(session: Session, request: Request, next: Next) -> Response {
    if session.get::<bool>(CHAVE) != Some(true) {
        return Redirect::to("/entrar").into_response();
    }

    next.run(request).await.with_header("cache-control", "no-store")
}
