//! Sorteio em ciclo único: cada participante tira o próximo da roda, e o último tira o primeiro.

use rand::Rng;
use rand::seq::SliceRandom;

/// Quem participa do sorteio: o id da pessoa e, se tiver, o grupo dela.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Participante {
    pub pessoa: i64,
    pub grupo: Option<i64>,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Impossivel {
    PoucosParticipantes,
    GrupoGrandeDemais(i64),
    SemCicloValido,
}

pub const MINIMO_DE_PARTICIPANTES: usize = 3;

/// Monta a roda. Devolve os pares (quem tira, quem é tirado), um por participante.
pub fn sortear(participantes: &[Participante], rng: &mut impl Rng) -> Result<Vec<(i64, i64)>, Impossivel> {
    if participantes.len() < MINIMO_DE_PARTICIPANTES {
        return Err(Impossivel::PoucosParticipantes);
    }

    if let Some(grupo) = grupo_grande_demais(participantes) {
        return Err(Impossivel::GrupoGrandeDemais(grupo));
    }

    for _ in 0..50 {
        let mut embaralhados = participantes.to_vec();
        embaralhados.shuffle(rng);

        if let Some(roda) = montar_roda(&embaralhados) {
            return Ok(pares(&roda));
        }
    }

    Err(Impossivel::SemCicloValido)
}

/// Um grupo com mais da metade da roda obriga dois parentes a ficarem lado a lado...
fn grupo_grande_demais(participantes: &[Participante]) -> Option<i64> {
    let mut contagem: Vec<(i64, usize)> = Vec::new();

    for grupo in participantes.iter().filter_map(|p| p.grupo) {
        match contagem.iter_mut().find(|(g, _)| *g == grupo) {
            Some((_, total)) => *total += 1,
            None => contagem.push((grupo, 1)),
        }
    }

    contagem
        .into_iter()
        .filter(|(_, total)| total * 2 > participantes.len())
        .max_by_key(|(_, total)| *total)
        .map(|(grupo, _)| grupo)
}

fn montar_roda(candidatos: &[Participante]) -> Option<Vec<Participante>> {
    let mut roda = vec![candidatos[0]];
    let mut usados = vec![false; candidatos.len()];
    usados[0] = true;

    if completar(candidatos, &mut roda, &mut usados) {
        Some(roda)
    } else {
        None
    }
}

fn completar(candidatos: &[Participante], roda: &mut Vec<Participante>, usados: &mut [bool]) -> bool {
    let ultimo = *roda.last().expect("a roda nunca fica vazia");

    if roda.len() == candidatos.len() {
        return podem_ser_vizinhos(ultimo, roda[0]);
    }

    for i in 0..candidatos.len() {
        if usados[i] || !podem_ser_vizinhos(ultimo, candidatos[i]) {
            continue;
        }

        usados[i] = true;
        roda.push(candidatos[i]);

        if completar(candidatos, roda, usados) {
            return true;
        }

        roda.pop();
        usados[i] = false;
    }

    false
}

fn podem_ser_vizinhos(a: Participante, b: Participante) -> bool {
    match (a.grupo, b.grupo) {
        (Some(x), Some(y)) => x != y,
        _ => true,
    }
}

fn pares(roda: &[Participante]) -> Vec<(i64, i64)> {
    roda.iter()
        .enumerate()
        .map(|(i, p)| (p.pessoa, roda[(i + 1) % roda.len()].pessoa))
        .collect()
}

#[cfg(test)]
mod tests {
    use rand::SeedableRng;
    use rand::rngs::StdRng;

    use super::*;

    fn p(pessoa: i64, grupo: Option<i64>) -> Participante {
        Participante { pessoa, grupo }
    }

    fn sozinhos(n: i64) -> Vec<Participante> {
        (1..=n).map(|i| p(i, None)).collect()
    }

    fn grupo_de(participantes: &[Participante], pessoa: i64) -> Option<i64> {
        participantes.iter().find(|x| x.pessoa == pessoa).and_then(|x| x.grupo)
    }

