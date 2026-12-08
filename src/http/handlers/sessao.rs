use laravel::config::Section;
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::validation::{ValidRequest, invalid};
use laravel::view::View;

use crate::config::coordenador::Coordenador;
use crate::http::middleware::CHAVE;

#[laravel::input]
#[validate(anyone)]
pub struct Entrar {
    #[validate(required, max_length(100))]
    usuario: String,
    #[validate(required, max_length(200))]
    senha: String,
}

pub async fn create() -> View {
    view("entrar", ())
}

pub async fn store(
    session: Session,
    config: Section<Coordenador>,
    form: ValidRequest<Entrar>,
) -> laravel::Result<Redirect> {
    let limite = Limit::per_minute(5);
    let chave = format!("entrar:{:?}", form.request().ip());

    rate_limit::check(&chave, limite).await??;

    let usuario_ok = iguais(&form.usuario.to_lowercase(), &config.usuario.to_lowercase());
    let senha_ok = iguais(&form.senha, &config.senha);

    if !(usuario_ok & senha_ok) {
        rate_limit::hit(&chave, limite).await?;
        invalid!(usuario => "Usuário ou senha errados.");
    }

    rate_limit::clear(&chave).await?;
    session.regenerate()?;
    session.put(CHAVE, true);

    Ok(Redirect::to("/"))
}

pub async fn destroy(session: Session) -> laravel::Result<Redirect> {
    session.invalidate()?;

    Ok(Redirect::to("/"))
}

/// Compares without stopping at the first different byte...
fn iguais(a: &str, b: &str) -> bool {
    a.len() == b.len() && a.bytes().zip(b.bytes()).fold(0, |acc, (x, y)| acc | (x ^ y)) == 0
}
