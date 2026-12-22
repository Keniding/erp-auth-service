use laravel::prelude::*;

#[laravel::input]
struct StripeEvent {
    id: Option<String>,
    r#type: Option<String>,
}

pub async fn stripe(request: Request) -> laravel::Result<&'static str> {
    let event = request.parse::<StripeEvent>()?;
    let id = event.id.or_abort(400)?;
    let kind = event.r#type.or_abort(400)?;

    match kind.as_str() {
        "checkout.session.completed" => tracing::info!(%id, "Checkout completado"),
        "invoice.payment_failed" => tracing::warn!(%id, "Pago fallido"),
        _ => tracing::debug!(%id, %kind, "Evento ignorado"),
    }

    Ok("ok")
}
