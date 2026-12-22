use crate::models::User;
use laravel::prelude::*;

pub fn routes(route: &mut Router) {
    route.get("/greeting", async || "Hello World");
    route.get("/name/{user}", async |user: User| user.name);
}
