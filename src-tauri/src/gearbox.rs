//! The H-pattern shifter's catalogue, and the one real mutation this app
//! makes: writing `model` into Claude Code's settings.json. The page never
//! sends a model name; it sends a provider id and a gear number, and the
//! only value that can reach the file is the `apply` the catalogue carries.
use serde_json::{json, Value};
use std::sync::OnceLock;

use crate::paths::claude_settings;

pub const MODEL_OPTIONS: [(&str, &str); 4] =
    [("fable", "Fable 5.2"), ("opus", "Opus 5.5"), ("sonnet", "Sonnet 5.5"), ("haiku", "Haiku 5.5")];

pub fn model_options() -> Value {
    MODEL_OPTIONS.iter().map(|(v, l)| json!({ "value": v, "label": l })).collect()
}

/// `opus[1m]` and friends: the suffix picks a context window, not a model.
/// A pinned full id (`claude-opus-5-5`) is named the way the header names it.
pub fn label_for(value: &str) -> String {
    let base = value.split('[').next().unwrap_or(value);
    MODEL_OPTIONS.iter().find(|(v, _)| *v == value || *v == base).map(|(_, l)| l.to_string()).unwrap_or_else(|| crate::session::pretty_model(value))
}

pub fn model_family(value: &str) -> Option<String> {
    let f: String = value.to_ascii_lowercase().split('[').next().unwrap_or("").trim_start_matches("claude-").chars().filter(|c| c.is_ascii_lowercase()).collect();
    if f.is_empty() { None } else { Some(f) }
}

