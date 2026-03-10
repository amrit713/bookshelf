use std::env;
pub struct Config {
    pub database_url: String,
    pub server_port: String,
}

impl Config {
    pub fn from_env() -> Self {
        Self {
            database_url: env::var("DATABASE_URL")
                .expect("DATABASE_URL environment variable not set"),
            server_port: env::var("SERVER_PORT")
                .unwrap()
                .parse()
                .unwrap_or_else(|_| "3000".to_string()),
        }
    }
}
