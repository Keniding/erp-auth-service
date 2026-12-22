use laravel::http::Method;
use laravel::prelude::*;
use serde_json::json;

#[laravel::input]
struct SearchBody {
    q: Option<String>,
}

#[laravel::query]
struct SearchQuery {
    q: Option<String>,
}

pub async fn show(request: Request) -> laravel::Result<impl IntoResponse> {
    let q = if request.method() == Method::POST {
        request.parse::<SearchBody>()?.q
    } else {
        request.query::<SearchQuery>().await?.q
    };

    Ok(Json(json!({ "q": q.unwrap_or_default() })))
}
