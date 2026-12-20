use super::utils;
use crate::diesel;
use crate::errors::Error;
use crate::plugin_db;
use crate::plugins::{self, PluginSystem};
use crate::DbType;
use dotenvy::dotenv;
use email_address_parser::EmailAddress;
use luclerpc::{
    lucle_server::{Lucle, LucleServer},
    Credentials, Database, DatabaseType, Empty, InstallPluginRequest, InstalledPlugin, ListPlugins,
    ListPluginsResponse, ListUpdateServer, Platforms, RegisterPluginForRepoRequest,
    RemovePluginRequest, ResetPassword, TogglePluginRequest, UpdatePluginRequest, UpdateServer,
    User, UserCreation, Username, WasmPluginReply, WasmPluginRequest,
};
use octocrab::Octocrab;
use semver::Version;
use serde::{Deserialize, Serialize};
use serde_json::json;
use sparus::{
    event_server::{Event, EventServer},
    Empty as EmptySparus, EventType, MessageFromServer, Options, Plugins,
};
use std::collections::HashSet;
use std::{
    collections::HashMap,
    pin::Pin,
    sync::{
        atomic::{AtomicU64, Ordering},
        Arc,
    },
};
use tokio::{
    sync::{mpsc, Mutex},
    time::{sleep, Duration},
};
use tokio_stream::{wrappers::ReceiverStream, Stream};
use tonic::{
    service::{AxumRouter, RoutesBuilder},
    Request, Response, Status,
};
use tonic_web::GrpcWebLayer;

pub mod luclerpc {
    tonic::include_proto!("luclerpc");
}

pub mod sparus {
    tonic::include_proto!("sparus");
}

#[derive(Serialize, Deserialize)]
pub enum Hosts {
    Win64,
    Macosx8664,
    Macosarm64,
    Linux,
}

pub struct LucleApi {
    pub plugin_manager: Arc<PluginSystem>,
}

impl LucleApi {
    pub fn new(plugin_manager: Arc<PluginSystem>) -> Self {
        Self { plugin_manager }
    }
}

#[tonic::async_trait]
impl Lucle for LucleApi {
    async fn create_db(&self, request: Request<Database>) -> Result<Response<Empty>, Status> {
        let inner = request.into_inner();
        let db_type = inner.db_type;
        let db_name = inner.clone().db_name.unwrap_or("lucle".to_string());
        match DatabaseType::try_from(db_type) {
            Ok(DatabaseType::Sqlite) => {
                let db_path = "lucle.db";
                if let Err(err) = diesel::create_database(db_path).await {
                    tracing::error!("Unable to create database : {}", err);
                    return Err(Status::internal(err.to_string()));
                }
                utils::set_config_key("database", "type", "sqlite");
                utils::set_config_key("database", "path", db_path);
            }
            Ok(DatabaseType::Mysql) => {
                if let Some(db_connection) = inner.db_connection {
                    let db_url = &("mysql://".to_owned()
                        + &db_connection.username
                        + ":"
                        + &db_connection.password
                        + "@"
                        + &db_connection.hostname
                        + ":"
                        + &db_connection.port.to_string()
                        + "/"
                        + &db_name);

                    if let Err(err) = diesel::create_database(db_url).await {
                        tracing::error!("Unable to create database : {}", err);
                        return Err(Status::internal(err.to_string()));
                    }
                    utils::set_config_key("database", "type", "mysql");
                    utils::set_config_key("database", "url", &db_connection.hostname);
                    utils::set_config_key("database", "port", &db_connection.port.to_string());
                    utils::set_config_key("database", "name", &db_name);
                    utils::set_config_key("database", "user", &db_connection.username);
                    utils::set_config_key("database", "password", &db_connection.password);
                } else {
                    return Err(Status::invalid_argument(
                        "Missing MySQL connection information",
                    ));
                }
            }
            Ok(DatabaseType::Postgresql) => {
                // NOTE: this path compiles and mirrors the Mysql branch, but
                // is not verified against a live PostgreSQL server in this
                // environment (see the PR description). Please test before
                // relying on it.
                if let Some(db_connection) = inner.db_connection {
                    let db_url = &("postgres://".to_owned()
                        + &db_connection.username
                        + ":"
                        + &db_connection.password
                        + "@"
                        + &db_connection.hostname
                        + ":"
                        + &db_connection.port.to_string()
                        + "/"
                        + &db_name);

                    if let Err(err) = diesel::create_database(db_url).await {
                        tracing::error!("Unable to create database : {}", err);
                        return Err(Status::internal(err.to_string()));
                    }
                    utils::set_config_key("database", "type", "postgresql");
                    utils::set_config_key("database", "url", &db_connection.hostname);
                    utils::set_config_key("database", "port", &db_connection.port.to_string());
                    utils::set_config_key("database", "name", &db_name);
                    utils::set_config_key("database", "user", &db_connection.username);
                    utils::set_config_key("database", "password", &db_connection.password);
                } else {
                    return Err(Status::invalid_argument(
                        "Missing PostgreSQL connection information",
                    ));
                }
            }
            Ok(DatabaseType::Surrealdb) => {
                tracing::error!(
                    "Unable to create SurrealDb database, it's currently not supported"
                );
                return Err(Status::internal("Database not supported".to_string()));
            }
            _ => {}
        }

        let reply = Empty {};
        Ok(Response::new(reply))
    }

