use laravel::config::Section;

#[derive(Debug, Clone, Section)]
pub struct Sentry {
    #[env("SENTRY_DSN")]
    pub dsn: Option<String>,
}

#[derive(Clone, Section)]
pub struct Stripe {
    #[env("STRIPE_WEBHOOK_SECRET")]
    pub webhook_secret: Option<String>,
}
