use laravel::config::Section;

#[derive(Debug, Clone, Section)]
pub struct Sentry {
    #[env("SENTRY_DSN")]
    pub dsn: Option<String>,
}

#[derive(Debug, Clone, Section)]
pub struct Bootstrap {
    #[env("BOOTSTRAP_KEY")]
    pub key: Option<String>,
    #[env("BOOTSTRAP_USER_EMAIL")]
    pub user_email: Option<String>,
}
