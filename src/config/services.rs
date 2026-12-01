use laravel::config::Section;

#[derive(Debug, Clone, Section)]
pub struct SocialConfig {
    #[env("GOOGLE_CLIENT_ID", default = "")]
    pub google_client_id: String,
    #[env("GOOGLE_CLIENT_SECRET", default = "")]
    pub google_client_secret: String,
    #[env("GITHUB_CLIENT_ID", default = "")]
    pub github_client_id: String,
    #[env("GITHUB_CLIENT_SECRET", default = "")]
    pub github_client_secret: String,
    #[env("MICROSOFT_CLIENT_ID", default = "")]
    pub microsoft_client_id: String,
    #[env("MICROSOFT_CLIENT_SECRET", default = "")]
    pub microsoft_client_secret: String,
    #[env("DISCORD_CLIENT_ID", default = "")]
    pub discord_client_id: String,
    #[env("DISCORD_CLIENT_SECRET", default = "")]
    pub discord_client_secret: String,
}

impl SocialConfig {
    pub fn enabled_providers(&self) -> Vec<&'static str> {
        let mut providers = Vec::new();

        if !self.google_client_id.is_empty() && !self.google_client_secret.is_empty() {
            providers.push("google");
        }
        if !self.github_client_id.is_empty() && !self.github_client_secret.is_empty() {
            providers.push("github");
        }
        if !self.microsoft_client_id.is_empty() && !self.microsoft_client_secret.is_empty() {
            providers.push("microsoft");
        }
        if !self.discord_client_id.is_empty() && !self.discord_client_secret.is_empty() {
            providers.push("discord");
        }

        providers
    }
}

#[derive(Debug, Clone, Section)]
pub struct MediaConfig {
    #[env("MEDIA_DISK", default = "public")]
    pub disk: String,
    #[env("TENOR_API_KEY", default = "")]
    pub tenor_api_key: String,
    #[env("GIPHY_API_KEY", default = "")]
    pub giphy_api_key: String,
}

#[derive(Debug, Clone, Section)]
pub struct AppDeployConfig {
    #[env("TRUSTED_PROXIES", default = "*")]
    pub trusted_proxies: String,
}
