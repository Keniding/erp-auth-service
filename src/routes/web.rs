use laravel::prelude::*;

use crate::http::handlers::{users, welcome};

pub fn routes(route: &mut Router) {
    route.get("/", welcome::show);

    route.get("/users", users::index);
    route.get("/users/create", users::create);
    route.post("/users", users::store);
    route.get("/users/{user}", users::show);
    route.get("/users/{user}/edit", users::edit);
    route.put("/users/{user}", users::update);
    route.delete("/users/{user}", users::destroy);

    route.fallback(async || laravel::abort(404));
}
