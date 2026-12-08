use laravel::model::model;
use laravel::time::Timestamp;
use serde::Serialize;

#[model(table = "pessoas")]
pub struct Pessoa {
    pub id: i64,
    pub nome: String,
    pub whatsapp: Option<String>,
    pub foto: Option<String>,
    pub presentes: Option<String>,
    pub grupo_id: Option<i64>,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

/// Uma linha da lista de presentes. Um link na linha vira o botão "ver na loja".
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Presente {
    pub texto: String,
    pub link: Option<String>,
}

impl Pessoa {
    pub fn lista_de_presentes(&self) -> Vec<Presente> {
        presentes_do_texto(self.presentes.as_deref().unwrap_or_default())
    }

    pub fn foto_url(&self) -> Option<String> {
        self.foto.as_ref().map(|foto| format!("/storage/{foto}"))
    }

    pub fn iniciais(&self) -> String {
        iniciais_de(&self.nome)
    }

    pub fn whatsapp_internacional(&self) -> Option<String> {
        numero_internacional(self.whatsapp.as_deref()?)
    }
}

fn presentes_do_texto(texto: &str) -> Vec<Presente> {
    texto.lines().filter_map(Presente::da_linha).collect()
}

fn iniciais_de(nome: &str) -> String {
    nome.split_whitespace()
        .filter_map(|parte| parte.chars().next())
        .take(2)
        .collect::<String>()
        .to_uppercase()
}

/// Número no formato do wa.me: só dígitos, com DDI 55 quando vier só DDD + número...
fn numero_internacional(whatsapp: &str) -> Option<String> {
    let digitos: String = whatsapp.chars().filter(char::is_ascii_digit).collect();

    match digitos.len() {
        0 => None,
        10 | 11 => Some(format!("55{digitos}")),
        _ => Some(digitos),
    }
}

impl Presente {
    fn da_linha(linha: &str) -> Option<Self> {
        let linha = linha.trim();
        if linha.is_empty() {
            return None;
        }

        let link = linha
            .split_whitespace()
            .find(|parte| parte.starts_with("https://") || parte.starts_with("http://"))
            .map(str::to_owned);

        let texto = match &link {
            Some(link) => linha
                .replace(link.as_str(), "")
                .trim()
                .trim_end_matches(['-', '|', ':'])
                .trim()
                .to_owned(),
            None => linha.to_owned(),
        };

        let texto = if texto.is_empty() {
            "Ver sugestão".to_owned()
        } else {
            texto
        };

        Some(Self { texto, link })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn whatsapp_brasileiro_ganha_ddi() {
        assert_eq!(
            numero_internacional("(48) 99999-1234").as_deref(),
            Some("5548999991234")
        );
        assert_eq!(
            numero_internacional("+55 48 99999-1234").as_deref(),
            Some("5548999991234")
        );
        assert_eq!(numero_internacional("  "), None);
    }

    #[test]
    fn lista_de_presentes_separa_texto_e_link() {
        let lista =
            presentes_do_texto("Chinelo 38\n\nLivro de receitas - https://loja.com/livro\nhttps://loja.com/x\n");

        assert_eq!(
            lista,
            vec![
                Presente {
                    texto: "Chinelo 38".into(),
                    link: None
                },
                Presente {
                    texto: "Livro de receitas".into(),
                    link: Some("https://loja.com/livro".into())
                },
                Presente {
                    texto: "Ver sugestão".into(),
                    link: Some("https://loja.com/x".into())
                },
            ]
        );
    }

    #[test]
    fn iniciais_do_nome() {
        assert_eq!(iniciais_de("maria da Silva"), "MD");
    }
}
