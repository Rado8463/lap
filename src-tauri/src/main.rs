// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(
    all(not(debug_assertions), target_os = "windows"),
    windows_subsystem = "windows"
)]

/**
 * Main entry point for the Tauri application.
 * project: Lap
 * author:  julyx10
 * date:    2024-08-08
 */
use tauri::Manager;
use tauri_plugin_aptabase::EventTracker;

mod metadata;
mod t_ai;
mod t_ai_png;
mod t_batch_rename;
mod t_browse;
mod t_cluster;
mod t_cmds;
mod t_common;
mod t_convert;
mod t_config;
mod t_dedup;
mod t_drag;
mod t_embedded_jpeg;
mod t_face;
mod t_heif;
mod t_http;
mod t_affinity;
mod t_image;
mod t_af_area;
mod t_jpeg;
mod t_jxl;
mod t_psd;
mod t_lens;
mod t_libraw;
mod t_raw_display;
mod t_menu;
mod t_migration;
mod t_montage;
mod t_watch;
mod t_tags;
mod t_motion_photo;
mod t_pasteboard;
mod t_protocol;
mod t_similar;
mod t_sqlite;
mod t_storage;
mod t_cache_storage;
mod t_standalone;
mod t_standby;
mod t_startup;
mod t_synclog;
mod t_tiff_fast;
mod t_upscale;
mod t_supir;
mod t_utils;
mod t_video;
#[cfg(target_os = "windows")]
mod t_winicon;

