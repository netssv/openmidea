use crate::config::{save_config, AppConfig};
use crate::history::{save_history, HistoryStore};
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
struct FullBackup {
    backup_version: u32,
    history: HistoryStore,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    config: Option<AppConfig>,
}

pub fn build_export_json(
    cfg: &AppConfig,
    hist: &HistoryStore,
    include_cfg: bool,
) -> Result<String, String> {
    if !include_cfg {
        return hist.to_export_json();
    }
    let bundle = FullBackup {
        backup_version: 1,
        history: hist.clone(),
        config: Some(cfg.clone()),
    };
    serde_json::to_string_pretty(&bundle).map_err(|e| format!("Error al serializar: {e}"))
}

pub fn apply_import_json(
    cfg: &mut AppConfig,
    hist: &mut HistoryStore,
    raw: &str,
) -> Result<String, String> {
    let trimmed = raw.trim();
    if let Ok(bundle) = serde_json::from_str::<FullBackup>(trimmed) {
        let hist_raw = serde_json::to_string(&bundle.history)
            .map_err(|e| format!("JSON inválido: {e}"))?;
        let mut msg = hist.import_from_json(&hist_raw)?;
        save_history(hist);
        if let Some(new_cfg) = bundle.config {
            *cfg = new_cfg;
            save_config(cfg);
            msg.push_str(" Ajustes (config.json) restaurados.");
        }
        return Ok(msg);
    }
    let msg = hist.import_from_json(trimmed)?;
    save_history(hist);
    Ok(msg)
}