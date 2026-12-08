use laravel::model::model;
use laravel::time::Timestamp;

/// Uma pessoa dentro de um evento. Depois do sorteio, guarda quem ela tirou e o link secreto dela.
#[model(table = "participacoes")]
pub struct Participacao {
    pub id: i64,
    pub evento_id: i64,
    pub pessoa_id: i64,
    pub amigo_id: Option<i64>,
    pub token: Option<String>,
    pub aberto_em: Option<Timestamp>,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}
