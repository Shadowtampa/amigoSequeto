use laravel::db;
use laravel::model::update;
use laravel::prelude::*;

use crate::models::{Evento, Grupo, Participacao, Pessoa};
use crate::sorteio::{self, Impossivel, Participante};

pub async fn store(mut evento: Evento) -> laravel::Result<Redirect> {
    let destino = format!("/eventos/{}", evento.id);

    // A second tap on the button must not kill links already sent...
    if evento.foi_sorteado() {
        return Ok(Redirect::to(destino).with("erro", "Esse evento já foi sorteado."));
    }

    let mut participacoes = Participacao::query()
        .filter(Participacao::evento_id.eq(evento.id))
        .get()
        .await?;
    let pessoas = Pessoa::find_many(participacoes.iter().map(|x| x.pessoa_id).collect::<Vec<_>>()).await?;
    let participantes: Vec<Participante> = pessoas
        .iter()
        .map(|p| Participante {
            pessoa: p.id,
            grupo: p.grupo_id,
        })
        .collect();

    // Bound here so the thread-local RNG is dropped before the next await...
    let resultado = sorteio::sortear(&participantes, &mut rand::rng());
    let pares = match resultado {
        Ok(pares) => pares,
        Err(motivo) => return Ok(Redirect::to(destino).with("erro", explicar(motivo).await?)),
    };

    db::transaction(async |_| {
        for participacao in &mut participacoes {
            let amigo = pares
                .iter()
                .find(|(de, _)| *de == participacao.pessoa_id)
                .map(|(_, para)| *para);
            let token = laravel::str::random(32);
            update!(participacao {
                amigo_id: amigo,
                token: token,
                aberto_em: None::<laravel::time::Timestamp>
            })
            .await?;
        }
        update!(evento {
            sorteado_em: laravel::now()
        })
        .await?;
        Ok(())
    })
    .await?;

    Ok(Redirect::to(destino).with("status", "Sorteio feito! Agora é só enviar os links. 🎉"))
}

pub async fn destroy(mut evento: Evento) -> laravel::Result<Redirect> {
    let mut participacoes = Participacao::query()
        .filter(Participacao::evento_id.eq(evento.id))
        .get()
        .await?;

    db::transaction(async |_| {
        for participacao in &mut participacoes {
            update!(participacao {
                amigo_id: None::<i64>,
                token: None::<String>,
                aberto_em: None::<laravel::time::Timestamp>,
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

    Ok(Redirect::to(format!("/eventos/{}", evento.id))
        .with("status", "Sorteio excluído. Os links antigos pararam de funcionar."))
}

async fn explicar(motivo: Impossivel) -> laravel::Result<String> {
    Ok(match motivo {
        Impossivel::PoucosParticipantes => "Escolha pelo menos 3 participantes e salve a lista.".to_owned(),
        Impossivel::GrupoGrandeDemais(id) => {
            let nome = Grupo::find(id).await?.map(|g| g.nome).unwrap_or_default();
            format!(
                "Não dá pra sortear: o grupo \"{nome}\" tem muita gente. Tire alguém do grupo ou adicione participantes."
            )
        }
        Impossivel::SemCicloValido => {
            "Não dá pra sortear com esses grupos. Adicione participantes ou mude os grupos.".to_owned()
        }
    })
}
