use crate::models::User;
use laravel::prelude::*;
use serde_json::json;

pub fn routes(route: &mut Router) {
    route.get("/version", async || Json(json!({ "laravel": laravel::VERSION })));
    route.get("/greeting", async || "Hello World");
    route.get("/name/{user}", async |user: User| user.name);
}