    async fn create_user(&self, request: Request<UserCreation>) -> Result<Response<Empty>, Status> {
        let inner = request.into_inner();
        let username = inner.username;
        let password = inner.password;
        let email = inner.email;
        let reply = Empty {};
        if EmailAddress::is_valid(&email.clone(), None) {
            match diesel::create_user(username.clone(), password, email).await {
                Ok(()) => {
                    tracing::info!("user {} created", username);
                    return Ok(Response::new(reply));
                }
                Err(err) => {
                    tracing::error!("{}", err);
                    return Err(Status::internal(err.to_string()));
                }
            }
        } else {
            tracing::error!("Email is not valid");
            return Err(Status::internal(
                crate::errors::Error::EmailNotValid.to_string(),
            ));
        }
    }

    async fn register_update_server(
        &self,
        request: Request<UpdateServer>,
    ) -> Result<Response<Empty>, Status> {
        let inner = request.into_inner();
        let platforms = inner.platforms;
        let path = inner.path;
        let username = inner.username;
        let list_plugins = inner.plugins;
        let reply = Empty {};

        let username = username.ok_or(Status::not_found("Username argument not found"))?;

        let mut db_platforms = Vec::new();
        for host in platforms {
            match Platforms::try_from(host) {
                Ok(Platforms::Win64) => db_platforms.push(Hosts::Win64),
                Ok(Platforms::MacosX8664) => db_platforms.push(Hosts::Macosx8664),
                Ok(Platforms::MacosArm64) => db_platforms.push(Hosts::Macosarm64),
                Ok(Platforms::Linux) => db_platforms.push(Hosts::Linux),
                _ => {}
            }
        }

        match diesel::register_update_server(
            username.clone(),
            path.clone(),
            db_platforms,
            list_plugins,
        )
        .await
        {
            Ok(()) => {
                tracing::info!("User {} created {} repository", username, path);
                return Ok(Response::new(reply));
            }
            Err(err) => {
                tracing::error!("{}", err);
                return Err(Status::internal(err.to_string()));
            }
        };
    }

    async fn join_update_server(
        &self,
        request: Request<UpdateServer>,
    ) -> Result<Response<Empty>, Status> {
        let inner = request.into_inner();
        let path = inner.path;
        let username = inner.username;
        let reply = Empty {};

        let username = username.ok_or(Status::not_found("Username argument not found"))?;

        match diesel::join_update_server(username.clone(), path.clone()).await {
            Ok(()) => {
                tracing::info!("User {} ask to join {} repository", username, path);
                return Ok(Response::new(reply));
            }
            Err(err) => {
                tracing::error!("{}", err);
                return Err(Status::internal(err.to_string()));
            }
        };
    }

