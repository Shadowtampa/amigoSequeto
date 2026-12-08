use laravel::model::create;
use laravel::prelude::*;
use laravel::view::View;

use crate::models::{Grupo, Pessoa};

#[laravel::input(fills = Grupo)]
#[validate(anyone)]
pub struct NovoGrupo {
    #[validate(required, max_length(80))]
    nome: String,
}

pub async fn index() -> laravel::Result<View> {
    let pessoas = Pessoa::query().order_by(Pessoa::nome.asc()).get().await?;
    let grupos: Vec<_> = Grupo::query()
        .order_by(Grupo::nome.asc())
        .get()
        .await?
        .into_iter()
        .map(|g| {
            let membros: Vec<&str> = pessoas
                .iter()
                .filter(|p| p.grupo_id == Some(g.id))
                .map(|p| p.nome.as_str())
                .collect();
            serde_json::json!({ "id": g.id, "emoji": g.emoji(), "nome": g.nome, "membros": membros.join(", ") })
        })
        .collect();

    Ok(view("grupos.index", data! { grupos }))
}

pub async fn store(Valid(input): Valid<NovoGrupo>) -> laravel::Result<Redirect> {
    create!(Grupo { ..input }).await?;

    Ok(Redirect::to("/grupos").with("status", "Grupo criado."))
}

pub async fn destroy(grupo: Grupo) -> laravel::Result<Redirect> {
    grupo.delete().await?;

    Ok(Redirect::to("/grupos").with("status", "Grupo excluído."))
}
