mod commands;
mod conversations;
mod error;
mod history;
mod license;
mod llm;
mod oauth;
mod pricing;
mod provider_overrides;
mod settings;
mod soul;
mod state;
mod usage;
mod workspace;

use state::AppState;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_clipboard_manager::init())
        .manage(AppState::new())
        .invoke_handler(tauri::generate_handler![
            commands::workspace_cmds::set_workspace,
            commands::workspace_cmds::get_workspace,
            commands::workspace_cmds::get_last_workspace_path,
            commands::fs_tools::read_file,
            commands::fs_tools::list_dir,
            commands::fs_tools::create_file,
            commands::fs_tools::edit_file,
            commands::fs_tools::get_history,
            commands::fs_tools::undo_action,
            commands::shell_tools::execute_command,
            commands::secrets::save_api_key,
            commands::secrets::delete_api_key,
            commands::secrets::list_api_key_status,
            commands::providers::list_providers,
            commands::providers::set_provider_base_url,
            commands::providers::list_models,
            commands::providers::connect_provider_oauth,
            commands::providers::open_provider_link,
            commands::chat::chat_completion,
            commands::stats::record_action_stat,
            commands::stats::get_usage_stats,
            commands::stats::reset_usage_stats,
            commands::license_cmds::get_license_status,
            commands::license_cmds::activate_license,
            commands::license_cmds::deactivate_license,
            commands::settings_cmds::get_settings,
            commands::settings_cmds::save_settings,
            commands::conversations_cmds::list_conversations,
            commands::conversations_cmds::get_conversation,
            commands::conversations_cmds::save_conversation,
            commands::conversations_cmds::delete_conversation,
            commands::soul_cmds::get_soul,
            commands::soul_cmds::save_soul,
        ])
        .run(tauri::generate_context!())
        .expect("erreur au lancement de PinLLM");
}
