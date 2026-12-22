use laravel::http::Method;
use laravel::prelude::*;

use crate::http::handlers::{search, webhooks};
use crate::http::middleware::verify_stripe_signature;

pub fn routes(route: &mut Router) {
    route.on(&[Method::GET, Method::POST], "/seach", search::show);

    route.middleware(verify_stripe_signature).group(|route| {
        // route.post("/webhooks/stripe", webhooks::stripe);
        route.any("/webhooks/stripe", webhooks::stripe);
    });
}
