use laravel::Application;
use laravel::foundation::ApplicationBuilder;

pub const USUARIO: &str = "coordenador";
pub const SENHA: &str = "senha-de-teste";

/// Create a fresh application for tests, reading `.env.testing` or `.env` with the overrides below.
pub fn create() -> Application {
    configure().create()
}

pub fn configure() -> ApplicationBuilder {
    crate::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_envs([
            ("APP_ENV", "testing"),
            ("APP_DEBUG", "true"),
            ("APP_URL", "http://localhost"),
            ("CACHE_STORE", "memory"),
            ("SESSION_DRIVER", "memory"),
            ("QUEUE_CONNECTION", "sync"),
            ("COORDENADOR_USUARIO", USUARIO),
            ("COORDENADOR_SENHA", SENHA),
        ])
        .refresh_database()
}
