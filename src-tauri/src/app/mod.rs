use tauri::Manager;

pub mod agent_update;
pub mod state;
pub mod update;

pub use state::NativeState;

pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            crate::preferences::tray::show_main_window(app);
        }))
        .plugin(tauri_plugin_autostart::init(
            tauri_plugin_autostart::MacosLauncher::LaunchAgent,
            Some(vec!["--autostart"]),
        ))
        .invoke_handler(tauri::generate_handler![
            crate::commands::bootstrap::bootstrap,
            update::client_update_status,
            update::client_update_check,
            update::client_update_install,
            update::client_update_defer,
            update::client_update_workspace_state,
            agent_update::agent_install_status,
            crate::commands::settings::relay_settings_get,
            crate::commands::settings::relay_settings_save,
            crate::commands::settings::relay_settings_connect,
            crate::commands::settings::desktop_preferences_get,
            crate::commands::settings::desktop_preferences_save,
            crate::commands::providers::providers_list,
            crate::commands::providers::providers_get,
            crate::commands::providers::catalog_models_get,
            crate::commands::providers::catalog_providers_list,
            crate::commands::providers::providers_save,
            crate::commands::providers::providers_delete,
            crate::commands::providers::providers_ping,
            crate::commands::providers::providers_quotas,
            crate::commands::providers::providers_test_protocol,
            crate::commands::providers::providers_sharing_get,
            crate::commands::providers::providers_sharing_save,
            crate::commands::providers::providers_usage_get,
            crate::commands::endpoints::endpoints_list,
            crate::commands::endpoints::endpoints_save,
            crate::commands::endpoints::endpoints_delete,
            crate::commands::endpoints::endpoints_regenerate_token,
            crate::commands::agents::agents_status,
            crate::commands::agents::agent_items_get,
            crate::commands::agents::agents_remove,
            crate::commands::agents::agent_settings_get,
            crate::commands::agents::agent_settings_save,
            crate::commands::agents::agent_endpoint_links_get,
            crate::commands::extensions::extensions_list,
            crate::commands::extensions::extension_readme,
            crate::commands::extensions::extensions_install_preview,
            crate::commands::extensions::extensions_install,
            crate::commands::extensions::extensions_policy_sync,
            crate::commands::extensions::extensions_uninstall,
            crate::commands::stats::stats_overview,
            crate::commands::stats::stats_timeline,
            crate::commands::stats::stats_activities,
            crate::commands::stats::stats_models,
            crate::commands::stats::stats_providers,
            crate::commands::stats::stats_leaderboard,
            crate::commands::identity::identity_directory_list,
            crate::commands::identity::credential_rotate
        ])
        .setup(|app| {
            let app_data_dir = app.path().app_data_dir()?;
            let state = NativeState::for_app_data_dir(app_data_dir.clone());
            crate::preferences::autostart::apply_default_when_preferences_are_missing(
                app.handle(),
                &state.desktop_preferences,
            );
            let start_silently = match crate::preferences::autostart::should_start_silently(
                &state.desktop_preferences,
            ) {
                Ok(start_silently) => start_silently,
                Err(error) => {
                    eprintln!("failed to read Prelay desktop preferences: {error}");
                    false
                }
            };
            let start_silently = start_silently || update::consume_relaunch_hidden(&app_data_dir);
            app.manage(state);
            let startup_outcome =
                update::apply_startup_update(app.handle(), &app_data_dir, start_silently);
            let startup_failed = startup_outcome == update::StartupOutcome::Failed;
            app.manage(update::StartupUpdateState {
                failed: startup_failed,
            });
            if startup_outcome == update::StartupOutcome::Started {
                return Ok(());
            }
            crate::preferences::tray::install(app.handle())?;
            crate::extensions::spawn_update_checks(app.handle().clone());
            let agent_install = agent_update::start(app.handle().clone());
            app.manage(agent_install);
            // 静默启动的更新失败不能让用户停在无窗口状态；失败时至少显示主窗口。
            if !start_silently || startup_failed {
                crate::preferences::tray::show_main_window(app.handle());
            }
            let update_coordinator = update::UpdateCoordinator::start(app.handle().clone());
            app.manage(update_coordinator);
            Ok(())
        })
        .on_window_event(crate::preferences::tray::handle_window_event)
        .run(tauri::generate_context!())
        .expect("failed to run Prelay desktop client");
}
