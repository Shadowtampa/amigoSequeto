use laravel::http::UploadedFile;
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::invalid;
use laravel::view::View;

use crate::imagem::{self, Formato};
use crate::models::{Evento, Grupo, Participacao, Pessoa};

#[laravel::input]
#[validate(anyone)]
pub struct DadosPessoa {
    #[validate(required, max_length(80))]
    nome: String,
    #[validate(max_length(30))]
    whatsapp: Option<String>,
    #[validate(max_length(3000))]
    presentes: Option<String>,
    grupo_id: Option<i64>,
    #[validate(image, max_kilobytes(15000))]
    foto: Option<UploadedFile>,
}

pub async fn index() -> laravel::Result<View> {
    let grupos = Grupo::all().await?;
    let pessoas: Vec<_> = Pessoa::query()
        .order_by(Pessoa::nome.asc())
        .get()
        .await?
        .iter()
        .map(|p| {
            let grupo = grupos
                .iter()
                .find(|g| Some(g.id) == p.grupo_id)
                .map(|g| g.nome.as_str());
            serde_json::json!({
                "id": p.id, "nome": p.nome, "foto": p.foto_url(), "iniciais": p.iniciais(),
                "grupo": grupo, "whatsapp": p.whatsapp,
            })
        })
        .collect();

    Ok(view("pessoas.index", data! { pessoas }))
}

pub async fn create() -> laravel::Result<View> {
    formulario(None).await
}

pub async fn edit(pessoa: Pessoa) -> laravel::Result<View> {
    formulario(Some(pessoa)).await
}

async fn formulario(pessoa: Option<Pessoa>) -> laravel::Result<View> {
    let grupos = Grupo::query().order_by(Grupo::nome.asc()).get().await?;
    let foto = pessoa.as_ref().and_then(Pessoa::foto_url);

    Ok(view("pessoas.form", data! { pessoa, grupos, foto }))
}

pub async fn store(Valid(form): Valid<DadosPessoa>) -> laravel::Result<Redirect> {
    let foto = nova_foto(form.foto.as_ref()).await?;
    let grupo_id = grupo_existente(form.grupo_id).await?;

    create!(Pessoa {
        nome: form.nome,
        whatsapp: form.whatsapp,
        presentes: form.presentes,
        grupo_id: grupo_id,
        foto: foto,
    })
    .await?;

    Ok(Redirect::to("/pessoas").with("status", "Pessoa cadastrada! 🎁"))
}

pub async fn update(mut pessoa: Pessoa, Valid(form): Valid<DadosPessoa>) -> laravel::Result<Redirect> {
    let foto = match nova_foto(form.foto.as_ref()).await? {
        Some(nova) => {
            imagem::apagar(pessoa.foto.as_deref()).await?;
            Some(nova)
        }
        None => pessoa.foto.clone(),
    };
    let grupo_id = grupo_existente(form.grupo_id).await?;

    update!(pessoa {
        nome: form.nome,
        whatsapp: form.whatsapp,
        presentes: form.presentes,
        grupo_id: grupo_id,
        foto: foto,
    })
    .await?;

    Ok(Redirect::to("/pessoas").with("status", "Alterações salvas."))
}

pub async fn destroy(pessoa: Pessoa) -> laravel::Result<Redirect> {
    // Removing someone from a drawn event would break the circle...
    let participacoes = Participacao::query()
        .filter(Participacao::pessoa_id.eq(pessoa.id))
        .get()
        .await?;
    for participacao in &participacoes {
        if Evento::find_or_fail(participacao.evento_id).await?.foi_sorteado() {
            return Ok(Redirect::to("/pessoas").with(
                "erro",
                "Essa pessoa está num sorteio. Exclua o sorteio antes de excluir a pessoa.",
            ));
        }
    }

    imagem::apagar(pessoa.foto.as_deref()).await?;
    pessoa.delete().await?;

    Ok(Redirect::to("/pessoas").with("status", "Pessoa excluída."))
}

async fn nova_foto(arquivo: Option<&UploadedFile>) -> laravel::Result<Option<String>> {
    let Some(arquivo) = arquivo else {
        return Ok(None);
    };

    let Some(caminho) = imagem::guardar(arquivo, Formato::Retrato).await? else {
        invalid!(foto => "Não consegui ler essa foto. Tente uma em JPG ou PNG.");
    };

    Ok(Some(caminho))
}

async fn grupo_existente(id: Option<i64>) -> laravel::Result<Option<i64>> {
    match id {
        Some(id) => Ok(Grupo::find(id).await?.map(|g| g.id)),
        None => Ok(None),
    }
}
