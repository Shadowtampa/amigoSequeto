use laravel::config::Section;

/// O único login do sistema. Vive no `.env`, nunca no banco.
#[derive(Clone, Section)]
pub struct Coordenador {
    #[env("COORDENADOR_USUARIO", required)]
    pub usuario: String,

    #[env("COORDENADOR_SENHA", required)]
    pub senha: String,
}