/// The main function is the entry point for the Tauri application.
#[tokio::main]
async fn main() {
    std::panic::set_hook(Box::new(|panic_info| {
        eprintln!("Unhandled panic: {}", panic_info);
    }));

    // Lap started with an image path (Explorer "Open with"): run as an isolated viewer process.
    t_standalone::init_from_args();
    // Windows: the WebView2 user data folder is the app data folder itself (WebView2 adds its own `EBWebView` subfolder, as
    // Tauri's default does), so the profile moves with the folder
    // when an older `com.julyx10.lap` folder is renamed on first start. (The standalone viewer sets its own profile.)
    #[cfg(windows)]
    if !t_standalone::is_active() {
        if let Ok(dir) = t_config::get_app_data_dir() {
            // SAFETY: first thing in main(), before any window or worker thread reads the environment.
            unsafe { std::env::set_var("WEBVIEW2_USER_DATA_FOLDER", &dir) };
        }
        // The browser's disk cache (thumbnails it keeps from `thumb://`, hundreds of MB over time) goes to TEMP instead
        // of the profile. It only holds re-creatable copies. Appended to arguments that may already be set.
        let cache = std::env::temp_dir().join("Lap-WebView-Cache");
        let mut args = std::env::var("WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS").unwrap_or_default();
        if !args.is_empty() {
            args.push(' ');
        }
        args.push_str(&format!("--disk-cache-dir=\"{}\"", cache.display()));
        // SAFETY: as above.
        unsafe { std::env::set_var("WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS", args) };
    }

    let startup = t_startup::StartupState::default();
    let builder = tauri::Builder::default();
    let builder = t_protocol::register_protocols(builder);

    let aptabase_enabled = option_env!("APTABASE_KEY")
        .filter(|k| !k.is_empty())
        .is_some();

    let builder = match option_env!("APTABASE_KEY").filter(|k| !k.is_empty()) {
        Some(key) => builder.plugin(tauri_plugin_aptabase::Builder::new(key).build()),
        None => builder,
    };

    // Window icon for every window (also those created from the frontend). Without it Windows shows
    // a generic icon in the classic Alt+Tab switcher, which reads the icon of the window itself.
    #[allow(unused_mut)]
    let mut context = tauri::generate_context!();
    // The standalone viewer is always full screen: create its window that way, so it never shows up
    // small first and only then grows (the frontend used to switch to full screen after showing it).
    if t_standalone::is_active() {
        for window in context.config_mut().app.windows.iter_mut() {
            if t_standalone::is_prepared() {
                // A viewer that is being prepared must not touch the focus: the user is looking at another photo.
                // A full screen window takes the foreground when it is created (by force, even while hidden), so this
                // one becomes full screen only together with its photo.
                window.focus = false;
            } else {
                window.fullscreen = true;
            }
        }
    }
    #[cfg(not(target_os = "macos"))]
    if let Ok(icon) = tauri::image::Image::from_bytes(include_bytes!("../icons/window-icon.png")) {
        context.set_default_window_icon(Some(icon));
    }

    // The standalone viewer must not read or overwrite the saved window geometry of the main app.
    let builder = if t_standalone::is_active() {
        builder
    } else {
        builder.plugin(
            tauri_plugin_window_state::Builder::default()
                // Let the frontend show the window after its first themed render.
                .with_state_flags(
                    tauri_plugin_window_state::StateFlags::all()
                        & !tauri_plugin_window_state::StateFlags::VISIBLE,
                )
                // Additional image viewers ("imageviewer-<time>", several viewers allowed) use the saved geometry of
                // the image viewer: without it they loaded their photo in a 1200x800 window and only then turned
                // full screen (a small blurred preview, a misplaced viewport); each new label would also be saved.
                .map_label(|label| if label.starts_with("imageviewer-") { "imageviewer" } else { label })
                .build(),
        )
    };

    t_standalone::mark("rust: window and browser are being created");
    let run_result = builder
        .plugin(tauri_plugin_shell::init())
        .plugin(tauri_plugin_os::init())
        .plugin(tauri_plugin_fs::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_process::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .manage(startup)
        .manage(t_video::VideoManager::default())
        .manage(t_ai::AiState(std::sync::Mutex::new(t_ai::AiEngine::new())))
        .manage(t_face::FaceState(std::sync::Arc::new(
            std::sync::Mutex::new(t_face::FaceEngine::new()),
        )))
        .manage(t_cmds::IndexCancellation(std::sync::Arc::new(
            std::sync::Mutex::new(std::collections::HashMap::new()),
        )))
        .manage(t_cmds::ImportCancellation(std::sync::Arc::new(std::sync::Mutex::new(
            t_cmds::ImportState::default(),
        ))))
        .manage(t_face::FaceIndexCancellation(std::sync::Arc::new(
            std::sync::Mutex::new(false),
        )))
        .manage(t_face::FaceIndexingStatus(std::sync::Arc::new(
            std::sync::Mutex::new(false),
        )))
        .manage(t_face::FaceIndexProgressState(std::sync::Arc::new(
            std::sync::Mutex::new(t_face::FaceIndexProgress {
                current: 0,
                total: 0,
                faces_found: 0,
                phase: "indexing".to_string(),
            }),
        )))
        .manage(t_dedup::DedupState::default())
        .manage(t_similar::SimilarState::default())
        .setup(|_app| {
            t_startup::mark(&_app.handle(), "setup-started");
            t_standalone::mark("rust: setup started");
            t_video::init_ffmpeg_path(&_app.handle());
            t_config::set_app_identifier(&_app.config().identifier);
            t_menu::install_app_menu(&_app.handle())?;

            #[cfg(not(target_os = "macos"))]
            if let Some(window) = _app.get_webview_window("main") {
                if let Err(e) = window.set_decorations(false) {
                    eprintln!("Failed to disable main window decorations: {}", e);
                }
            }

            // tauri.windows.conf.json sets zoomHotkeysEnabled=true so wry sets
            // both IsZoomControlEnabled and IsPinchZoomEnabled to true at WebView
            // creation. That combination is what allows Chromium to synthesize
            // wheel+ctrlKey events for touchpad pinch. Touchscreen pinch is still
            // handled by our pointer-event logic (with `touch-action: none`).

            t_startup::mark(&_app.handle(), "database-started");
            // Create the database on startup
            match t_sqlite::create_db() {
                Ok(()) => {
                    t_startup::mark(&_app.handle(), "database-ready");
                    t_standalone::mark("rust: database ready");
                }
                Err(error) => {
                    t_startup::mark(&_app.handle(), "database-failed");
                    eprintln!("Failed to initialize database: {}", error);
                }
            }

            // Cleanup video cache
            t_video::init_video_cache(&_app.handle());

            // The standalone viewer starts with an empty throw-away DB: no album scopes to restore.
            if !t_standalone::is_active() && !t_sqlite::is_database_corrupted() {
                if let Err(e) = t_utils::restore_album_scopes(&_app.handle()) {
                    eprintln!("Failed to restore asset scopes: {}", e);
                }
            }
            if let Err(error) = t_http::init_original_media_server(_app.handle()) {
                eprintln!("Failed to initialize original media server: {error}");
            }

            t_startup::mark(&_app.handle(), "setup-ready");
            t_standalone::mark("rust: setup ready");
            if t_standalone::is_prepared() {
                t_standalone::cover_screen(&_app.handle());
                t_standby::wait_for_photo(_app.handle().clone());
            }

            // Open devtools in development mode
            // #[cfg(debug_assertions)] // only include this block in debug builds
            // {
            //     let window = app.get_webview_window("main").unwrap();
            //     window.open_devtools();
            // }

            Ok(())
        })
        .on_window_event(|window, event| {
            #[cfg(target_os = "windows")]
            t_winicon::apply(window);

            if window.label() != "main" {
                return;
            }

            if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                // Prevent the default close so we can decide what to do per platform.
                api.prevent_close();

                // Standalone viewer: from a photo opened out of the thumbnails, closing goes back to them.
                if t_standalone::intercept_close(window) {
                    return;
                }

                // macOS convention: closing the window hides it; the app stays
                // alive and can be reopened via the Dock icon (handled by
                // RunEvent::Reopen). Real quit keeps using the native Quit menu.
                #[cfg(target_os = "macos")]
                {
                    let _ = window.hide();
                }

                #[cfg(not(target_os = "macos"))]
                {
                    let app_handle = window.app_handle();

                    // Close every other window first (image viewer, settings, ...),
                    // then exit the process.
                    let windows = app_handle.webview_windows();
                    for (_, other_window) in windows {
                        if other_window.label() != "main" {
                            if let Err(err) = other_window.close() {
                                eprintln!("Failed to close window: {}", err);
                            }
                        }
                    }

                    app_handle.exit(0);
                }
            }
        })
        .on_menu_event(|app, event| {
            t_menu::handle_menu_event(app, event);
        })
        .invoke_handler(tauri::generate_handler![
            t_startup::record_startup_stage,
            t_standalone::get_standalone_launch,
            t_standalone::standalone_boot,
            t_standalone::standalone_set_close_to_grid,
            t_standalone::standalone_save_settings,
            t_standalone::standalone_mark,
            t_standalone::standalone_ready,
            t_standby::set_prepared_viewer,
            t_standalone::standalone_complete,
            t_standalone::standalone_list,
            t_standalone::standalone_extract,
            t_standalone::standalone_register,
            t_standalone::standalone_register_many,
            t_startup::finish_startup,
            t_startup::get_ai_initialization_status,
            t_drag::start_file_drag,
            t_drag::cancel_file_drag,
            // library
            t_cmds::get_app_config,
            t_cmds::get_system_region_locale,
            t_cmds::get_supported_format_extensions,
            t_cmds::get_ffmpeg_backed_image_extensions,
            t_cmds::check_gstreamer_available,
            t_cmds::set_last_selected_item_index,
            t_cmds::set_last_scroll_top,
            t_cmds::get_thumbnail_cache_location,
            t_cmds::get_thumbnail_cache_migration_count,
            t_cmds::change_thumbnail_cache_location,
            t_cmds::cancel_thumbnail_cache_migration,
            t_cmds::get_db_storage_dir,
            t_cmds::is_using_custom_db_storage,
            t_cmds::change_db_storage_dir,
            t_cmds::reset_db_storage_dir,
            t_cmds::add_library,
            t_cmds::edit_library,
            t_cmds::remove_library,
            t_cmds::hide_library,
            t_cmds::reorder_libraries,
            t_cmds::switch_library,
            t_cmds::is_database_corrupted,
            t_cmds::get_library_info,
            t_cmds::save_library_state,
            t_cmds::get_library_state,
            t_cmds::get_current_library_state,
            // album
            t_cmds::get_all_albums,
            t_cmds::get_all_album_folders,
            t_cmds::generate_directory_thumbnails,
            t_cmds::get_album,
            t_cmds::check_album_accessibility,
            t_cmds::recount_album,
            t_cmds::get_album_visible_counts,
            t_cmds::add_album,
            t_cmds::edit_album,
            t_cmds::remove_album,
            t_cmds::reorder_albums,
            t_cmds::set_album_cover,
            t_cmds::index_album,
            t_cmds::cancel_indexing,
            t_cmds::get_index_recovery_info,
            t_cmds::clear_index_recovery_info,
            // folder
            t_cmds::select_folder,
            t_cmds::fetch_folder,
            t_cmds::count_folder,
            t_cmds::list_album_subfolders,
            t_cmds::create_folder,
            t_cmds::rename_folder,
            t_cmds::move_folder,
            t_cmds::move_folder_outside_library,
            t_cmds::copy_folder,
            t_cmds::delete_folder,
            t_cmds::prepare_folder_delete,
            t_cmds::delete_folder_permanently,
            t_cmds::reveal_path,
            t_cmds::open_external_url,
            t_cmds::set_desktop_wallpaper,
            t_cmds::get_external_app_display_name,
            t_cmds::open_file_with_app,
            t_cmds::open_files_with_app,
            // file query
            t_cmds::get_query_count_and_sum,
            t_cmds::get_query_format_counts,
            t_cmds::get_query_time_line,
            t_cmds::get_query_files,
            t_cmds::get_grouped_query_rows,
            t_cmds::get_group_file_ids,
            t_cmds::get_grouped_file_position,
            t_cmds::get_query_file_ids,
            t_cmds::get_library_visible_counts,
            t_cmds::get_query_file_position,
            // smart album
            t_cmds::get_smart_query_count_and_sum,
            t_cmds::get_smart_query_time_line,
            t_cmds::get_smart_query_files,
            t_cmds::get_smart_grouped_query_rows,
            t_cmds::get_smart_group_file_ids,
            t_cmds::get_smart_query_file_ids,
            t_cmds::get_smart_query_file_position,
            // collection
            t_cmds::list_collections,
            t_cmds::get_collection_counts,
            t_cmds::create_collection,
            t_cmds::rename_collection,
            t_cmds::delete_collection,
            t_cmds::reorder_collections,
            t_cmds::add_files_to_collection,
            t_cmds::remove_files_from_collection,
            t_cmds::get_collection_selection_counts,
            t_cmds::clear_collection,
            t_cmds::get_collection_file_ids,
            t_cmds::get_file_collections,
            t_cmds::get_collection_count_and_sum,
            t_cmds::get_collection_files,
            t_cmds::get_collection_grouped_query_rows,
            t_cmds::get_collection_group_file_ids,
            t_cmds::get_collection_query_file_ids,
            // folder file query
            t_cmds::get_files_by_ids,
            t_cmds::get_folder_files,
            t_cmds::sync_album_folder_mtimes,
            t_browse::browse_disk_folder,
            t_browse::browse_prioritize,
            t_browse::browse_album_promoted,
            t_cmds::reconcile_raw_jpeg_pairs,
            t_cmds::refresh_album_folders,
            t_cmds::is_directory_accessible,
            t_cmds::get_folder_thumb_count,
            // file operations
            t_cmds::edit_image,
            t_cmds::render_montage,
            t_watch::watch_folder,
            t_watch::sync_folder,
            t_cmds::copy_edited_image,
            t_cmds::copy_images,
            t_cmds::copy_file_paths,
            t_cmds::rename_file,
            t_cmds::set_png_alpha_background,
            t_cmds::set_png_backend_min_pixels,
            t_cmds::preview_batch_rename,
            t_cmds::batch_rename_files,
            t_cmds::move_file,
            t_cmds::move_file_outside_library,
            t_cmds::copy_file,
            t_cmds::import_file,
            t_cmds::import_files,
            t_cmds::import_and_organize,
            t_cmds::cancel_import_and_organize,
            t_cmds::import_url,
            t_cmds::import_from_drag,
            t_cmds::get_drag_payload,
            t_cmds::import_file_bytes,
            t_cmds::has_importable_clipboard,
            t_cmds::import_clipboard,
            t_cmds::delete_file,
            t_cmds::delete_file_permanently,
            t_cmds::delete_db_file,
            t_cmds::batch_delete_files,
            // file metadata
            t_cmds::edit_file_metadata,
            t_cmds::clean_unused_thumbnail_cache,
            t_cmds::get_file_thumb,
            t_cmds::get_file_thumb_by_id,
            t_cmds::get_file_thumbs,
            t_cmds::set_thumb_generation_limit,
            t_cmds::get_file_info,
            t_cmds::get_file_metadata_details,
            t_cmds::cancel_file_metadata_requests,
            t_cmds::update_file_info,
            t_cmds::begin_file_transfer_batch,
            t_cmds::end_file_transfer_batch,
            t_cmds::begin_file_refresh_batch,
            t_cmds::end_file_refresh_batch,
            t_cmds::refresh_selected_file_info,
            t_cmds::change_video_thumbnail,
            t_startup::set_feature_flags,
            t_synclog::set_sync_logging,
            t_synclog::get_sync_log_path,
            t_startup::set_test_flags,
            t_startup::set_jpeg_ram,
            t_startup::get_jpeg_ram_status,
            t_startup::remove_viewport_cache,
            t_upscale::upscale_image,
            t_upscale::upscale_cancel,
            t_upscale::upscale_clear_cache,
            t_upscale::upscale_cache_levels,
            t_upscale::upscale_sync_flags,
            t_upscale::upscale_delete_result,
            t_upscale::upscale_result_path,
            t_upscale::upscale_add_custom,
            t_upscale::upscale_list_custom,
            t_upscale::upscale_custom_bytes,
            t_upscale::upscale_delete_custom,
            t_upscale::upscale_set_storage,
            t_upscale::upscale_fit_bytes,
            t_upscale::upscale_migrate_to_photos,
            t_supir::supir_prepare,
            t_supir::supir_run,
            t_supir::supir_stop,
            t_supir::supir_shutdown,
            t_supir::supir_running,
            t_supir::supir_read_png,
            t_supir::supir_read_text,
            t_supir::supir_caption,
            t_supir::supir_clip_merges,
            t_startup::get_jpeg_restart_info,
            t_startup::start_jpeg_ram,
            t_image::prepare_tile_source,
            t_cmds::prepare_motion_photo_video,
            t_cmds::add_file_to_db,
            t_cmds::check_file_exists,
            t_cmds::check_file_accessibility,
            t_cmds::set_file_rotate,
            t_cmds::get_file_has_tags,
            // favorite
            t_cmds::get_favorite_folders,
            t_cmds::get_folder_favorite,
            t_cmds::set_folder_favorite,
            t_cmds::get_folder_search_excluded,
            t_cmds::set_folder_search_excluded,
            t_cmds::set_file_favorite,
            t_cmds::set_file_rating,
            t_cmds::move_files_custom_order,
            t_cmds::reset_custom_order,
            t_cmds::reset_album_custom_order,
            t_cmds::convert_open,
            t_cmds::convert_preview,
            t_cmds::convert_region,
            t_cmds::convert_save,
            t_cmds::convert_file,
            t_cmds::convert_close,
            t_cmds::add_jpeg_restart_markers,
            t_cmds::move_library_custom_order,
            t_cmds::reset_library_custom_order,
            t_cmds::set_file_culling_flag,
            t_cmds::batch_update_file_metadata,
            // xmp
            t_cmds::get_xmp_import_settings,
            t_cmds::set_xmp_import_settings,
            t_cmds::save_xmp_metadata,
            // tag
            t_cmds::get_all_tags,
            t_cmds::get_tag_counts,
            t_cmds::get_tag_name,
            t_cmds::create_tag,
            t_cmds::move_tag,
            t_cmds::get_tag_subtree_info,
            t_cmds::rename_tag,
            t_cmds::delete_tag,
            t_cmds::get_tags_for_file,
            t_cmds::add_tag_to_file,
            t_cmds::remove_tag_from_file,
            t_cmds::get_tag_selection_counts,
            t_cmds::apply_tags_to_files,
            // calendar
            t_cmds::get_taken_dates,
            // camera
            t_cmds::get_camera_info,
            t_cmds::get_lens_info,
            // location
            t_cmds::get_location_info,
            t_cmds::get_gps_map_points,
            // settings
            t_cmds::get_package_info,
            t_cmds::get_build_time,
            t_cmds::get_storage_file_info,
            // ai
            t_cmds::check_ai_status,
            t_cmds::get_image_search_model_status,
            t_cmds::set_image_search_model,
            t_cmds::download_multilingual_image_search_model,
            t_cmds::cancel_multilingual_image_search_model_download,
            t_cmds::generate_embedding,
            t_cmds::search_similar_images,
            // person (face recognition)
            t_cmds::index_faces,
            t_cmds::cancel_face_index,
            t_cmds::reset_faces,
            t_cmds::is_face_indexing,
            t_cmds::get_face_stats,
            t_cmds::get_persons,
            t_cmds::get_persons_page,
            t_cmds::rename_person,
            t_cmds::delete_person,
            t_cmds::get_faces_for_file,
            t_af_area::get_af_areas,
            t_cmds::get_person_thumbnail,
            // dedup
            t_cmds::dedup_start_scan,
            t_cmds::dedup_get_scan_status,
            t_cmds::dedup_cancel_scan,
            t_cmds::dedup_list_groups,
            t_cmds::dedup_get_overview,
            t_cmds::dedup_set_keep,
            t_cmds::dedup_get_group_items,
            t_cmds::dedup_delete,
            t_cmds::similar_start_scan,
            t_cmds::similar_get_scan_status,
            t_cmds::similar_cancel_scan,
            t_cmds::similar_get_eligible_count,
            t_cmds::similar_list_groups,
            t_cmds::similar_get_overview,
            t_cmds::similar_get_group,
            t_cmds::similar_set_keep,
            t_cmds::similar_has_scan,
            // video
            t_video::prepare_video,
            t_http::original_media_base_url,
            t_video::cancel_video_prepare,
            t_video::clear_video_cache,
            // backup / restore
            t_cmds::get_db_storage_info,
            t_cmds::backup_databases,
            t_cmds::parse_backup_file,
            t_cmds::restore_databases,
        ])
                .build(context);

    match run_result {
        Ok(app) => {
            app.run(move |app_handle, event| match event {
                tauri::RunEvent::Ready => {
                    if aptabase_enabled {
                        let _ = app_handle.track_event("app_started", None);
                    }
                }
                tauri::RunEvent::Exit { .. } => {
                    // Nothing may keep the closing window on screen while the rest shuts down.
                    for (_, window) in app_handle.webview_windows() {
                        let _ = window.hide();
                    }
                    t_standalone::cleanup();
                    if aptabase_enabled {
                        let _ = app_handle.track_event("app_exited", None);
                        app_handle.flush_events_blocking();
                    }
                }

                // macOS: clicking the Dock icon of a running app reopens it.
                // When the main window is hidden (closed-to-hide), show it again.
                #[cfg(target_os = "macos")]
                tauri::RunEvent::Reopen { .. } => {
                    if let Some(window) = app_handle.get_webview_window("main") {
                        let _ = window.show();
                        let _ = window.set_focus();
                    }
                }
                _ => {}
            });
        }
        Err(err) => {
            eprintln!("Error while running application: {}", err);
        }
    }
}
