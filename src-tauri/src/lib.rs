mod commands;
mod conversations;
mod data_management;
mod error;
mod history;
mod license;
mod llm;
mod memory;
mod model_registry;
mod oauth;
mod plugins;
mod pricing;
mod product_data;
mod provider_overrides;
mod routing;
mod settings;
mod soul;
mod state;
mod tasks;
mod tokrouter;
mod usage;
mod workspace;

use state::AppState;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_clipboard_manager::init())
        .plugin(tauri_plugin_process::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .manage(AppState::new())
        .setup(|app| {
            let handle = app.handle().clone();
            tauri::async_runtime::spawn(tasks::scheduler(handle));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::workspace_cmds::set_workspace,
            commands::workspace_cmds::get_workspace,
            commands::workspace_cmds::get_last_workspace_path,
            commands::fs_tools::read_file,
            commands::fs_tools::read_file_range,
            commands::fs_tools::search_text,
            commands::fs_tools::list_dir,
            commands::fs_tools::create_file,
            commands::fs_tools::edit_file,
            commands::fs_tools::apply_patch_file,
            commands::fs_tools::move_path,
            commands::fs_tools::delete_path,
            commands::fs_tools::get_history,
            commands::fs_tools::undo_action,
            commands::shell_tools::execute_command,
            commands::secrets::save_api_key,
            commands::secrets::delete_api_key,
            commands::secrets::list_api_key_status,
            commands::providers::list_providers,
            commands::providers::set_provider_base_url,
            commands::providers::list_models,
            commands::providers::list_available_models,
            commands::providers::connect_provider_oauth,
            commands::providers::open_provider_link,
            commands::routing_cmds::route_model,
            commands::chat::chat_completion,
            commands::chat::cancel_chat_completion,
            commands::chat::chat_completion_stream,
            commands::stats::record_action_stat,
            commands::stats::record_routing_outcome,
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
            commands::data_cmds::export_user_data,
            commands::data_cmds::import_user_data,
            commands::data_cmds::clear_user_data,
            commands::memory_cmds::get_memory,
            commands::memory_cmds::save_memory,
            commands::git_tools::git_status,
            commands::git_tools::git_diff,
            commands::git_tools::git_commit,
            commands::plugin_cmds::list_plugin_tools,
            commands::plugin_cmds::execute_plugin_tool,
            commands::plugin_cmds::open_plugins_directory,
            commands::product_data_cmds::get_product_data,
            commands::product_data_cmds::save_product_data,
            commands::task_cmds::list_tasks,
            commands::task_cmds::save_task,
            commands::task_cmds::delete_task,
            commands::task_cmds::run_task_now,
            commands::tokrouter_cmds::get_tokrouter_entitlements,
            commands::tokrouter_cmds::get_tokrouter_tool_permission,
        ])
        .run(tauri::generate_context!())
        .expect("erreur au lancement de PinLLM");
}
