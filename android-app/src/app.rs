use crate::config::{data_dir, load_config, save_config, AppConfig, LanCredentials};
use crate::history::{load_history, save_history, HistoryStore};
use crate::i18n::tr;
use crate::midea_cloud::LoginResult;
use crate::midea_lan::spawn_worker;
use crate::models::{AcState, WorkerCmd};
use crate::scenes::{load_scenes, CustomScene};
use crate::theme::{apply_theme, palette};
use crate::ui_chrome::{render_header, render_nav_bar, ChromeAction};
use crate::ui_control::render_control_tab;
use crate::ui_gdrive::GDriveState;
use crate::ui_login_google::render_gdrive_card;
use crate::ui_history::render_history_tab;
use crate::ui_history_io::{render_history_io_card, HistoryIoState};
use crate::ui_login::{render_login_screen, LoginForm};
use crate::ui_scenes::{render_scenes_tab, SceneEditorState};
use crate::ui_settings::render_settings_view;
use crate::ui_splash::render_splash;
use crate::ui_status::render_status_tab;
use crate::ui_tabs::render_options_tab;
use chrono::Local;
use std::path::PathBuf;
use std::sync::mpsc::{Receiver, Sender};
use std::time::{Duration, Instant};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tab { Control, Options, Scenes, Status, History, Settings }

pub struct OpenMideaApp {
    pub(crate) dir: PathBuf,
    pub(crate) cfg: AppConfig,
    pub(crate) state: AcState,
    pub(crate) hist: HistoryStore,
    pub(crate) hist_io: HistoryIoState,
    pub(crate) gdrive: GDriveState,
    pub(crate) scenes: Vec<CustomScene>,
    pub(crate) scene_ed: SceneEditorState,
    pub(crate) tab: Tab,
    pub(crate) last_tab: Tab,
    pub(crate) show_login: bool,
    pub(crate) splash_start: Option<Instant>,
    pub(crate) tx_cmd: Option<Sender<WorkerCmd>>,
    pub(crate) rx_state: Option<Receiver<AcState>>,
    pub(crate) rx_login: Option<Receiver<Result<LoginResult, String>>>,
    pub(crate) rx_pick: Option<Receiver<Result<(LanCredentials, String), String>>>,
    pub(crate) login: LoginForm,
    pub(crate) pull_dist: f32,
    pub(crate) refreshing_until: Option<Instant>,
    pub(crate) last_tick: Instant,
    pub(crate) last_poll: Instant,
    pub(crate) last_save: Instant,
}

impl OpenMideaApp {
    pub fn new(cc: &eframe::CreationContext<'_>, android_dir: Option<PathBuf>) -> Self {
        let dir = data_dir(android_dir);
        let cfg = load_config(&dir);
        apply_theme(&cc.egui_ctx, cfg.theme);
        let hist = load_history(&dir);
        let gdrive = GDriveState::load(&dir);
        let scenes = load_scenes(&dir);
        let show_login = !cfg.lan.is_complete();
        let (mut tx_cmd, mut rx_state) = (None, None);
        if !cfg.demo_mode && cfg.lan.is_complete() {
            let (tx, rx) = spawn_worker(cfg.lan.clone(), cfg.sound);
            let _ = tx.send(WorkerCmd::Refresh); tx_cmd = Some(tx); rx_state = Some(rx);
        }
        let mut login = LoginForm::default();
        login.manual_ip = cfg.lan.ip.clone();
        let mut state = AcState::sample_demo();
        state.sound = cfg.sound;
        Self {
            dir, cfg, state, hist, hist_io: HistoryIoState::default(), gdrive, scenes, scene_ed: SceneEditorState::default(), tab: Tab::Control, last_tab: Tab::Control,
            show_login, splash_start: Some(Instant::now()), tx_cmd, rx_state, rx_login: None, rx_pick: None, login,
            pull_dist: 0.0, refreshing_until: None,
            last_tick: Instant::now(), last_poll: Instant::now(), last_save: Instant::now(),
        }
    }
}