pub fn providers() -> &'static Value {
    static CATALOG: OnceLock<Value> = OnceLock::new();
    CATALOG.get_or_init(|| json!([
        { "id": "anthropic", "emoji": "✴️", "name": "Anthropic", "product": "Claude Code", "accent": "#D97757", "configurable": true,
          "note": "Engaging a gear writes settings.json. Claude Code reads it when a session starts, so a running window keeps its current model.",
          "gears": [
            { "gear": 1, "label": "Fable 5.2", "detail": "most capable", "apply": "fable" },
            { "gear": 2, "label": "Opus 5.5", "detail": "flagship", "apply": "opus" },
            { "gear": 3, "label": "Sonnet 5.5", "detail": "balanced", "apply": "sonnet" },
            { "gear": 4, "label": "Haiku 5.5", "detail": "fast", "apply": "haiku" } ] },
        { "id": "openai", "emoji": "🌀", "name": "OpenAI", "product": "Codex CLI", "accent": "#10A37F", "configurable": false,
          "note": "Codex keeps its model in config.toml. This dashboard does not edit TOML, so a gear here records your choice without changing Codex.",
          // replaced by the list Codex itself keeps on this machine, when it has one: see `all_makes`
          "gears": [
            { "gear": 1, "label": "GPT-6.2 Astra", "detail": "frontier" }, { "gear": 2, "label": "GPT-6.2 Sol", "detail": "workhorse" },
            { "gear": 3, "label": "GPT-6.1 Terra", "detail": "balanced" }, { "gear": 4, "label": "GPT-6 Luna", "detail": "fast" },
            { "gear": 5, "label": "GPT-6 Astra", "detail": "previous frontier" } ] },
        { "id": "ollama", "emoji": "🦙", "name": "Ollama", "product": "Local models", "accent": "#7C6F64", "configurable": false,
          "note": "One gear per model found on this machine. Ollama runs whichever model a request names, so the lever follows the model in use rather than setting it.",
          // filled in from what Ollama has installed: see `all_makes`
          "gears": [] },
        { "id": "google", "emoji": "✨", "name": "Google", "product": "Gemini CLI", "accent": "#4285F4", "configurable": false,
          "note": "No reader is implemented for Gemini CLI yet, so this gate records a choice only.",
          "gears": [
            { "gear": 1, "label": "Gemini 4 Carbon", "detail": "strongest reasoning" }, { "gear": 2, "label": "Gemini 4 Neon", "detail": "frontier, faster" },
            { "gear": 3, "label": "Gemini 4 Hydrogen", "detail": "everyday" }, { "gear": 4, "label": "Gemini 3.8 Flash", "detail": "previous Flash" },
            { "gear": 5, "label": "Gemini 3.5 Flash-Lite", "detail": "lightest" } ] },
        { "id": "xai", "emoji": "✖️", "name": "xAI", "product": "Grok", "accent": "#8E8E93", "configurable": false,
          "note": "Display only — no local CLI is read for xAI.",
          "gears": [ { "gear": 1, "label": "Grok 4.7", "detail": "flagship" }, { "gear": 2, "label": "Grok 4.6", "detail": "previous" }, { "gear": 3, "label": "Grok 4.3", "detail": "lighter" } ] },
        { "id": "meta", "emoji": "♾️", "name": "Meta", "product": "Muse", "accent": "#0866FF", "configurable": false,
          "note": "Display only — no local CLI is read for Meta.",
          "gears": [ { "gear": 1, "label": "Muse Wonder", "detail": "most capable, preview" }, { "gear": 2, "label": "Muse Spark 1.3", "detail": "recommended" }, { "gear": 3, "label": "Muse Ember", "detail": "low cost" }, { "gear": 4, "label": "Muse Glimmer", "detail": "open weights, local" } ] },
        { "id": "mistral", "emoji": "🌬️", "name": "Mistral", "product": "Le Chat", "accent": "#FA520F", "configurable": false,
          "note": "Display only — no local CLI is read for Mistral.",
          "gears": [ { "gear": 1, "label": "Mistral Large 4", "detail": "largest" }, { "gear": 2, "label": "Mistral Small 4", "detail": "fast" }, { "gear": 3, "label": "Ministral 3", "detail": "edge" }, { "gear": 4, "label": "Mistral Medium 3.5", "detail": "previous" } ] },
        { "id": "deepseek", "emoji": "🐋", "name": "DeepSeek", "product": "DeepSeek", "accent": "#4D6BFE", "configurable": false,
          "note": "Display only — no local CLI is read for DeepSeek.",
          "gears": [ { "gear": 1, "label": "DeepSeek-V4-Pro", "detail": "flagship" }, { "gear": 2, "label": "DeepSeek-V4.1-Flash", "detail": "fast" } ] },
        { "id": "cohere", "emoji": "🔗", "name": "Cohere", "product": "Command", "accent": "#39594D", "configurable": false,
          "note": "Display only — no local CLI is read for Cohere.",
          "gears": [ { "gear": 1, "label": "Command A+", "detail": "flagship" }, { "gear": 2, "label": "Command A", "detail": "previous" }, { "gear": 3, "label": "Command R7B", "detail": "small, fast" } ] }
    ]))
}

/// Every make, with the gears this machine can vouch for: Ollama's are the
/// models it has installed, and Codex's the models its own picker lists.
pub fn all_makes() -> Value {
    let mut list = providers().clone();
    let codex = crate::codex::gears();
    for make in list.as_array_mut().into_iter().flatten() {
        if make["id"] == "ollama" {
            make["gears"] = crate::ollama::gears();
        }
        // a Codex that has not fetched its list yet keeps the plate's own gears
        if make["id"] == "openai" && codex.as_array().is_some_and(|g| !g.is_empty()) {
            make["gears"] = codex.clone();
        }
    }
    list
}

/// What the page draws: only the makes found on this machine, so the shifter
/// offers what can actually be driven. With nothing found, every make is
/// shown rather than an empty plate.
pub fn catalog(found: &[String]) -> Value {
    let all = all_makes();
    let kept: Vec<Value> = all.as_array().map(|l| l.iter().filter(|p| found.iter().any(|f| p["id"] == f.as_str())).cloned().collect()).unwrap_or_default();
    if kept.is_empty() { all } else { Value::Array(kept) }
}

