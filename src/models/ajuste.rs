use laravel::model::model;
use laravel::time::Timestamp;

/// Ajustes do site (uma linha só), como a foto da família da página inicial.
#[model(table = "ajustes")]
pub struct Ajuste {
    pub id: i64,
    pub foto_familia: Option<String>,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

impl Ajuste {
    pub async fn atual() -> laravel::Result<Option<Self>> {
        Self::query().order_by(Self::id.asc()).first().await
    }

    pub async fn foto_familia_url() -> laravel::Result<Option<String>> {
        Ok(Self::atual()
            .await?
            .and_then(|a| a.foto_familia)
            .map(|foto| format!("/storage/{foto}")))
    }
}