    async fn list_update_server_by_user(
        &self,
        request: Request<Username>,
    ) -> Result<Response<ListUpdateServer>, Status> {
        let inner = request.into_inner();
        let username = inner.username;

        match diesel::list_update_server_by_user(username).await {
            Ok(list) => {
                let reply = ListUpdateServer { repositories: list };
                Ok(Response::new(reply))
            }
            Err(err) => {
                tracing::error!("{}", err);
                return Err(Status::internal(err.to_string()));
            }
        }
    }
    async fn list_plugin_by_update_server(
        &self,
        request: Request<UpdateServer>,
    ) -> Result<Response<ListPlugins>, Status> {
        let inner = request.into_inner();
        let repo = inner.path;
        match diesel::list_plugins_by_update_server(repo).await {
            Ok(list) => Ok(Response::new(list)),
            Err(err) => {
                tracing::error!("{}", err);
                return Err(Status::internal(err.to_string()));
            }
        }
    }

    async fn login(&self, request: Request<Credentials>) -> Result<Response<User>, Status> {
        let inner = request.into_inner();
        let username_or_email = inner.username_or_email;
        let password = inner.password;
        match diesel::login(username_or_email, password).await {
            Ok(user) => Ok(Response::new(user)),
            Err(err) => {
                tracing::error!("{}", err);
                return Err(Status::internal(err.to_string()));
            }
        }
    }

    async fn is_database_created(
        &self,
        _request: Request<Empty>,
    ) -> Result<Response<Empty>, Status> {
        let reply = Empty {};
        match diesel::is_table_created().await {
            Ok(()) => Ok(Response::new(reply)),
            Err(err) => {
                tracing::error!("{}", err);
                Err(Status::internal(err.to_string()))
            }
        }
    }

    async fn is_default_user_created(
        &self,
        _request: Request<Empty>,
    ) -> Result<Response<Empty>, Status> {
        let reply = Empty {};
        match diesel::is_default_user_created().await {
            Ok(()) => Ok(Response::new(reply)),
            Err(err) => {
                tracing::error!("{}", err);
                Err(Status::internal(err.to_string()))
            }
        }
    }

    async fn delete_repo(&self, request: Request<UpdateServer>) -> Result<Response<Empty>, Status> {
        let reply = Empty {};
        let inner = request.into_inner();
        let path = inner.path;

        match diesel::delete_repo(path.clone()).await {
            Ok(()) => {
                tracing::info!("Repo {} deleted", path);
                Ok(Response::new(reply))
            }
            Err(err) => {
                tracing::error!("{}", err);
                Err(Status::internal(err.to_string()))
            }
        }
    }

    async fn forgot_password(
        &self,
        request: Request<ResetPassword>,
    ) -> Result<Response<Empty>, Status> {
        let inner = request.into_inner();
        let email = inner.email;
        let reply = Empty {};
        if EmailAddress::is_valid(email.as_str(), None) {
            if let Err(err) = diesel::reset_password(email).await {
                tracing::error!("{}", err);
                return Err(Status::internal(err.to_string()));
            }
        }
        Ok(Response::new(reply))
    }

    async fn list_plugins(
        &self,
        _request: Request<Empty>,
    ) -> Result<Response<ListPluginsResponse>, Status> {
        match plugin_db::list_plugins().await {
            Ok(rows) => {
                let reply = luclerpc::ListPluginsResponse {
                    plugins: rows.into_iter().map(Into::into).collect(),
                };
                Ok(Response::new(reply))
            }
            Err(err) => {
                tracing::error!("{err}");
                Err(Status::internal(err.to_string()))
            }
        }
    }