/// The gear on a make's plate whose label is this model's, as shifter state:
/// how the lever follows the model in use.
pub fn gear_for(catalog: &Value, provider_id: &str, label: &str, previous: &Value) -> Option<Value> {
    let provider = catalog.as_array()?.iter().find(|p| p["id"] == provider_id)?;
    let gear = provider["gears"].as_array()?.iter().find(|g| g["label"] == label)?;
    Some(json!({ "providerId": provider_id, "gear": gear["gear"], "label": label, "previous": previous }))
}

pub struct Found {
    pub configurable: bool,
    pub label: String,
    pub apply: Option<String>,
}

pub fn find_gear(provider_id: &str, gear: i64) -> Option<Found> {
    let makes = all_makes();
    let provider = makes.as_array()?.iter().find(|p| p["id"] == provider_id)?;
    let g = provider["gears"].as_array()?.iter().find(|g| g["gear"].as_i64() == Some(gear))?;
    Some(Found {
        configurable: provider["configurable"].as_bool().unwrap_or(false),
        label: g["label"].as_str().unwrap_or("").to_string(),
        apply: g.get("apply").and_then(|v| v.as_str()).map(str::to_string),
    })
}

/// Write `model` into settings.json: refused for a value outside the list,
/// a missing or unparseable file (rewriting one would destroy content), and
/// done atomically with a one-time backup and a 0600 temp file, since that
/// file can carry API keys and hook commands.
pub fn write_model(value: &str) -> Value {
    if !MODEL_OPTIONS.iter().any(|(v, _)| *v == value) {
        return json!({ "ok": false, "reason": "unknown_model" });
    }
    let Some(target) = claude_settings() else { return json!({ "ok": false, "reason": "no_settings_file" }) };
    let raw = match std::fs::read_to_string(&target) {
        Ok(t) => t,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return json!({ "ok": false, "reason": "no_settings_file" }),
        Err(_) => return json!({ "ok": false, "reason": "unreadable" }),
    };
    let mut settings: Value = match serde_json::from_str(&raw) {
        Ok(v @ Value::Object(_)) => v,
        _ => return json!({ "ok": false, "reason": "malformed_settings" }),
    };
    if settings.get("model").and_then(|v| v.as_str()) == Some(value) {
        return json!({ "ok": true, "model": value });
    }
    let backup = target.with_file_name(format!("{}.speedometer.bak", target.file_name().and_then(|n| n.to_str()).unwrap_or("settings.json")));
    if !backup.exists() {
        // as private as the original; a missing backup must not block the change
        let _ = write_private(&backup, &raw);
    }
    settings["model"] = json!(value);
    let tmp = target.with_file_name(format!("{}.tmp-{}", target.file_name().and_then(|n| n.to_str()).unwrap_or("settings.json"), std::process::id()));
    let text = serde_json::to_string_pretty(&settings).unwrap_or_default() + "\n";
    let written = write_private(&tmp, &text).and_then(|_| std::fs::rename(&tmp, &target));
    if written.is_err() {
        let _ = std::fs::remove_file(&tmp);
        return json!({ "ok": false, "reason": "write_failed" });
    }
    json!({ "ok": true, "model": value })
}

#[cfg(unix)]
fn write_private(path: &std::path::Path, text: &str) -> std::io::Result<()> {
    use std::io::Write;
    use std::os::unix::fs::OpenOptionsExt;
    let mut f = std::fs::OpenOptions::new().write(true).create(true).truncate(true).mode(0o600).open(path)?;
    f.write_all(text.as_bytes())
}
#[cfg(not(unix))]
fn write_private(path: &std::path::Path, text: &str) -> std::io::Result<()> {
    std::fs::write(path, text)
}