impl eframe::App for OpenMideaApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.poll_async();
        if self.gdrive.tick(&self.dir, &mut self.cfg, &mut self.hist) {
            if self.show_login && self.cfg.lan.is_complete() {
                self.cfg.demo_mode = false; self.show_login = false; self.tab = Tab::Control; save_config(&self.dir, &self.cfg);
            }
            self.reconnect();
        }
        let dt = self.last_tick.elapsed().as_secs_f64();
        if dt >= 1.0 {
            self.hist.record_tick(&self.state, &self.cfg.power, dt);
            self.last_tick = Instant::now();
            if let Some(target) = self.cfg.sleep_target_epoch {
                if Local::now().timestamp() >= target {
                    self.cfg.sleep_target_epoch = None;
                    save_config(&self.dir, &self.cfg);
                    self.send_one("power", "false");
                }
            }
        }
        if let Some(tx) = &self.tx_cmd {
            if self.last_poll.elapsed() >= Duration::from_secs(self.cfg.poll_secs.max(5)) {
                let _ = tx.send(WorkerCmd::Refresh); self.last_poll = Instant::now();
            }
        }
        if self.last_save.elapsed() >= Duration::from_secs(60) { save_history(&self.dir, &self.hist); self.last_save = Instant::now(); }

        let p = palette(self.cfg.theme);
        if let Some(t) = self.splash_start {
            let done = egui::CentralPanel::default().frame(egui::Frame::none().fill(p.bg)).show(ctx, |ui| render_splash(ui, p, t.elapsed().as_secs_f32())).inner;
            if done { self.splash_start = None; } else { ctx.request_repaint_after(Duration::from_millis(33)); return; }
        }
        if self.show_login {
            egui::CentralPanel::default().frame(egui::Frame::none().fill(p.bg).inner_margin(egui::Margin::symmetric(14.0, 48.0))).show(ctx, |ui| {
                egui::ScrollArea::vertical().show(ui, |ui| {
                    let act = render_login_screen(ui, p, &mut self.login, &self.dir, &mut self.gdrive);
                    self.handle_login_action(act);
                });
            });
            ctx.request_repaint_after(Duration::from_millis(250));
            return;
        }

        let sample = self.hist.live_sample(&self.state, &self.cfg.power);
        match render_header(ctx, p, &self.state, self.cfg.lang) {
            ChromeAction::Refresh => self.trigger_refresh(),
            ChromeAction::TogglePower => self.send_one("power", if self.state.power { "false" } else { "true" }),
            ChromeAction::ToggleLang => { self.cfg.lang = self.cfg.lang.toggle(); save_config(&self.dir, &self.cfg); }
            ChromeAction::ToggleSettings => {
                save_history(&self.dir, &self.hist);
                if self.tab == Tab::Settings { self.tab = self.last_tab; } else { self.last_tab = self.tab; self.tab = Tab::Settings; }
            }
            _ => {}
        }
        if let ChromeAction::SelectTab(t) = render_nav_bar(ctx, p, self.tab, self.cfg.lang) {
            if t != self.tab { save_history(&self.dir, &self.hist); }
            self.tab = t; self.last_tab = t;
        }

        let (ptr_down, ptr_rel, drag_dy) = ctx.input(|i| (i.pointer.primary_down(), i.pointer.primary_released(), i.pointer.delta().y));
        let mut do_refresh = false;

        egui::CentralPanel::default().frame(egui::Frame::none().fill(p.bg).inner_margin(egui::Margin::symmetric(12.0, 10.0))).show(ctx, |ui| {
            let scroll = egui::ScrollArea::vertical().show(ui, |ui| {
                if let Some(until) = self.refreshing_until {
                    if Instant::now() < until { ui.vertical_centered(|ui| { ui.label(egui::RichText::new(tr(self.cfg.lang, "Actualizando...", "Refreshing...")).color(p.accent).size(12.0).strong()); ui.add_space(6.0); }); }
                    else { self.refreshing_until = None; }
                } else if self.pull_dist > 14.0 {
                    let msg = if self.pull_dist >= 58.0 { tr(self.cfg.lang, "Suelta para actualizar", "Release to refresh") } else { tr(self.cfg.lang, "Desliza hacia abajo para actualizar", "Pull down to refresh") };
                    ui.vertical_centered(|ui| { ui.label(egui::RichText::new(msg).color(p.muted).size(12.0)); ui.add_space(6.0); });
                }
                match self.tab {
                Tab::Control => {
                    let mut pending = None;
                    render_control_tab(ui, p, &self.state, sample, self.cfg.lang, &mut |k, v| pending = Some((k.to_string(), v.to_string())));
                    if let Some((k, v)) = pending { self.send_one(&k, &v); }
                }
                Tab::Options => {
                    let mut pending = None;
                    render_options_tab(ui, p, &self.state, self.cfg.lang, &mut |k, v| pending = Some((k.to_string(), v.to_string())));
                    if let Some((k, v)) = pending { self.send_one(&k, &v); }
                }
                Tab::Scenes => {
                    let mut batch = None;
                    render_scenes_tab(ui, p, &self.dir, &mut self.cfg, &mut self.scenes, &mut self.scene_ed, &mut |kvs| batch = Some(kvs));
                    if let Some(kvs) = batch { self.send_batch(kvs.iter().map(|(k, v)| (k.as_str(), v.as_str())).collect()); }
                }
                Tab::Status => render_status_tab(ui, p, &self.state, &self.hist, &self.cfg.power, sample),
                Tab::History => {
                    render_history_tab(ui, p, &self.cfg, &self.hist);
                    ui.add_space(8.0);
                    render_history_io_card(ui, p, &self.dir, &mut self.cfg, &mut self.hist, &mut self.hist_io);
                    ui.add_space(8.0);
                    render_gdrive_card(ui, p, &self.dir, &self.cfg, &self.hist, &mut self.gdrive);
                }
                Tab::Settings => {
                    let act = render_settings_view(ui, p, &mut self.cfg);
                    if act.theme_changed { apply_theme(ctx, self.cfg.theme); }
                    if act.save { save_config(&self.dir, &self.cfg); }
                    if act.reconnect { self.reconnect(); }
                    if act.open_login { self.show_login = true; }
                    ui.add_space(8.0);
                    render_gdrive_card(ui, p, &self.dir, &self.cfg, &self.hist, &mut self.gdrive);
                }
            }});
            if scroll.state.offset.y <= 1.0 && ptr_down && drag_dy > 0.0 {
                self.pull_dist = (self.pull_dist + drag_dy).min(96.0);
                ctx.request_repaint();
            } else if ptr_rel {
                if self.pull_dist >= 58.0 { do_refresh = true; }
                self.pull_dist = 0.0;
            } else if !ptr_down {
                self.pull_dist = 0.0;
            }
        });
        if do_refresh { self.trigger_refresh(); }
        ctx.request_repaint_after(Duration::from_secs(1));
    }
}
