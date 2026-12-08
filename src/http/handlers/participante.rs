//! A única parte do site que o participante vê. O token do link é a identidade dele.

use laravel::model::update;
use laravel::prelude::*;

use crate::models::{Evento, Participacao, Pessoa};

pub async fn show(Params(token): Params<String>) -> laravel::Result<Response> {
    let participacao = buscar(&token).await?;
    let evento = Evento::find_or_fail(participacao.evento_id).await?;
    let eu = Pessoa::find_or_fail(participacao.pessoa_id).await?;
    let amigo = Pessoa::find_or_fail(participacao.amigo_id.or_abort(404)?).await?;

    let pagina = view(
        "participante",
        data! {
            token,
            eu => eu.nome,
            amigo => serde_json::json!({
                "nome": amigo.nome, "foto": amigo.foto_url(), "iniciais": amigo.iniciais(),
                "presentes": amigo.lista_de_presentes(),
            }),
            evento => serde_json::json!({ "nome": evento.nome, "data": evento.data_br(), "preco": evento.preco_limite }),
        },
    );

    Ok(pagina
        .with_header("cache-control", "no-store")
        .with_header("referrer-policy", "no-referrer")
        .into_response())
}

/// Marcado no toque em "Revelar", e não ao abrir a página: o WhatsApp abre o link sozinho para a prévia.
pub async fn aberto(Params(token): Params<String>) -> laravel::Result<Redirect> {
    let mut participacao = buscar(&token).await?;

    if participacao.aberto_em.is_none() {
        update!(participacao {
            aberto_em: laravel::now()
        })
        .await?;
    }

    Ok(Redirect::to(format!("/s/{token}")).status(303))
}

async fn buscar(token: &str) -> laravel::Result<Participacao> {
    Participacao::query()
        .filter(Participacao::token.eq(token.to_owned()))
        .first_or_fail()
        .await
}
