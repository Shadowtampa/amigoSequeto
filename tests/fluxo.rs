use app::models::{Evento, Grupo, Participacao, Pessoa};
use app::testing::{SENHA, USUARIO};
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::time::civil::date;
use serde_json::json;

async fn cenario(grupos: &[Option<i64>]) -> laravel::Result<(Evento, Vec<Pessoa>)> {
    let evento = create!(Evento {
        nome: "Natal",
        data: date(2026, 12, 24),
        preco_limite: 100
    })
    .await?;
    let mut pessoas = Vec::new();

    for (i, grupo) in grupos.iter().enumerate() {
        let pessoa = create!(Pessoa {
            nome: format!("Pessoa{i}"),
            whatsapp: "48999991234",
            grupo_id: *grupo
        })
        .await?;
        create!(Participacao {
            evento_id: evento.id,
            pessoa_id: pessoa.id
        })
        .await?;
        pessoas.push(pessoa);
    }

    Ok((evento, pessoas))
}

fn logado() -> serde_json::Value {
    json!({ "coordenador": true })
}

async fn participacoes(evento: &Evento) -> laravel::Result<Vec<Participacao>> {
    Participacao::query()
        .filter(Participacao::evento_id.eq(evento.id))
        .order_by(Participacao::id.asc())
        .get()
        .await
}

#[laravel::test]
async fn visitante_nao_entra_na_area_do_organizador(app: Application) {
    for caminho in ["/pessoas", "/grupos", "/eventos/novo"] {
        app.get(caminho).await.assert_redirect_to("/entrar");
    }
}

#[laravel::test]
async fn a_pagina_inicial_abre(app: Application) {
    app.get("/").await.assert_ok().assert_see("Amigo Sequeto");
    app.get("/entrar").await.assert_ok();
}

#[laravel::test]
async fn login_usa_as_credenciais_do_env(app: Application) {
    app.post("/entrar")
        .form([("usuario", USUARIO), ("senha", "errada")])
        .await
        .assert_redirect();
    app.get("/pessoas").await.assert_redirect_to("/entrar");

    app.post("/entrar")
        .form([("usuario", USUARIO), ("senha", SENHA)])
        .await
        .assert_redirect_to("/");
}

#[laravel::test]
async fn telas_do_organizador_renderizam(app: Application) -> laravel::Result<()> {
    let grupo = create!(Grupo { nome: "Casal" }).await?;
    let (evento, pessoas) = cenario(&[Some(grupo.id), None, None]).await?;

    for caminho in [
        "/".to_owned(),
        "/pessoas".to_owned(),
        "/pessoas/nova".to_owned(),
        format!("/pessoas/{}", pessoas[0].id),
        "/grupos".to_owned(),
        "/eventos/novo".to_owned(),
        format!("/eventos/{}", evento.id),
        format!("/eventos/{}/editar", evento.id),
    ] {
        app.get(&caminho).with_session(logado()).await.assert_ok();
    }

    Ok(())
}

#[laravel::test]
async fn cadastro_de_pessoa_e_evento(app: Application) -> laravel::Result<()> {
    app.post("/pessoas")
        .with_session(logado())
        .form([
            ("nome", "Vó Ana"),
            ("whatsapp", ""),
            ("presentes", "Chinelo"),
            ("grupo_id", ""),
        ])
        .await
        .assert_redirect_to("/pessoas");

    app.post("/eventos")
        .with_session(logado())
        .form([("nome", "Natal 2026"), ("data", "2026-12-24"), ("preco_limite", "80")])
        .await
        .assert_redirect();

    assert_eq!(Pessoa::all().await?.len(), 1);
    assert_eq!(Evento::all().await?[0].data_br(), "24/12/2026");

    Ok(())
}

#[laravel::test]
async fn sorteio_gera_links_e_o_organizador_nao_ve_os_pares(app: Application) -> laravel::Result<()> {
    let (evento, pessoas) = cenario(&[None, None, None, None]).await?;

    app.post(format!("/eventos/{}/sorteio", evento.id))
        .with_session(logado())
        .await
        .assert_redirect();

    let sorteadas = participacoes(&evento).await?;
    assert!(
        sorteadas
            .iter()
            .all(|p| p.token.is_some() && p.amigo_id.is_some_and(|a| a != p.pessoa_id))
    );

    // Each participant sees only the person they drew...
    let primeira = &sorteadas[0];
    let amigo = pessoas.iter().find(|p| Some(p.id) == primeira.amigo_id).unwrap();
    let url = format!("/s/{}", primeira.token.as_deref().unwrap());
    for outra in pessoas.iter().filter(|p| p.id != primeira.pessoa_id) {
        let resposta = app.get(&url).await;
        if outra.id == amigo.id {
            resposta.assert_ok().assert_see(&outra.nome);
        } else {
            resposta.assert_ok().assert_dont_see(&outra.nome);
        }
    }

    // Opening the page alone does not count: only the reveal tap does...
    assert!(participacoes(&evento).await?[0].aberto_em.is_none());
    app.post(format!("{url}/aberto")).await;
    assert!(participacoes(&evento).await?[0].aberto_em.is_some());

    app.get(format!("/eventos/{}", evento.id))
        .with_session(logado())
        .await
        .assert_ok()
        .assert_see("wa.me/5548999991234")
        .assert_dont_see("amigo_id");

    Ok(())
}