    async fn install_plugin(
        &self,
        request: Request<InstallPluginRequest>,
    ) -> Result<Response<InstalledPlugin>, Status> {
        let new_plugin = request.into_inner().into();
        match plugin_db::install_plugin(new_plugin).await {
            Ok(plugin) => {
                tracing::info!("Plugin {} installed", plugin.name);
                let reply = plugin.into();
                Ok(Response::new(reply))
            }
            Err(err) => {
                tracing::error!("{err}");
                Err(Status::internal(err.to_string()))
            }
        }
    }

    async fn update_plugin(
        &self,
        request: Request<UpdatePluginRequest>,
    ) -> Result<Response<InstalledPlugin>, Status> {
        let request = request.into_inner();
        match plugin_db::update_plugin(&request.name, &request.version).await {
            Ok(plugin) => Ok(Response::new(plugin.into())),
            Err(err) => {
                tracing::error!("{err}");
                Err(Status::internal(err.to_string()))
            }
        }
    }

    async fn register_plugin_for_repo(
        &self,
        request: Request<RegisterPluginForRepoRequest>,
    ) -> Result<Response<Empty>, Status> {
        let request = request.into_inner();
        let plugin_name = request.plugin_name;
        let repository_name = request.repository_name;
        match diesel::register_plugin_for_repo(repository_name.clone(), plugin_name.clone()).await {
            Ok(()) => {
                tracing::info!(
                    "Plugin {} registered for repository {}",
                    plugin_name,
                    repository_name
                );
                Ok(Response::new(Empty {}))
            }
            Err(err) => {
                tracing::error!("{err}");
                Err(Status::internal(err.to_string()))
            }
        }
    }

    async fn unregister_plugin_for_repo(
        &self,
        request: Request<RegisterPluginForRepoRequest>,
    ) -> Result<Response<Empty>, Status> {
        let request = request.into_inner();
        let plugin_name = request.plugin_name;
        let repository_name = request.repository_name;
        match diesel::unregister_plugin_for_repo(repository_name.clone(), plugin_name.clone()).await
        {
            Ok(()) => {
                tracing::info!(
                    "Plugin {} unregistered from repository {}",
                    plugin_name,
                    repository_name
                );
                Ok(Response::new(Empty {}))
            }
            Err(err) => {
                tracing::error!("{err}");
                Err(Status::internal(err.to_string()))
            }
        }
    }

    async fn toggle_plugin(
        &self,
        request: Request<TogglePluginRequest>,
    ) -> Result<Response<InstalledPlugin>, Status> {
        let name = request.into_inner().name;
        match plugin_db::toggle_plugin(&name).await {
            Ok(plugin) => {
                tracing::info!(
                    "Plugin {} toggled (enabled={})",
                    plugin.name,
                    plugin.enabled
                );
                let reply = plugin.into();
                Ok(Response::new(reply))
            }
            Err(err) => {
                tracing::error!("{err}");
                Err(Status::internal(err.to_string()))
            }
        }
    }

    async fn remove_plugin(
        &self,
        request: Request<RemovePluginRequest>,
    ) -> Result<Response<Empty>, Status> {
        let name = request.into_inner().name;
        match plugin_db::remove_plugin(&name).await {
            Ok(()) => {
                tracing::info!("Plugin {} removed", name);
                let reply = luclerpc::Empty {};
                Ok(Response::new(reply))
            }
            Err(err) => {
                tracing::error!("{err}");
                Err(Status::internal(err.to_string()))
            }
        }
    }

    async fn call_wasm_plugin(
        &self,
        request: Request<WasmPluginRequest>,
    ) -> Result<Response<WasmPluginReply>, Status> {
        let req = request.into_inner();
        let plugin_name = req.plugin_name;
        let function = req.function;

        let args = plugins::json_array_to_args(req.args_json.as_bytes())
            .map_err(|e| Status::invalid_argument(e.to_string()))?;

        let plugin_folder = dirs::data_dir()
            .ok_or_else(|| Error::Io(std::io::Error::other("Data dir unavailable")))
            .map_err(|e| tonic::Status::internal(e.to_string()))?
            .join(&plugin_name)
            .join("plugins");
        let result = self
            .plugin_manager
            .call(plugin_folder, plugin_name, function, args)
            .await
            .map_err(|e| Status::internal(e.to_string()))?;

        let reply = WasmPluginReply {
            result_json: result.to_string(),
        };

        Ok(Response::new(reply))
    }
}

