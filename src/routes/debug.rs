use laravel::prelude::*;
use serde_json::json;

pub fn routes(route: &mut Router) {
    route.get("/_debug", async || Json(json!({ "laravel": laravel::VERSION })));
}
