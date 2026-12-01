/// Compile-time application environment configuration loaded from `.env` via Trunk.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AppEnv {
    pub app_url: &'static str,
    pub api_base_url: &'static str,
}

pub const APP_ENV: AppEnv = AppEnv {
    app_url: match option_env!("APP_URL") {
        Some(val) => val,
        None => "http://localhost:5000",
    },
    api_base_url: match option_env!("API_BASE_URL") {
        Some(val) => val,
        None => "http://localhost:8000/api",
    },
};
