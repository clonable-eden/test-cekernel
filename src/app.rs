use laravel::Application;
use laravel::foundation::ApplicationBuilder;

use crate::routes;

laravel::db::migrations!(fn migrations = "database/migrations");

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_migrations(migrations())
        .with_routing(|routing, _| {
            routing
                .routes(routes::web::routes)
                .routes(routes::api::routes);
        })
}

pub fn create() -> Application {
    configure().create()
}