type SparusResult<T> = Result<Response<T>, Status>;
type ResponseStream = Pin<Box<dyn Stream<Item = Result<MessageFromServer, Status>> + Send>>;
static CLIENT_ID: AtomicU64 = AtomicU64::new(0);

type ClientId = u64;
type ClientRegistry =
    Arc<Mutex<HashMap<ClientId, (String, mpsc::Sender<Result<MessageFromServer, Status>>)>>>;

pub struct EventRoute {
    clients: ClientRegistry,
}

impl EventRoute {
    pub fn new() -> Self {
        Self {
            clients: Arc::new(Mutex::new(HashMap::new())),
        }
    }
}

#[tonic::async_trait]
impl Event for EventRoute {
    async fn create_workflow(
        &self,
        req: Request<Options>,
    ) -> Result<Response<EmptySparus>, Status> {
        let inner = req.into_inner();
        let launcher_name = inner.launcher_name;
        let repository_name = inner.repository_name;
        let games_name = inner.games_name;
        let speedupdate_server_url = inner.speedupdate_server_url;
        let cms_url = inner.cms_url;
        let config_file = inner.config_file;

        dotenv().ok();
        let octocrab;

        if let Ok(pat) = std::env::var("GH_PAT") {
            octocrab = match Octocrab::builder().personal_token(pat).build() {
                Ok(octo) => octo,
                Err(err) => {
                    tracing::error!("{}", err.to_string());
                    return Err(Status::internal(err.to_string()));
                }
            }
        } else {
            tracing::error!("You must create an .env file with GH_PAT");
            return Err(Status::internal("You must create an .env file with GH_PAT"));
        }

        if let Err(err) = octocrab
            .actions()
            .create_workflow_dispatch("Ludea", "Sparus", "dispatch.yml", "main")
            .inputs(json!({"launcher_name": launcher_name, "repository_name": repository_name, "filename": config_file, "repository_url": speedupdate_server_url, "cms_url": cms_url, "games": games_name}))
            .send()
            .await
        {
            tracing::error!("Error on starting workflow: {:?}", err);
            return Err(Status::internal(err.to_string()));
        }

        sleep(Duration::from_secs(5)).await;
        if let Err(err) = octocrab
            .workflows("Ludea", "Sparus")
            .list_runs("dispatch.yml")
            .event("workflow_dispatch")
            .send()
            .await
        {
            tracing::error!("{}", err);
            return Err(Status::internal(err.to_string()));
        }

        let response = EmptySparus {};
        Ok(Response::new(response))
    }

