use axum::Router;
use dotenvy::dotenv;
use std::{net::SocketAddr, sync::Arc};
use tower_http::cors::{Any, CorsLayer};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

mod diesel;
mod errors;
mod http;
pub mod models;
mod plugin_db;
mod plugins;
mod query_helper;
mod rpc;
pub mod schema;
mod utils;

pub enum DbType {
    Mysql,
    Mariadb,
    Postgresql,
    Sqlite,
    Surrealdb,
    NoDatabase,
}

#[tokio::main]
async fn main() {
    tracing_subscriber::registry()
        .with(tracing_subscriber::EnvFilter::new(
            std::env::var("RUST_LOG").unwrap_or_else(|_| "info".into()),
        ))
        .with(
            tracing_subscriber::fmt::layer()
                .pretty()
                .with_writer(std::io::stdout)
                .with_target(false)
                .with_ansi(true)
                .with_line_number(false)
                .with_file(false),
        )
        .init();

    dotenv().ok();
    if utils::has_jwt_private_key().is_none() {
        tracing::error!("JWT_PKEY not configured. You have to create an .env file or set JWT_PKEY environnement variable");
    }
    if let Err(err) = utils::create_config_file() {
        tracing::error!("{}", err);
    }

    let plugin_manager = Arc::new(plugins::PluginSystem::new());

    let mut database: DbType = DbType::NoDatabase;
    if let Some(db) = utils::get_config_key("database", "type") {
        database = match db.as_str() {
            "mysql" => {
                let url = utils::get_config_key("database", "url").unwrap_or_else(|| {
                    tracing::error!("You have to set url key");
                    String::new()
                });
                let port = utils::get_config_key("database", "port").unwrap_or_else(|| {
                    tracing::error!("You have to set port key");
                    String::new()
                });
                let name = utils::get_config_key("database", "name").unwrap_or_else(|| {
                    tracing::error!("You have to set name key");
                    String::new()
                });
                let user = utils::get_config_key("database", "user").unwrap_or_else(|| {
                    tracing::error!("You have to set user key");
                    String::new()
                });
                let password = utils::get_config_key("database", "password").unwrap_or_else(|| {
                    tracing::error!("You have to set password key");
                    String::new()
                });
                diesel::set_pool(&format!("mysql://{user}:{password}@{url}:{port}/{name}"));
                if diesel::get_pool().is_some() {
                    DbType::Mysql
                } else {
                    tracing::error!("Unable to get pool connection");
                    DbType::NoDatabase
                }
            }
            "mariadb" => {
                let url = utils::get_config_key("database", "url").unwrap_or_else(|| {
                    tracing::error!("You have to set url key");
                    String::new()
                });
                let port = utils::get_config_key("database", "port").unwrap_or_else(|| {
                    tracing::error!("You have to set port key");
                    String::new()
                });
                let name = utils::get_config_key("database", "name").unwrap_or_else(|| {
                    tracing::error!("You have to set name key");
                    String::new()
                });
                let user = utils::get_config_key("database", "user").unwrap_or_else(|| {
                    tracing::error!("You have to set user key");
                    String::new()
                });
                let password = utils::get_config_key("database", "password").unwrap_or_else(|| {
                    tracing::error!("You have to set password key");
                    String::new()
                });
                diesel::set_pool(&format!("mariadb://{user}:{password}@{url}:{port}/{name}"));
                if diesel::get_pool().is_some() {
                    DbType::Mariadb
                } else {
                    tracing::error!("Unable to get pool connection");
                    DbType::NoDatabase
                }
            }
            "postgresql" => {
                let url = utils::get_config_key("database", "url").unwrap_or_else(|| {
                    tracing::error!("You have to set url key");
                    String::new()
                });
                let port = utils::get_config_key("database", "port").unwrap_or_else(|| {
                    tracing::error!("You have to set port key");
                    String::new()
                });
                let name = utils::get_config_key("database", "name").unwrap_or_else(|| {
                    tracing::error!("You have to set name key");
                    String::new()
                });
                let user = utils::get_config_key("database", "user").unwrap_or_else(|| {
                    tracing::error!("You have to set user key");
                    String::new()
                });
                let password = utils::get_config_key("database", "password").unwrap_or_else(|| {
                    tracing::error!("You have to set password key");
                    String::new()
                });
                diesel::set_pool(&format!("postgres://{user}:{password}@{url}:{port}/{name}"));
                if diesel::get_pool().is_some() {
                    DbType::Postgresql
                } else {
                    tracing::error!("Unable to get pool connection");
                    DbType::NoDatabase
                }
            }
            "sqlite" => {
                let path = utils::get_config_key("database", "path").unwrap_or_else(|| {
                    tracing::error!("You have to set path key");
                    String::new()
                });
                diesel::set_pool(&path);
                if diesel::get_pool().is_some() {
                    DbType::Sqlite
                } else {
                    tracing::error!("Unable to get pool connection");
                    DbType::NoDatabase
                }
            }
            "surrealdb" => DbType::Surrealdb,
            _ => DbType::NoDatabase,
        };
    }

    let migration_backend = match &database {
        DbType::Mysql => Some(diesel::Backend::Mysql),
        DbType::Mariadb => Some(diesel::Backend::Mariadb),
        DbType::Postgresql => Some(diesel::Backend::Pg),
        DbType::Sqlite => Some(diesel::Backend::Sqlite),
        DbType::Surrealdb | DbType::NoDatabase => None,
    };
    if let Some(backend) = migration_backend {
        if let Err(err) = diesel::run_migrations(backend).await {
            tracing::error!("Unable to run database migrations: {err}");
            return;
        }
    }

    let addr = SocketAddr::from(([0, 0, 0, 0], 8112));
    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();

    let cors_layer = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods(Any)
        .allow_headers(Any)
        .expose_headers(Any);

    let grpc = rpc::rpc_api(database, plugin_manager);
    let http = http::serve_dir();
    let app = Router::new().merge(grpc).merge(http).layer(cors_layer);

    tracing::info!("http and gRPC server listening on {addr}");

    if let Err(err) = axum::serve(listener, app).await {
        tracing::error!("Cannot start server: {err}");
    }
}
