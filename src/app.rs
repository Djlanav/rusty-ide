use std::{fs::{self, DirEntry, File}, io::Read, path::PathBuf, sync::Arc, thread::{self, JoinHandle}};

use crossbeam::channel::Receiver;
use eframe::egui::{mutex::RwLock, widgets, Color32, Context, Layout};
use egui_code_editor::{ColorTheme, Syntax};
use egui_file_dialog::FileDialog;
use log::*;

use crate::{channels::{CommandChannel, ThreadCommand}, file_mgmt::FileChannel, state::State};

#[derive(Default)]
pub struct RustyIDE {
    context: Context,
    file_dialog: FileDialog,
    code: String,
    state: State,

    file_channel: FileChannel,
    command_channel: CommandChannel,
    opened_file: String,
    opened_files: Arc<RwLock<Vec<String>>>,

    directory_receiver: Option<Receiver<String>>,
    opened_dir: String,
    threads: Vec<Option<JoinHandle<()>>>,
}

impl RustyIDE {
    pub fn new(creation_context: &eframe::CreationContext<'_>) -> Self {
        let mut s = Self {
            context: creation_context.egui_ctx.clone(),
            file_dialog: FileDialog::default(),
            code: String::new(),
            state: State::default(),

            file_channel: FileChannel::new(),
            command_channel: CommandChannel::new(),
            opened_file: String::new(),
            opened_files: Arc::new(RwLock::new(Vec::new())),

            directory_receiver: None,
            opened_dir: String::new(),
            threads: Vec::new(),
        };

        s.state.logging_open = true;
        let opened_files = s.opened_files.clone();
        let ctx_clone = s.context.clone();
        let cmd_recvr = s.command_channel.receiver().clone();

        // NOTE: Thread for handling the project side panel
        let projects_thread = thread::Builder::new().name("Projects Panel".to_string()).spawn(move || {
            let ctx = ctx_clone.clone();
            let mut running = false;
            let current = thread::current();
            let thread_id = current.name().unwrap();

            #[allow(unused_assignments)]
            while !running {
                match cmd_recvr.try_recv() {
                    Ok(cmd) => match cmd {
                        ThreadCommand::Start(id) => {
                            if thread_id.eq(id.as_ref()) {
                                running = true;
                            }
                        },
                        ThreadCommand::Stop(id) => {
                            if thread_id.eq(id.as_ref()) {
                                break
                            }
                        }

                        _ => {}
                    },
                    Err(_) => continue,
                }
            }

            // Show side panel
            let update_sidepanel = || {
                let files = opened_files.read();
                let files_iter = files.iter();

                eframe::egui::SidePanel::left("Projects Panel").show(&ctx, |ui| {
                    ui.label("Side Panel Updated!");
                    info!("Updated side panel from thread");
                });

                ctx.request_repaint();
            };

            #[allow(unused_assignments)]
            while running {
                match cmd_recvr.try_recv() {
                    Ok(cmd) => match cmd {
                        ThreadCommand::Update(id) => {
                            if thread_id.eq(id.as_ref()) {
                                info!("Thread {} received update command", thread_id);
                                update_sidepanel();
                            }
                        },
                        ThreadCommand::Stop(id) => {
                            if thread_id.eq(id.as_ref()) {
                                running = false;
                                break
                            }
                        },

                        _ => {}
                    },
                    Err(_) => continue
                }
            }
            
        }).expect("Failed to start projects thread!");
        s.command_channel.issue(ThreadCommand::Start("Projects Panel".into()));
        s.threads.push(Some(projects_thread));

        return s;
    }

    fn walk_directory(&mut self, path: Arc<PathBuf>) {
        let p = path.clone();
        let (dir_send, dir_recv) = crossbeam::channel::unbounded();

        self.directory_receiver = Some(dir_recv.clone());

        // NOTE: Thread for walking through a directory
        let walk_thread = thread::spawn(move || {
            let p_str = p.as_os_str().to_str().unwrap();
            let send_clone = dir_send.clone();

            match fs::read_dir(p.as_path()) {
                Ok(read_dir) => {
                    let dirs = read_dir.map(|dir| {
                        match dir {
                            Ok(dir) => Some(dir),
                            Err(e) => {
                                error!("Could not get directory entry! Error: {}", e);
                                None
                            }
                        }
                    }).collect::<Vec<Option<DirEntry>>>();

                    for dir in dirs {
                        match dir {
                            Some(dir) => {
                                let name = dir.file_name().into_string().unwrap();
                                info!("File Name: {}", name);

                                if let Err(e) = send_clone.send(name) {
                                    error!("Failed to send directory entry to main thread! Error: {}", e);
                                    continue;
                                }
                            },
                            None => continue
                        }
                    }
                },
                Err(e) => {
                    error!("Failed to read directory {} with error: {}", p_str, e);
                }
            }
        });

        self.threads.push(Some(walk_thread));
    }
}

impl eframe::App for RustyIDE {
    fn update(&mut self, ctx: &eframe::egui::Context, _frame: &mut eframe::Frame) {
        eframe::egui::TopBottomPanel::top("Top Panel").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.menu_button("File", |ui| {
                    if ui.button("Open Directory").clicked() {
                        self.file_dialog.pick_directory();
                    }

                    if ui.button("Open File").clicked() {
                        self.file_dialog.pick_file();
                    }

                    if ui.button("Close").clicked() {
                        ui.close();
                    }
                });

                ui.menu_button("View", |ui| {
                    if ui.button("Logging").clicked() {
                        self.state.logging_open = true;
                    }
                });

                ui.with_layout(Layout::right_to_left(eframe::egui::Align::Max), |ui| {
                    widgets::global_theme_preference_buttons(ui);
                });
            })
        });

        eframe::egui::TopBottomPanel::bottom("Bottom Panel").show(ctx, |ui| {
            egui_logger::logger_ui()
            .highlight_color(Color32::LIGHT_GREEN)
            .error_color(Color32::LIGHT_RED)
            .warn_color(Color32::YELLOW)
            .show(ui);

            #[cfg(debug_assertions)]
            if self.state.logging_open {
                info!("Test info!");
                warn!("Test warn!");
                error!("Test error!");

                self.state.logging_open = false;
            }
        });

        // TODO: Move this into it's own thread
        if self.opened_dir.is_empty() {
            eframe::egui::SidePanel::left("No Projects Opened").show(ctx, |ui| {
                ui.heading("Projects");
                ui.label("No Projects Opened");
            });
        }

        // Window::new("Logging").open(&mut self.state.logging_open).show(ctx, |ui| {
        //     egui_logger::logger_ui().show(ui);
        // });

        eframe::egui::CentralPanel::default().show(ctx, |ui| {
            self.file_dialog.update(ctx);

            egui_code_editor::CodeEditor::default()
                .with_syntax(Syntax::rust())
                .with_theme(ColorTheme::GRUVBOX)
                .with_numlines(true)
                .with_fontsize(14.0)
                .show(ui, &mut self.code);

            if let Some(file) = self.file_dialog.take_picked() {
                let file_arc = Arc::new(file);

                if file_arc.is_dir() {
                    self.opened_dir = file_arc.file_name().unwrap().to_str().unwrap().to_string();
                    self.walk_directory(file_arc.clone());
                    self.command_channel.issue(ThreadCommand::Update("Projects Panel".into()));
                }
            }
        });
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        for thread in &mut self.threads {
            let handle = thread.take().unwrap();
            self.command_channel.issue(ThreadCommand::Stop("Projects Panel".into()));

            let _ = handle.join();
        }
    }
}