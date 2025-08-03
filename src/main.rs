use crate::app::RustyIDE;
use log::*;

mod app;
mod state;
mod file_mgmt;
mod channels;
mod threading;

fn main() {
    unsafe {
        std::env::set_var("RUST_LOG", "info");
    }

    if let Err(e) = egui_logger::builder().init() {
        error!("Failed to initialize egui_logger! Error: {}", e);
    }

    let native_options = eframe::NativeOptions {
        //viewport: ViewportBuilder::default().with_icon(IconData::default()).with_maximized(true),
        ..Default::default()
    };
    let result = eframe::run_native("Rusty IDE", native_options, 
        Box::new(|cc| {
            Ok(Box::new(RustyIDE::new(cc)))
        }));

    match result {
        Ok(_) => info!("Program exited without error"),
        Err(e) => {
            error!("An error occurred during the IDE runtime. Error: {}", e);
        }
    }
}
