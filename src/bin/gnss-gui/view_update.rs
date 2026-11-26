//! Zweck:    Oberfläche der Update-Funktion: Suche, Download und Installation.
//! Hardware: Windows-PC
//! Autor:    Johann Gerner

use crate::app::Action;
use crate::widgets::*;
use eframe::egui::{self, Ui};
use gnss_vermessung::update::{self, Info};
use gnss_vermessung::version;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::{self, Receiver};

enum Answer {
    Searched(Result<Option<Info>, String>),
    Downloaded(Result<PathBuf, String>),
}

#[derive(Default)]
pub enum Status {
    #[default]
    Idle,
    Searching,
    Current,
    Available(Info),
    Loading(Info),
    /// geladen und geprüft, Ordner mit den neuen Dateien
    Ready(Info, PathBuf),
    Failed(String),
}

#[derive(Default)]
pub struct Updater {
    pub status: Status,
    progress: Arc<AtomicU64>,
    answers: Option<Receiver<Answer>>,
}

impl Updater {
    fn run(&mut self, ctx: &egui::Context, job: impl FnOnce() -> Answer + Send + 'static) {
        let (tx, rx) = mpsc::channel();
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let _ = tx.send(job());
            ctx.request_repaint();
        });
        self.answers = Some(rx);
    }

    pub fn search(&mut self, ctx: &egui::Context) {
        if self.answers.is_some() {
            return;
        }
        self.status = Status::Searching;
        self.run(ctx, || {
            Answer::Searched(update::search(version::VERSION).map_err(|e| format!("{e:#}")))
        });
    }

    pub fn download(&mut self, ctx: &egui::Context) {
        let Status::Available(info) = &self.status else {
            return;
        };
        let info = info.clone();
        self.status = Status::Loading(info.clone());
        self.progress.store(0, Ordering::Relaxed);
        let progress = self.progress.clone();
        self.run(ctx, move || {
            Answer::Downloaded(
                update::download(&info, &update::download_dir(), &progress)
                    .map_err(|e| format!("{e:#}")),
            )
        });
    }

    /// Übernimmt fertige Ergebnisse; liefert einen Hinweis, wenn eine neue Version gefunden wurde.
    pub fn poll(&mut self) -> Option<String> {
        let answer = self.answers.as_ref()?.try_recv().ok()?;
        self.answers = None;
        let mut hint = None;
        self.status = match (answer, std::mem::take(&mut self.status)) {
            (Answer::Searched(Ok(Some(info))), _) => {
                hint = Some(format!(
                    "Neue Version {} verfügbar (Reiter Hilfe)",
                    info.tag
                ));
                Status::Available(info)
            }
            (Answer::Searched(Ok(None)), _) => Status::Current,
            (Answer::Downloaded(Ok(dir)), Status::Loading(info)) => Status::Ready(info, dir),
            (Answer::Searched(Err(e)) | Answer::Downloaded(Err(e)), _) => Status::Failed(e),
            (Answer::Downloaded(Ok(_)), other) => other,
        };
        hint
    }

    pub fn show(&self, ui: &mut Ui, actions: &mut Vec<Action>) {
        ui.strong("Programm-Update");
        let busy = self.answers.is_some();
        if ui
            .add_enabled(!busy, egui::Button::new("Nach Updates suchen"))
            .clicked()
        {
            actions.push(Action::SearchUpdate);
        }
        match &self.status {
            Status::Idle => {}
            Status::Searching => {
                ui.spinner();
            }
            Status::Current => {
                ui.colored_label(GOOD, format!("Version {} ist aktuell.", version::VERSION));
            }
            Status::Available(info) => {
                ui.colored_label(
                    BLUE,
                    format!(
                        "Neue Version {} ({:.1} MB)",
                        info.tag,
                        info.size as f64 / 1e6
                    ),
                );
                ui.label(&info.notes);
                if ui.button("Herunterladen").clicked() {
                    actions.push(Action::DownloadUpdate);
                }
            }
            Status::Loading(info) => {
                let p = self.progress.load(Ordering::Relaxed);
                ui.add(
                    egui::ProgressBar::new(p as f32 / 100.0)
                        .text(format!("{} wird geladen: {p} %", info.tag)),
                );
                ui.ctx()
                    .request_repaint_after(std::time::Duration::from_millis(100));
            }
            Status::Ready(info, _) => {
                ui.colored_label(GOOD, format!("{} ist geladen und geprüft.", info.tag));
                if ui.button("Installieren und neu starten").clicked() {
                    actions.push(Action::InstallUpdate);
                }
            }
            Status::Failed(e) => {
                ui.colored_label(BAD, e);
            }
        }
        ui.hyperlink_to(
            "Alle Versionen auf GitHub",
            format!("{}/releases", version::REPOSITORY),
        );
    }
}
