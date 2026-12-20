import type { InstalledPlugin, InstallPluginRequest, ListPluginsResponse } from "gen/lucle_pb";
import type { WasmPluginRequest, WasmPluginReply, ListUpdateServer } from "gen/lucle_pb";
import { Platforms } from "gen/speedupdate_pb";

export const checkIfInstalled = async (client: any) => client.is_database_created();

export const createDB = async (client: any, db: number, db_name: string, infos_connection: any) =>
  client.create_db({
    dbType: db,
    dbName: infos_connection.dbName,
    dbConnection: infos_connection,
  });

export const forgotPassword = async (client: any, user_mail: string) => {
  const { error } = await client.forgot_password({
    email: user_mail,
  });
  if (error) throw error;
};

export const connection = async (client: any, login: string, user_password: string) =>
  client.login({
    usernameOrEmail: login,
    password: user_password,
  });

export const createUser = async (
  client: any,
  login: string,
  user_password: string,
  user_mail: string,
  role: string,
) =>
  client.create_user({
    // TODO: delete this var
    database_path: "lucle.db",
    username: login,
    password: user_password,
    email: user_mail,
    role,
  });

export const registerUpdateServer = async (
  client: any,
  username: string,
  repo: string,
  platforms: Platforms[],
) =>
  client.register_update_server({
    path: repo,
    username,
    platforms,
  });

export const listRepositories = async (client: any, username: string): Promise<ListUpdateServer> =>
  client.list_update_server_by_user({ username });

export const deleteRepo = async (client: any, path: string) =>
  client.delete_repo({
    path,
  });

export function listPlugins(client: any): Promise<InstalledPlugin[]> {
  return client.list_plugins({}).then((response: ListPluginsResponse) => response.plugins);
}

export function listPluginsForRepo(client: any, repositoryName: string): Promise<string[]> {
  return client
    .list_plugin_by_update_server({ path: repositoryName })
    .then((response: { pluginsName: string[] }) => response.pluginsName);
}

export async function installPlugin(
  client: any,
  req: InstallPluginRequest,
): Promise<InstalledPlugin> {
  return client.install_plugin(req);
}

export async function updatePlugin(
  client: any,
  name: string,
  version: string,
): Promise<InstalledPlugin> {
  return client.update_plugin({ name, version });
}

export function registerPluginForRepo(
  client: any,
  repositoryName: string,
  pluginName: string,
): Promise<void> {
  return client.register_plugin_for_repo({ repositoryName, pluginName });
}

export function unregisterPluginFromRepo(
  client: any,
  repositoryName: string,
  pluginName: string,
): Promise<void> {
  return client.unregister_plugin_for_repo({ repositoryName, pluginName });
}

export async function togglePlugin(client: any, name: string): Promise<InstalledPlugin> {
  return client.toggle_plugin({ name });
}

export async function removePlugin(client: any, name: string): Promise<void> {
  return client.remove_plugin({ name });
}

export async function callWasmPlugin(
  client: any,
  req: WasmPluginRequest,
): Promise<WasmPluginReply> {
  return client.call_wasm_plugin(req);
}
