use laravel::prelude::*;

use crate::http::handlers::todo_list;

pub fn routes(route: &mut Router) {
    route.get("/", todo_list::show);
    route.post("/", todo_list::store);
    route.post("/todos/{id}/toggle", todo_list::toggle);
    route.post("/todos/{id}/delete", todo_list::destroy);
}
