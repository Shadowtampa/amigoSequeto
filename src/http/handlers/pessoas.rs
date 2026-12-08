use laravel::http::UploadedFile;
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::invalid;
use laravel::view::View;

use crate::http::handlers::eventos::codificar;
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
    /// Nome digitado para criar um grupo na hora. Tem prioridade sobre a lista.
    #[validate(max_length(80))]
    novo_grupo: Option<String>,
    #[validate(image, max_kilobytes(15000))]
    foto: Option<UploadedFile>,
}

pub async fn index() -> laravel::Result<View> {
    let grupos = Grupo::all().await?;
    let cadastradas = Pessoa::query().order_by(Pessoa::nome.asc()).get().await?;
    let compartilhar = (!cadastradas.is_empty()).then(|| {
        format!(
            "https://wa.me/?text={}",
            codificar(&lista_para_compartilhar(&cadastradas, &grupos))
        )
    });

    let pessoas: Vec<_> = cadastradas
        .iter()
        .map(|p| {
            let grupo = grupo_de(p, &grupos);
            serde_json::json!({
                "id": p.id, "nome": p.nome, "foto": p.foto_url(), "iniciais": p.iniciais(),
                "grupo": grupo.map(|g| g.nome.as_str()), "emoji": grupo.map(Grupo::emoji), "whatsapp": p.whatsapp,
            })
        })
        .collect();

    Ok(view("pessoas.index", data! { pessoas, compartilhar }))
}

fn grupo_de<'a>(pessoa: &Pessoa, grupos: &'a [Grupo]) -> Option<&'a Grupo> {
    grupos.iter().find(|g| Some(g.id) == pessoa.grupo_id)
}

/// Só nomes e emojis, com cada grupo junto. Telefone e presentes não saem daqui.
fn lista_para_compartilhar(pessoas: &[Pessoa], grupos: &[Grupo]) -> String {
    let mut ordenadas: Vec<&Pessoa> = pessoas.iter().collect();
    ordenadas.sort_by_key(|p| grupo_de(p, grupos).map_or((true, String::new()), |g| (false, g.nome.to_lowercase())));

    let nomes: Vec<String> = ordenadas
        .iter()
        .map(|p| format!("{} {}", grupo_de(p, grupos).map_or("🎁", Grupo::emoji), p.nome))
        .collect();

    format!(
        "🎄 *Amigo Sequeto* 🎄\n\nQuem já está participando ({}):\n\n{}\n\nFaltou alguém? Me avisa! 🙋",
        nomes.len(),
        nomes.join("\n")
    )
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
    let grupo_id = grupo_escolhido(form.grupo_id, form.novo_grupo.as_deref()).await?;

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
    let grupo_id = grupo_escolhido(form.grupo_id, form.novo_grupo.as_deref()).await?;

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

async fn grupo_escolhido(id: Option<i64>, novo: Option<&str>) -> laravel::Result<Option<i64>> {
    if let Some(nome) = novo.map(str::trim).filter(|nome| !nome.is_empty()) {
        let procurado = nome.to_lowercase();
        // A twin group would let relatives draw each other...
        if let Some(grupo) = Grupo::all()
            .await?
            .into_iter()
            .find(|g| g.nome.trim().to_lowercase() == procurado)
        {
            return Ok(Some(grupo.id));
        }

        return Ok(Some(create!(Grupo { nome: nome }).await?.id));
    }

    match id {
        Some(id) => Ok(Grupo::find(id).await?.map(|g| g.id)),
        None => Ok(None),
    }
}
