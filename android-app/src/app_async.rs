use crate::app::{OpenMideaApp, Tab};
use crate::config::{save_config, LanCredentials};
use crate::midea_cloud::{fetch_lan_for_device, login_and_discover, LoginResult};
use crate::midea_lan::spawn_worker;
use crate::models::WorkerCmd;
use crate::ui_login::LoginAction;
use std::time::{Duration, Instant};

impl OpenMideaApp {
    pub(crate) fn finish_link(&mut self, creds: LanCredentials) {
        self.cfg.lan = creds;
        self.cfg.demo_mode = false;
        save_config(&self.dir, &self.cfg);
        self.show_login = false;
        self.tab = Tab::Control;
        self.login.session = None;
        self.login.status.clear();
        self.reconnect();
    }

    pub(crate) fn reconnect(&mut self) {
        if !self.cfg.demo_mode && self.cfg.lan.is_complete() {
            let (tx, rx) = spawn_worker(self.cfg.lan.clone(), self.cfg.sound);
            let _ = tx.send(WorkerCmd::Refresh);
            self.tx_cmd = Some(tx);
            self.rx_state = Some(rx);
            self.last_poll = Instant::now();
        } else {
            self.tx_cmd = None;
            self.rx_state = None;
            self.state.demo_mode = true;
            self.state.online = true;
            self.state.error = None;
            self.state.updated_at = "Demo".into();
        }
    }

    pub(crate) fn send_batch(&mut self, pairs: Vec<(&str, &str)>) {
        let mut sound_changed = false;
        let only_sound = pairs.len() == 1 && pairs[0].0 == "sound";
        for (k, v) in &pairs {
            self.state.apply_kv(k, v);
            if *k == "sound" {
                self.cfg.sound = self.state.sound;
                sound_changed = true;
            }
        }
        if sound_changed {
            save_config(&self.dir, &self.cfg);
        }
        if only_sound && !self.state.sound {
            // Keep silent: just persist the preference locally for all future commands.
            return;
        }
        if let Some(tx) = &self.tx_cmd {
            let _ = tx.send(WorkerCmd::Set(
                pairs.into_iter().map(|(k, v)| (k.into(), v.into())).collect(),
            ));
        }
    }

    pub(crate) fn send_one(&mut self, key: &str, val: &str) {
        self.send_batch(vec![(key, val)]);
    }

    pub(crate) fn trigger_refresh(&mut self) {
        if let Some(tx) = &self.tx_cmd {
            let _ = tx.send(WorkerCmd::Refresh);
            self.last_poll = Instant::now();
            self.refreshing_until = Some(Instant::now() + Duration::from_secs(2));
        }
    }

    pub(crate) fn poll_async(&mut self) {
        if let Some(rx) = &self.rx_state {
            while let Ok(mut next) = rx.try_recv() {
                next.sound = self.cfg.sound;
                if next.online && !next.ip.is_empty() && next.ip != self.cfg.lan.ip {
                    self.cfg.lan.ip = next.ip.clone();
                    save_config(&self.dir, &self.cfg);
                }
                self.state = next;
                self.refreshing_until = None;
            }
        }
        if let Some(Ok(res)) = self.rx_login.as_ref().map(|rx| rx.try_recv()) {
            self.login.busy = false;
            self.rx_login = None;
            match res {
                Ok(LoginResult::Linked { creds }) => self.finish_link(creds),
                Ok(LoginResult::ChooseDevice(s)) => {
                    self.login.status.clear();
                    self.login.status_ok = true;
                    self.login.session = Some(s);
                }
                Err(e) => {
                    self.login.status = e;
                    self.login.status_ok = false;
                }
            }
        }
        if let Some(Ok(res)) = self.rx_pick.as_ref().map(|rx| rx.try_recv()) {
            self.login.busy = false;
            self.rx_pick = None;
            match res {
                Ok((creds, _)) => self.finish_link(creds),
                Err(e) => {
                    self.login.status = e;
                    self.login.status_ok = false;
                }
            }
        }
    }

    pub(crate) fn handle_login_action(&mut self, act: LoginAction) {
        match act {
            LoginAction::None => {}
            LoginAction::Submit => {
                let (email, pass) = (self.login.email.clone(), self.login.password.clone());
                let (tx, rx) = std::sync::mpsc::channel();
                self.login.busy = true;
                self.login.status = "Buscando tus equipos...".into();
                self.login.status_ok = true;
                self.rx_login = Some(rx);
                std::thread::spawn(move || {
                    let _ = tx.send(login_and_discover(&email, &pass));
                });
            }
            LoginAction::PickDevice { device, ip } => {
                if let Some(session) = self.login.session.clone() {
                    let (tx, rx) = std::sync::mpsc::channel();
                    self.login.busy = true;
                    self.login.status = "Vinculando equipo...".into();
                    self.login.status_ok = true;
                    self.rx_pick = Some(rx);
                    std::thread::spawn(move || {
                        let _ = tx.send(
                            fetch_lan_for_device(&session, &device, &ip)
                                .map(|c| (c, device.name)),
                        );
                    });
                }
            }
            LoginAction::UseDemo => {
                self.show_login = false;
                self.tab = Tab::Control;
            }
            LoginAction::OpenManual => {
                self.show_login = false;
                self.tab = Tab::Settings;
            }
            LoginAction::ResetSession => {
                self.login.session = None;
                self.login.status.clear();
            }
        }
    }
}
