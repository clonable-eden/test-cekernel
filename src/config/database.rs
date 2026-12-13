use laravel::config::database::{ConnectionConfig, Database};
use laravel::config::{self, Env};

#[config::section]
fn database(env: &Env) -> Database {
    let mut database = Database::from_env(env);
    database.default = env
        .get("DB_CONNECTION")
        .unwrap_or_else(|| "sqlite".to_string());

    database
        .add_connection(
            "sqlite",
            ConnectionConfig::new("sqlite://todos.db?mode=rwc"),
        )
        .apply_env(env);

    database
}
