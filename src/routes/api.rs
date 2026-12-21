use laravel::prelude::*;
use serde_json::json;
use crate::http::handlers::users;
use crate::models::User;

pub fn routes(route: &mut Router) {
    route.get("/version", async || Json(json!({ "laravel": laravel::VERSION })));
    route.get("/greeting", async || "Hello World");
    route.get("/name/{user}", async |user: User| user.name);

    route.get("/users", users::index);
    route.get("/users/create", users::create);
    route.post("/users", users::store);
    route.get("/users/{user}", users::show);
    route.get("/users/{user}/edit", users::edit);
    route.put("/users/{user}", users::update);
    route.delete("/users/{user}", users::destroy);
}
