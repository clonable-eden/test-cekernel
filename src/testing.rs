use laravel::Application;
use laravel::foundation::ApplicationBuilder;

pub fn create() -> Application {
    configure().create()
}

pub fn configure() -> ApplicationBuilder {
    base()
        .with_env("DATABASE_URL", "sqlite::memory:")
        .refresh_database()
}

pub fn with_unreachable_database() -> Application {
    base()
        .with_env("DATABASE_URL", "sqlite:///nonexistent/todos.db")
        .create()
}

fn base() -> ApplicationBuilder {
    crate::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_envs([
            ("APP_ENV", "testing"),
            ("APP_DEBUG", "true"),
            ("DB_CONNECTION", "sqlite"),
            ("CACHE_STORE", "memory"),
            ("OTEL_SDK_DISABLED", "true"),
        ])
}