    async fn send_event(
        &self,
        req: Request<MessageFromServer>,
    ) -> Result<Response<EmptySparus>, Status> {
        let inner = req.into_inner();
        let event_type = inner.event_type;
        let plugin = inner.plugin;
        let repository = inner.repository;
        let mut plug = String::new();
        let mut target_repos = Vec::new();
        let mut plug_opt = None;

        match EventType::try_from(event_type) {
            Ok(EventType::Install) | Ok(EventType::Update) | Ok(EventType::Delete) => {
                plug = plugin.unwrap_or("".to_string());
                target_repos = match diesel::list_repository_by_plugin(&plug).await {
                    Ok(repo) => repo,
                    Err(err) => {
                        tracing::error!("unable to find repository for plugin {}: {err}", plug);
                        return Err(Status::internal(err.to_string()));
                    }
                };
                plug_opt = Some(plug.clone());
            }
            Ok(EventType::UpdateFrontend) => {
                let repo = repository.unwrap_or("".to_string());
                target_repos.push(repo);
            }
            Err(err) => {
                tracing::error!("invalid event type: {err}");
                return Err(Status::invalid_argument(err.to_string()));
            }
        }

        let connected: Vec<String> = self
            .clients
            .lock()
            .await
            .values()
            .map(|(repo, _)| repo.clone())
            .collect();
        tracing::info!("targets: {target_repos:?}, connected: {connected:?}");

        let receivers: Vec<_> = {
            let clients = self.clients.lock().await;
            clients
                .iter()
                .filter(|(_, (repo, _))| target_repos.contains(repo))
                .map(|(id, (_, tx))| (*id, tx.clone()))
                .collect()
        };

        let mut delivered = 0usize;
        let client_message = MessageFromServer {
            plugin: plug_opt,
            event_type,
            repository: None,
        };
        for (client_id, tx) in &receivers {
            match tx.try_send(Ok(client_message.clone())) {
                Ok(()) => delivered += 1,
                Err(err) => tracing::warn!("client {client_id}: event not delivered: {err}"),
            }
        }

        if delivered == 0 {
            tracing::warn!(
                "event {:?} for plugin {:?} (repo: {target_repos:?}) broadcast to 0 clients",
                event_type,
                plug,
            );
        } else {
            tracing::info!(
            "event {:?} for plugin {:?} (repo: {target_repos:?}) broadcast to {delivered}/{} clients",
            event_type,
            plug,
            receivers.len(),
        );
        }
        let response = EmptySparus {};
        Ok(Response::new(response))
    }

    type SparusStream = ResponseStream;

    async fn sparus(&self, req: Request<Plugins>) -> SparusResult<Self::SparusStream> {
        let inner = req.into_inner();
        let plugin_list_from_client = inner.list_plugin;
        let repo_name = inner.repository_name;

        let client_id = CLIENT_ID.fetch_add(1, Ordering::Relaxed);
        let (tx, rx) = mpsc::channel(32);

        self.clients
            .lock()
            .await
            .insert(client_id, (repo_name.clone(), tx.clone()));

        let clients_cleanup = self.clients.clone();

        let tx_cloned = tx.clone();
        tokio::spawn(async move {
            tx_cloned.closed().await;
            clients_cleanup.lock().await.remove(&client_id);
        });

        let tx_init = tx.clone();
        tokio::spawn(async move {
            let plugin_name_from_client: HashSet<_> =
                plugin_list_from_client.keys().cloned().collect();

            let registered_plugins =
                match diesel::list_plugin_by_repository(repo_name.clone()).await {
                    Ok(plugins) => plugins,
                    Err(Error::RepositoryNotFound(_)) => {
                        return;
                    }
                    Err(err) => {
                        tracing::error!("client {client_id}: {}", err);
                        Vec::new()
                    }
                };

            let registered_plugins_hashset: HashSet<_> =
                registered_plugins.iter().cloned().collect();

            let diff: Vec<String> = plugin_name_from_client
                .difference(&registered_plugins_hashset)
                .cloned()
                .collect();

            let common_plugin: Vec<String> = registered_plugins_hashset
                .intersection(&plugin_name_from_client)
                .cloned()
                .collect();

            if !common_plugin.is_empty() {
                match plugin_db::get_plugin_version(common_plugin).await {
                    Ok(registered_plugin_with_version) => {
                        for (registered_plugin, registered_version) in
                            registered_plugin_with_version
                        {
                            let Some(version_from_client) =
                                plugin_list_from_client.get(&registered_plugin)
                            else {
                                continue;
                            };
                            let registered_semver = match Version::parse(&registered_version) {
                                Ok(v) => v,
                                Err(err) => {
                                    tracing::error!(
                                        "plugin {registered_plugin}: bad registered version {registered_version:?}: {err}"
                                    );
                                    continue;
                                }
                            };
                            let semver_from_client = match Version::parse(version_from_client) {
                                Ok(v) => v,
                                Err(err) => {
                                    tracing::error!(
                                        "plugin {registered_plugin}: bad version {version_from_client:?} from client: {err}"
                                    );
                                    continue;
                                }
                            };
                            if registered_semver.gt(&semver_from_client)
                                && tx_init
                                    .send(Ok(MessageFromServer {
                                        plugin: Some(registered_plugin),
                                        event_type: EventType::Update.into(),
                                        repository: None,
                                    }))
                                    .await
                                    .is_err()
                            {
                                return;
                            }
                        }
                    }
                    Err(err) => {
                        tracing::error!("unable to read registered plugin versions: {err}");
                    }
                }
            }

            for plugin in diff {
                if tx_init
                    .send(Ok(MessageFromServer {
                        plugin: Some(plugin),
                        event_type: EventType::Delete.into(),
                        repository: None,
                    }))
                    .await
                    .is_err()
                {
                    return;
                }
            }
        });

        let output_stream = ReceiverStream::new(rx);
        Ok(Response::new(Box::pin(output_stream)))
    }
}

