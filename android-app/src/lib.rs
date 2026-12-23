mod app;
mod app_async;
mod config;
mod gdrive;
mod gdrive_native;
mod history;
mod history_model;
mod i18n;
mod midea_cloud;
mod midea_cloud_http;
mod midea_crypto;
mod midea_discover;
mod midea_frame;
mod midea_lan;
mod midea_packet;
mod midea_props;
mod midea_telemetry;
mod models;
mod power_est;
mod power_profile;
mod power_telemetry;
mod scenes;
mod theme;
mod ui_chrome;
mod ui_control;
mod ui_fan;
mod ui_gauge;
mod ui_gdrive;
mod ui_history;
mod ui_history_io;
mod ui_login;
mod ui_login_google;
mod ui_mode;
mod ui_scene_editor;
mod ui_scenes;
mod ui_settings;
mod ui_splash;
mod ui_status;
mod ui_swing;
mod ui_tabs;

pub use app::OpenMideaApp;

#[cfg(target_os = "android")]
#[no_mangle]
fn android_main(app: android_activity::AndroidApp) {
    use winit::platform::android::EventLoopBuilderExtAndroid;

    let data_dir = app.internal_data_path();
    let options = eframe::NativeOptions {
        event_loop_builder: Some(Box::new(move |builder| {
            builder.with_android_app(app);
        })),
        ..Default::default()
    };
    let _ = eframe::run_native(
        "OpenMidea",
        options,
        Box::new(move |cc| Ok(Box::new(OpenMideaApp::new(cc, data_dir)))),
    );
}
