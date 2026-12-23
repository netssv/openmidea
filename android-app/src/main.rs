#[cfg(not(target_os = "android"))]
use openmidea_apk::OpenMideaApp;

#[cfg(not(target_os = "android"))]
fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([390.0, 760.0])
            .with_title("OpenMidea"),
        ..Default::default()
    };
    eframe::run_native(
        "OpenMidea",
        options,
        Box::new(|cc| Ok(Box::new(OpenMideaApp::new(cc, None)))),
    )
}

#[cfg(target_os = "android")]
fn main() {}