#[laravel::test]
async fn sortear_de_novo_nao_troca_os_links(app: Application) -> laravel::Result<()> {
    let (evento, _) = cenario(&[None, None, None]).await?;
    let url = format!("/eventos/{}/sorteio", evento.id);

    app.post(&url).with_session(logado()).await;
    let antes: Vec<_> = participacoes(&evento).await?.into_iter().map(|p| p.token).collect();
    app.post(&url).with_session(logado()).await;
    let depois: Vec<_> = participacoes(&evento).await?.into_iter().map(|p| p.token).collect();

    assert_eq!(antes, depois);

    Ok(())
}

#[laravel::test]
async fn excluir_o_sorteio_mata_os_links(app: Application) -> laravel::Result<()> {
    let (evento, _) = cenario(&[None, None, None]).await?;
    let url = format!("/eventos/{}/sorteio", evento.id);

    app.post(&url).with_session(logado()).await;
    let token = participacoes(&evento).await?[0].token.clone().unwrap();

    app.delete(&url).with_session(logado()).await.assert_redirect();

    app.get(format!("/s/{token}")).await.assert_not_found();

    Ok(())
}

#[laravel::test]
async fn mudar_a_lista_desfaz_o_sorteio(app: Application) -> laravel::Result<()> {
    let (evento, pessoas) = cenario(&[None, None, None, None]).await?;
    app.post(format!("/eventos/{}/sorteio", evento.id))
        .with_session(logado())
        .await;
    let token = participacoes(&evento).await?[0].token.clone().unwrap();

    let escolhidas: Vec<(String, String)> = pessoas
        .iter()
        .take(3)
        .map(|p| ("pessoas[]".to_owned(), p.id.to_string()))
        .collect();
    app.put(format!("/eventos/{}/participantes", evento.id))
        .with_session(logado())
        .form(escolhidas)
        .await
        .assert_redirect();

    assert_eq!(participacoes(&evento).await?.len(), 3);
    assert!(!Evento::find_or_fail(evento.id).await?.foi_sorteado());
    app.get(format!("/s/{token}")).await.assert_not_found();

    Ok(())
}

#[laravel::test]
async fn grupo_grande_demais_bloqueia_o_sorteio(app: Application) -> laravel::Result<()> {
    let grupo = create!(Grupo { nome: "Silva" }).await?;
    let (evento, _) = cenario(&[Some(grupo.id), Some(grupo.id), Some(grupo.id), None]).await?;

    app.post(format!("/eventos/{}/sorteio", evento.id))
        .with_session(logado())
        .await
        .assert_redirect();

    assert!(participacoes(&evento).await?.iter().all(|p| p.token.is_none()));

    Ok(())
}

#[laravel::test]
async fn grupo_pode_ser_criado_no_cadastro_da_pessoa(app: Application) -> laravel::Result<()> {
    for (nome, grupo) in [("Ana", "Casa da Marta"), ("Beto", "casa da marta ")] {
        app.post("/pessoas")
            .with_session(logado())
            .form([("nome", nome), ("grupo_id", ""), ("novo_grupo", grupo)])
            .await
            .assert_redirect_to("/pessoas");
    }

    // The same name typed again joins the existing group instead of creating a twin...
    let grupos = Grupo::all().await?;
    assert_eq!(grupos.len(), 1);
    assert_eq!(grupos[0].nome, "Casa da Marta");
    assert!(Pessoa::all().await?.iter().all(|p| p.grupo_id == Some(grupos[0].id)));

    Ok(())
}

#[laravel::test]
async fn a_lista_de_pessoas_pode_ser_compartilhada(app: Application) -> laravel::Result<()> {
    let grupo = create!(Grupo { nome: "Irmãos" }).await?;
    create!(Pessoa {
        nome: "Ana",
        whatsapp: "48999991234",
        presentes: "Chinelo",
        grupo_id: grupo.id
    })
    .await?;

    app.get("/pessoas")
        .with_session(logado())
        .await
        .assert_ok()
        .assert_see("wa.me/?text=")
        .assert_see(grupo.emoji())
        .assert_dont_see("Chinelo")
        .assert_dont_see("💞");

    Ok(())
}