pub fn rpc_api(_db: DbType, plugin_manager: Arc<PluginSystem>) -> AxumRouter {
    let api = LucleApi::new(plugin_manager);
    let api = LucleServer::new(api);

    let event_route = EventRoute::new();
    let event_route = EventServer::new(event_route);

    let mut routes = RoutesBuilder::default();
    routes.add_service(api);
    routes.add_service(event_route);

    routes
        .routes()
        .into_axum_router()
        .reset_fallback()
        .layer(GrpcWebLayer::new())
}

#[cfg(test)]
mod event_stream_tests {
    use super::*;
    use sparus::event_client::EventClient;
    use tokio::time::timeout;

    async fn spawn_server() -> (std::net::SocketAddr, ClientRegistry) {
        let route = EventRoute::new();
        let registry = route.clients.clone();

        let mut routes = RoutesBuilder::default();
        routes.add_service(EventServer::new(route));
        let router = routes
            .routes()
            .into_axum_router()
            .reset_fallback()
            .layer(GrpcWebLayer::new());

        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        tokio::spawn(async move {
            let _ = axum::serve(listener, router).await;
        });
        tokio::time::sleep(Duration::from_millis(50)).await;
        (addr, registry)
    }

    async fn broadcast_direct(registry: &ClientRegistry, message: MessageFromServer) {
        let clients = registry.lock().await;
        for (id, (_, tx)) in clients.iter() {
            if let Err(err) = tx.try_send(Ok(message.clone())) {
                tracing::error!("client {id}: {err}");
            }
        }
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn broadcast_reaches_client_whose_init_burst_failed() {
        let (addr, registry) = spawn_server().await;

        let mut streaming_client = EventClient::connect(format!("http://{addr}"))
            .await
            .unwrap();
        let mut stream = streaming_client
            .sparus(Plugins {
                repository_name: "some-repo".to_string(),
                list_plugin: HashMap::new(),
            })
            .await
            .unwrap()
            .into_inner();

        tokio::time::sleep(Duration::from_millis(300)).await;

        assert_eq!(
            registry.lock().await.len(),
            1,
            "client must still be registered after a failed initial plugin diff"
        );

        broadcast_direct(
            &registry,
            MessageFromServer {
                plugin: Some("a-plugin".to_string()),
                event_type: EventType::Update.into(),
                repository: None,
            },
        )
        .await;

        let received = timeout(Duration::from_secs(5), stream.message())
            .await
            .expect("timed out waiting for the broadcast")
            .expect("stream returned an error instead of the broadcast")
            .expect("stream ended instead of delivering the broadcast");

        assert_eq!(received.plugin, Some("a-plugin".to_string()));
        assert_eq!(received.event_type, EventType::Update as i32);
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn broadcast_with_no_clients_is_not_an_error() {
        let (_addr, registry) = spawn_server().await;
        assert_eq!(registry.lock().await.len(), 0);

        broadcast_direct(
            &registry,
            MessageFromServer {
                plugin: Some("nobody-listening".to_string()),
                event_type: EventType::Install.into(),
                repository: None,
            },
        )
        .await;
    }
}
