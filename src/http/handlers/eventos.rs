use laravel::db;
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::time::civil::Date;
use laravel::view::View;

use crate::models::{Evento, Participacao, Pessoa};

#[laravel::input]
#[validate(anyone)]
pub struct DadosEvento {
    #[validate(required, max_length(100))]
    nome: String,
    #[validate(required)]
    data: Date,
    #[validate(required, min_value(1), max_value(1000000))]
    preco_limite: i32,
}

#[laravel::input]
#[validate(anyone)]
pub struct Participantes {
    #[serde(default)]
    pessoas: Vec<i64>,
}

pub async fn create() -> View {
    view("eventos.form", data! { evento => () })
}

pub async fn store(Valid(form): Valid<DadosEvento>) -> laravel::Result<Redirect> {
    let evento = create!(Evento {
        nome: form.nome,
        data: form.data,
        preco_limite: form.preco_limite
    })
    .await?;

    Ok(Redirect::to(format!("/eventos/{}", evento.id)))
}

pub async fn edit(evento: Evento) -> View {
    view("eventos.form", data! { evento })
}

pub async fn update(mut evento: Evento, Valid(form): Valid<DadosEvento>) -> laravel::Result<Redirect> {
    update!(evento {
        nome: form.nome,
        data: form.data,
        preco_limite: form.preco_limite
    })
    .await?;

    Ok(Redirect::to(format!("/eventos/{}", evento.id)).with("status", "Alterações salvas."))
}

pub async fn show(evento: Evento) -> laravel::Result<View> {
    let pessoas = Pessoa::query().order_by(Pessoa::nome.asc()).get().await?;
    let participacoes = Participacao::query()
        .filter(Participacao::evento_id.eq(evento.id))
        .get()
        .await?;
    let app_url = laravel::config().app.url.to_string();
    let app_url = app_url.trim_end_matches('/');

    // `amigo_id` never reaches this view: the coordinator must not see the pairs...
    let linhas: Vec<_> = pessoas
        .iter()
        .map(|p| {
            let participacao = participacoes.iter().find(|x| x.pessoa_id == p.id);
            let link = participacao
                .and_then(|x| x.token.as_ref())
                .map(|token| format!("{app_url}/s/{token}"));
            let mensagem = link.as_ref().map(|link| convite(p, &evento, link));
            let whatsapp = mensagem.as_ref().and_then(|texto| {
                p.whatsapp_internacional()
                    .map(|numero| format!("https://wa.me/{numero}?text={}", codificar(texto)))
            });

            serde_json::json!({
                "id": p.id, "nome": p.nome, "foto": p.foto_url(), "iniciais": p.iniciais(),
                "participa": participacao.is_some(),
                "abriu": participacao.is_some_and(|x| x.aberto_em.is_some()),
                "mensagem": mensagem, "whatsapp": whatsapp,
            })
        })
        .collect();

    let total = participacoes.len();
    let abriram = participacoes.iter().filter(|x| x.aberto_em.is_some()).count();

    Ok(view(
        "eventos.show",
        data! { evento => &evento, data_br => evento.data_br(), sorteado => evento.foi_sorteado(), linhas, total, abriram },
    ))
}

/// Salva quem participa. Mudar a lista desfaz o sorteio, e os links antigos param de funcionar.
pub async fn participantes(mut evento: Evento, Valid(form): Valid<Participantes>) -> laravel::Result<Redirect> {
    let existentes = Pessoa::find_many(form.pessoas.clone()).await?;
    let mut escolhidos: Vec<i64> = existentes.iter().map(|p| p.id).collect();
    escolhidos.sort_unstable();

    let atuais = Participacao::query()
        .filter(Participacao::evento_id.eq(evento.id))
        .get()
        .await?;
    let mut antes: Vec<i64> = atuais.iter().map(|x| x.pessoa_id).collect();
    antes.sort_unstable();

    let destino = format!("/eventos/{}", evento.id);
    if antes == escolhidos {
        return Ok(Redirect::to(destino).with("status", "A lista continua igual."));
    }

    let tinha_sorteio = evento.foi_sorteado();
    db::transaction(async |_| {
        Participacao::query()
            .filter(Participacao::evento_id.eq(evento.id))
            .delete()
            .await?;
        for pessoa_id in &escolhidos {
            create!(Participacao {
                evento_id: evento.id,
                pessoa_id: *pessoa_id
            })
            .await?;
        }
        update!(evento {
            sorteado_em: None::<laravel::time::Timestamp>
        })
        .await?;
        Ok(())
    })
    .await?;

    let aviso = if tinha_sorteio {
        "Lista salva. O sorteio anterior foi desfeito: sorteie de novo e envie os links novos."
    } else {
        "Participantes salvos."
    };

    Ok(Redirect::to(destino).with("status", aviso))
}

pub async fn destroy(evento: Evento) -> laravel::Result<Redirect> {
    evento.delete().await?;

    Ok(Redirect::to("/").with("status", "Evento excluído. Os links dele pararam de funcionar."))
}

/// A mensagem do WhatsApp leva o link, nunca o nome sorteado.
fn convite(pessoa: &Pessoa, evento: &Evento, link: &str) -> String {
    let primeiro_nome = pessoa.nome.split_whitespace().next().unwrap_or(&pessoa.nome);

    format!(
        "🎄✨ Oi, {primeiro_nome}! ✨🎄\n\n\
         Chegou a hora do *{}*! 🎁\n\n\
         📅 {}\n\
         💰 Presente até R$ {}\n\n\
         Toque no link pra descobrir quem você tirou 🤫👇\n\
         {link}\n\n\
         Não conta pra ninguém, hein! 😉🎅",
        evento.nome,
        evento.data_br(),
        evento.preco_limite,
    )
}

pub(crate) fn codificar(texto: &str) -> String {
    texto
        .bytes()
        .map(|b| match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => char::from(b).to_string(),
            _ => format!("%{b:02X}"),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::codificar;

    #[test]
    fn codifica_texto_para_o_wa_me() {
        assert_eq!(codificar("Oi, tá? 🎁\n"), "Oi%2C%20t%C3%A1%3F%20%F0%9F%8E%81%0A");
    }
}
