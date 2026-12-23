export const send_event = async (
  client: any,
  event: number,
  plugin_name?: string,
  repository_name?: string,
) =>
  client.send_event({
    eventType: event,
    plugin: plugin_name,
    repository: repository_name,
  });

export const build_custom_launcher = async (
  client: any,
  launcher_name: string,
  repository_name: string,
  game_name: string,
  update_server_url: string,
  cms_url: string,
  config_file: string,
) =>
  client.create_workflow({
    launcher_name: launcher_name,
    repository_name: repository_name,
    game_name: game_name,
    speedupdate_server_url: update_server_url,
    cms_url: cms_url,
    config_file: config_file,
  });
