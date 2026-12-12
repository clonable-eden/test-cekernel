use laravel::prelude::*;

use crate::http::handlers::{health, todos};

pub fn routes(route: &mut Router) {
    route.get("/health", health::show);

    route.get("/todos", todos::index);
    route.post("/todos", todos::store);
    route.patch("/todos/{id}", todos::update);
    route.delete("/todos/{id}", todos::destroy);
}
