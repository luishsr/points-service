use figment::{
    providers::{Env, Format, Toml},
    Figment,
};
use serde::Deserialize;
use std::collections::HashMap;

#[derive(Debug, Clone, Deserialize)]
pub struct Config {
    pub server: ServerConfig,
    pub database: DatabaseConfig,
    pub points: HashMap<String, i32>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ServerConfig {
    pub host: String,
    pub port: u16,
}

#[derive(Debug, Clone, Deserialize)]
pub struct DatabaseConfig {
    pub url: String,
    pub max_connections: u32,
}

impl Config {
    pub fn load() -> Result<Self, figment::Error> {
        Figment::new()
            .merge(Toml::file("config/default.toml"))
            .merge(Env::prefixed("APP_").split("__"))
            .extract()
    }

    pub fn get_points(&self, event_type: &str) -> Option<i32> {
        self.points.get(event_type).copied()
    }

    pub fn test_config() -> Self {
        let mut points = HashMap::new();
        points.insert("purchase".to_string(), 100);
        points.insert("referral".to_string(), 250);
        points.insert("review".to_string(), 50);
        points.insert("signup".to_string(), 10);
        points.insert("login".to_string(), 1);

        Config {
            server: ServerConfig {
                host: "127.0.0.1".to_string(),
                port: 3000,
            },
            database: DatabaseConfig {
                url: std::env::var("TEST_DATABASE_URL").unwrap_or_else(|_| {
                    "postgres://postgres:postgres@localhost:5432/points_service_test".to_string()
                }),
                max_connections: 5,
            },
            points,
        }
    }
}
