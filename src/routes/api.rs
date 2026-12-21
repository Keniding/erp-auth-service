use laravel::prelude::*;
use serde_json::json;
use crate::models::User;

pub fn routes(route: &mut Router) {
    route.get("/version", async || Json(json!({ "laravel": laravel::VERSION })));
    route.get("/greeting", async || "Hello World");
    route.get("/name/{user}", async |user: User| user.name);
}
