//! The Prism Survey desktop app: a window around the React interface, with one door to the engine.
//!
//! The interface calls `invoke('call', { cmd, args })`; this file hands it to the same command layer the tests use, so
//! what ships is what was tested. Nothing here decides anything. The `update.` commands are the window's own (the Help
//! tab's Check for Updates, see `updates.rs`) and never reach the engine, which makes no network connection for them.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod demo;
mod signed;
mod updates;

use prismsurvey_api::{Api, ApiError};
use serde_json::Value;
use std::sync::Mutex;
use tauri::State;

struct Engine(Mutex<Api>);

#[tauri::command]
async fn call(app: tauri::AppHandle, cmd: String, args: Option<Value>, engine: State<'_, Engine>) -> Result<Value, ApiError> {
    if let Some(what) = cmd.strip_prefix("update.") {
        // Demo mode (Studio's tutorial videos): nothing connects, as if the program were offline.
        if demo::active() && what != "state" {
            return Err(ApiError::new("update_failed", "Demo mode: Prism Survey makes no network connection while a video is recorded."));
        }
        let feed = updates::Feed::built_in();
        let back = updates::Feed::rollback();
        let answer = match what {
            "state" => Ok(updates::state(&app, &feed, &back)),
            "check" => updates::check(&app, &feed).await,
            "install" => updates::install(&app, &feed).await,
            "rollbackCheck" => updates::rollback(&app, &back, false).await,
            "rollback" => updates::rollback(&app, &back, true).await,
            other => Err(format!("There is no command update.{other}.")),
        };
        return answer.map_err(|m| ApiError::new("update_failed", m));
    }
    let mut api = engine.0.lock().map_err(|_| ApiError::new("internal", "the engine stopped after an earlier failure; close and reopen Prism Survey"))?;
    api.call(&cmd, args.unwrap_or(Value::Null))
}

/// In demo mode: empties the workspace, puts a fresh copy of stage `name` in it, starts the engine afresh and gives the stage's
/// plan (what the page opens, ui/src/demo.ts). Refused outside demo mode.
#[tauri::command]
fn demo_load(name: String, engine: State<'_, Engine>) -> Result<Value, String> {
    let s = demo::get().ok_or("Not in demo mode.")?;
    let mut api = engine.0.lock().unwrap_or_else(|e| e.into_inner());
    let plan = demo::load(s, &name)?;
    *api = Api::new(&demo::config(s), &s.workspace);
    Ok(plan)
}

/// In demo mode: the next answer of a box for choosing a file of one of `kinds` (the first kind the stage offers anything for).
#[tauri::command]
fn demo_next(kinds: Vec<String>) -> Vec<String> {
    demo::get().map(|s| demo::next(s, &kinds)).unwrap_or_default()
}

/// In demo mode: where a box for saving `name` saves it (a scale or questionnaire in the library, anything else in Exports).
#[tauri::command]
fn demo_save_path(name: String) -> Option<String> {
    demo::get().and_then(|s| demo::save_path(s, &name))
}

fn main() {
    // OpenStage Studio's demo mode, for its tutorial videos: off unless the window was started with Studio's flags (demo.rs).
    let demo = demo::get().cloned();
    let api = match &demo {
        Some(d) => {
            if let Err(e) = demo::prepare(d) {
                eprintln!("Demo mode could not make its workspace: {e}");
            }
            Api::new(&demo::config(d), &d.workspace)
        }
        None => Api::from_env(),
    };
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .manage(Engine(Mutex::new(api)))
        .setup(move |app| {
            // The window is made here, not from the configuration alone (it says create: false), so demo mode can give it its
            // own browser data and hand the page its settings before the page's own scripts run.
            let config = app.config().app.windows.first().cloned().expect("the configuration describes the main window");
            let mut window = tauri::WebviewWindowBuilder::from_config(app.handle(), &config)?;
            if let Some(d) = &demo {
                window = window.data_directory(demo::window_data()).initialization_script(demo::init_script(d));
            }
            let built = window.build()?;
            if let Some(d) = &demo {
                demo::arrange(&built, d)?;
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![call, demo_load, demo_next, demo_save_path])
        .run(tauri::generate_context!())
        .expect("Prism Survey could not start its window");
}

#[cfg(test)]
mod tests {
    /// Tests always unwind, whatever the profile says, so the setting itself is checked: with it, a PDF that makes the
    /// reader panic closes the window and anything unsaved is lost.
    #[test]
    fn the_shipped_program_lets_a_panic_be_caught() {
        let manifest = include_str!("../Cargo.toml");
        for line in manifest.lines().map(|l| l.split('#').next().unwrap_or("")) {
            let line: String = line.chars().filter(|c| !c.is_whitespace()).collect();
            assert!(!line.contains("panic="), "a release profile sets how panics end: {line}");
        }
    }
}