/// Engage a gear: resolve it against the catalogue, write the model where
/// the provider is configurable, and advance the shifter's state only once
/// the file actually changed. Reverse re-engages `previous`.
pub fn engage(gearbox: &mut Value, provider_id: &str, gear: &Value) -> Value {
    let (provider_id, gear_number) = if gear.as_str() == Some("R") {
        let Some(back) = gearbox.get("previous").filter(|p| p.is_object()).cloned() else { return json!({ "ok": false, "reason": "nothing_to_reverse_to" }) };
        (back["providerId"].as_str().unwrap_or("").to_string(), back["gear"].as_i64().unwrap_or(0))
    } else {
        (provider_id.to_string(), gear.as_i64().or_else(|| gear.as_str().and_then(|s| s.parse().ok())).unwrap_or(0))
    };
    let Some(found) = find_gear(&provider_id, gear_number) else { return json!({ "ok": false, "reason": "unknown_gear" }) };
    let applied = json!({ "providerId": provider_id, "gear": gear_number, "label": found.label });
    let mut wrote = false;
    if found.configurable {
        if let Some(apply) = &found.apply {
            let write = write_model(apply);
            if write["ok"] != true {
                return json!({ "ok": false, "reason": write["reason"], "gear": applied });
            }
            wrote = true;
        }
    }
    let changed = gearbox["providerId"] != applied["providerId"] || gearbox["gear"] != applied["gear"];
    let previous = if changed && !gearbox["gear"].is_null() {
        json!({ "providerId": gearbox["providerId"], "gear": gearbox["gear"], "label": gearbox["label"] })
    } else {
        gearbox["previous"].clone()
    };
    *gearbox = json!({ "providerId": applied["providerId"], "gear": applied["gear"], "label": applied["label"], "previous": previous });
    // `applied: false` means recorded, but nothing on disk changed
    json!({ "ok": true, "gearbox": gearbox.clone(), "applied": wrote, "label": found.label })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn labels_and_families() {
        assert_eq!(label_for("opus"), "Opus 5.5");
        assert_eq!(label_for("opus[1m]"), "Opus 5.5");
        assert_eq!(label_for("fable"), "Fable 5.2");
        assert_eq!(label_for("haiku"), "Haiku 5.5");
        // a pinned full id reads as its gear does, so the lever follows it
        assert_eq!(label_for("claude-fable-5-2"), "Fable 5.2");
        assert_eq!(label_for("claude-opus-5-5[1m]"), "Opus 5.5");
        assert_eq!(label_for("claude-mystery"), "Mystery");
        assert_eq!(model_family("claude-opus-5-5[1m]").as_deref(), Some("opus"));
        assert_eq!(model_family("[1m]"), None);
        assert!(find_gear("anthropic", 2).unwrap().apply.as_deref() == Some("opus"));
        assert!(find_gear("openai", 1).unwrap().apply.is_none());
        assert!(find_gear("anthropic", 9).is_none());
    }

    #[test]
    fn the_page_gets_only_the_makes_found_and_the_lever_follows_the_model() {
        let ids = |c: &Value| c.as_array().unwrap().iter().map(|p| p["id"].as_str().unwrap().to_string()).collect::<Vec<_>>();
        let found = catalog(&["ollama".to_string(), "anthropic".to_string()]);
        assert_eq!(ids(&found), vec!["anthropic", "ollama"], "the plate's own order is kept");
        assert_eq!(ids(&catalog(&[])).len(), providers().as_array().unwrap().len(), "nothing found shows everything");
        let prev = json!({ "providerId": "anthropic", "gear": 4, "label": "Haiku 5.5" });
        let g = gear_for(&found, "anthropic", "Sonnet 5.5", &prev).unwrap();
        assert_eq!((g["gear"].as_i64(), g["providerId"].as_str(), g["previous"]["gear"].as_i64()), (Some(3), Some("anthropic"), Some(4)));
        assert!(gear_for(&found, "anthropic", "a model with no gear", &prev).is_none());
        assert!(gear_for(&found, "openai", "GPT-6 Astra", &prev).is_none(), "a make that was not found has no plate");
    }

    #[test]
    fn the_catalogue_only_applies_values_write_model_accepts() {
        for p in providers().as_array().unwrap() {
            for g in p["gears"].as_array().unwrap() {
                if let Some(apply) = g.get("apply").and_then(|v| v.as_str()) {
                    assert!(p["configurable"] == true, "{} is not configurable", p["id"]);
                    assert!(MODEL_OPTIONS.iter().any(|(v, _)| *v == apply), "{apply} would be refused");
                    // one name per model: the gear, the chip and the settings list agree
                    assert_eq!(g["label"], label_for(apply));
                }
            }
        }
    }

    #[test]
    fn a_gear_on_a_display_only_make_is_recorded_and_reverse_goes_back() {
        let mut gb = crate::ui::default_gearbox();
        // Google's plate: OpenAI's gears are whatever Codex lists on the machine running this
        let r = engage(&mut gb, "google", &json!(2));
        assert_eq!((r["ok"].as_bool(), r["applied"].as_bool(), r["label"].as_str()), (Some(true), Some(false), Some("Gemini 4 Neon")));
        assert_eq!(gb["gear"], 2);
        assert!(gb["previous"].is_null(), "nothing was engaged before");
        engage(&mut gb, "google", &json!(5));
        assert_eq!(gb["previous"]["gear"], 2);
        let r = engage(&mut gb, "whatever", &json!("R"));
        assert_eq!((r["ok"].as_bool(), gb["gear"].as_i64()), (Some(true), Some(2)));
        assert_eq!(engage(&mut gb, "google", &json!(42))["reason"], "unknown_gear");
        let mut fresh = crate::ui::default_gearbox();
        assert_eq!(engage(&mut fresh, "google", &json!("R"))["reason"], "nothing_to_reverse_to");
    }

    #[test]
    fn write_model_keeps_the_file_intact_and_backs_it_up_once() {
        let dir = std::env::temp_dir().join(format!("speedo-settings-{}", std::process::id()));
        let _ = std::fs::create_dir_all(&dir);
        // CLAUDE_CONFIG_DIR is authoritative for where settings.json lives
        unsafe { std::env::set_var("CLAUDE_CONFIG_DIR", &dir) };
        let target = dir.join("settings.json");
        assert_eq!(write_model("opus")["reason"], "no_settings_file");
        std::fs::write(&target, "{\"model\": \"haiku\", \"hooks\": {\"keep\": true}}").unwrap();
        assert_eq!(write_model("gpt-9")["reason"], "unknown_model");
        assert_eq!(write_model("opus")["ok"], true);
        let after: Value = serde_json::from_str(&std::fs::read_to_string(&target).unwrap()).unwrap();
        assert_eq!((after["model"].as_str(), after["hooks"]["keep"].as_bool()), (Some("opus"), Some(true)));
        assert!(std::fs::read_to_string(dir.join("settings.json.speedometer.bak")).unwrap().contains("haiku"));
        // the backup is a copy of a file that can hold API keys: as private as the original
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = std::fs::metadata(dir.join("settings.json.speedometer.bak")).unwrap().permissions().mode();
            assert_eq!(mode & 0o777, 0o600);
        }
        assert_eq!(write_model("opus")["ok"], true, "already set is fine");
        std::fs::write(&target, "{ not json").unwrap();
        assert_eq!(write_model("sonnet")["reason"], "malformed_settings");
        assert!(std::fs::read_to_string(&target).unwrap().contains("not json"), "a file that cannot be parsed is never rewritten");
        unsafe { std::env::remove_var("CLAUDE_CONFIG_DIR") };
        let _ = std::fs::remove_dir_all(&dir);
    }
}