    /// Segue a roda a partir do primeiro e confere que ela passa por todo mundo.
    fn eh_ciclo_unico(pares: &[(i64, i64)], total: usize) -> bool {
        let mut atual = pares[0].0;
        let mut vistos = vec![atual];

        loop {
            let proximo = pares.iter().find(|(de, _)| *de == atual).unwrap().1;
            if proximo == pares[0].0 {
                break;
            }
            if vistos.contains(&proximo) {
                return false;
            }
            vistos.push(proximo);
            atual = proximo;
        }

        vistos.len() == total
    }

    #[test]
    fn recusa_menos_de_tres() {
        let mut rng = StdRng::seed_from_u64(1);

        assert_eq!(sortear(&sozinhos(2), &mut rng), Err(Impossivel::PoucosParticipantes));
    }

    #[test]
    fn todo_mundo_tira_e_e_tirado_uma_vez() {
        let mut rng = StdRng::seed_from_u64(2);
        let participantes = sozinhos(7);

        let pares = sortear(&participantes, &mut rng).unwrap();

        assert_eq!(pares.len(), 7);
        for pessoa in 1..=7 {
            assert_eq!(pares.iter().filter(|(de, _)| *de == pessoa).count(), 1);
            assert_eq!(pares.iter().filter(|(_, para)| *para == pessoa).count(), 1);
        }
    }

    #[test]
    fn ninguem_tira_a_si_mesmo() {
        for semente in 0..200 {
            let mut rng = StdRng::seed_from_u64(semente);
            let pares = sortear(&sozinhos(5), &mut rng).unwrap();

            assert!(pares.iter().all(|(de, para)| de != para));
        }
    }

    #[test]
    fn forma_um_ciclo_unico_sem_par_fechado() {
        for semente in 0..200 {
            let mut rng = StdRng::seed_from_u64(semente);
            let pares = sortear(&sozinhos(6), &mut rng).unwrap();

            assert!(eh_ciclo_unico(&pares, 6), "semente {semente} gerou mais de uma roda");
        }
    }

    #[test]
    fn mesmo_grupo_nunca_se_tira() {
        let participantes = vec![
            p(1, Some(10)),
            p(2, Some(10)),
            p(3, Some(20)),
            p(4, Some(20)),
            p(5, None),
            p(6, Some(30)),
        ];

        for semente in 0..200 {
            let mut rng = StdRng::seed_from_u64(semente);
            let pares = sortear(&participantes, &mut rng).unwrap();

            for (de, para) in &pares {
                let (g1, g2) = (grupo_de(&participantes, *de), grupo_de(&participantes, *para));
                assert!(
                    g1.is_none() || g1 != g2,
                    "semente {semente}: {de} tirou {para} do mesmo grupo"
                );
            }
            assert!(eh_ciclo_unico(&pares, participantes.len()));
        }
    }

    #[test]
    fn grupo_com_exatamente_metade_ainda_da() {
        let participantes = vec![p(1, Some(1)), p(2, Some(1)), p(3, None), p(4, None)];
        let mut rng = StdRng::seed_from_u64(3);

        assert!(sortear(&participantes, &mut rng).is_ok());
    }

    #[test]
    fn grupo_com_mais_da_metade_e_impossivel() {
        let participantes = vec![p(1, Some(9)), p(2, Some(9)), p(3, Some(9)), p(4, None), p(5, Some(7))];
        let mut rng = StdRng::seed_from_u64(4);

        assert_eq!(sortear(&participantes, &mut rng), Err(Impossivel::GrupoGrandeDemais(9)));
    }

    #[test]
    fn todos_do_mesmo_grupo_e_impossivel() {
        let participantes = vec![p(1, Some(5)), p(2, Some(5)), p(3, Some(5))];
        let mut rng = StdRng::seed_from_u64(5);

        assert_eq!(sortear(&participantes, &mut rng), Err(Impossivel::GrupoGrandeDemais(5)));
    }

    #[test]
    fn sorteios_variam() {
        let participantes = sozinhos(6);
        let a = sortear(&participantes, &mut StdRng::seed_from_u64(10)).unwrap();
        let b = sortear(&participantes, &mut StdRng::seed_from_u64(11)).unwrap();

        assert_ne!(a, b);
    }
}
