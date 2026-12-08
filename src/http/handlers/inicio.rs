use laravel::http::UploadedFile;
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::invalid;
use laravel::view::View;

use crate::http::middleware::CHAVE;
use crate::imagem::{self, Formato};
use crate::models::{Ajuste, Evento};

pub async fn show(session: Session) -> laravel::Result<View> {
    let logado = session.get::<bool>(CHAVE) == Some(true);
    let foto_familia = Ajuste::foto_familia_url().await?;
    let eventos = if logado {
        Evento::query().order_by(Evento::data.desc()).get().await?
    } else {
        Vec::new()
    };

    let eventos: Vec<_> = eventos
        .iter()
        .map(|e| serde_json::json!({ "id": e.id, "nome": e.nome, "data": e.data_br(), "sorteado": e.foi_sorteado() }))
        .collect();

    Ok(view("inicio", data! { logado, foto_familia, eventos }))
}

#[laravel::input]
#[validate(anyone)]
pub struct FotoFamilia {
    #[validate(required, image, max_kilobytes(15000))]
    foto: UploadedFile,
}

pub async fn foto_familia(Valid(form): Valid<FotoFamilia>) -> laravel::Result<Redirect> {
    let Some(nova) = imagem::guardar(&form.foto, Formato::Capa).await? else {
        invalid!(foto => "Não consegui ler essa foto. Tente uma em JPG ou PNG.");
    };

    match Ajuste::atual().await? {
        Some(mut ajuste) => {
            imagem::apagar(ajuste.foto_familia.as_deref()).await?;
            update!(ajuste { foto_familia: nova }).await?;
        }
        None => {
            create!(Ajuste { foto_familia: nova }).await?;
        }
    }

    Ok(Redirect::to("/").with("status", "Foto da família atualizada! 🎄"))
}
