use laravel::model::model;
use laravel::time::Timestamp;

/// Núcleo familiar ou casal: quem está no mesmo grupo não se tira.
#[model(table = "grupos")]
pub struct Grupo {
    pub id: i64,
    pub nome: String,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}
