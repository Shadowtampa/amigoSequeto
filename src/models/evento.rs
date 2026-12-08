use laravel::model::model;
use laravel::time::Timestamp;
use laravel::time::civil::Date;

#[model(table = "eventos")]
pub struct Evento {
    pub id: i64,
    pub nome: String,
    pub data: Date,
    pub preco_limite: i32,
    pub sorteado_em: Option<Timestamp>,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

impl Evento {
    pub fn data_br(&self) -> String {
        format!("{:02}/{:02}/{}", self.data.day(), self.data.month(), self.data.year())
    }

    pub fn foi_sorteado(&self) -> bool {
        self.sorteado_em.is_some()
    }
}
