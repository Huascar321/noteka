//! Instrumentación exclusiva del feature `native-perf` (fase 9): nunca en el binario normal.
//! Abre un workspace sintético en un almacén WebKit propio y obedece órdenes del arnés por stdin.
use serde_json::{Value, json};
use std::io::{BufRead, Write};
use tauri::WebviewWindowBuilder;

/// Almacén WebKit propio: no comparte localStorage ni preferencias con `app.noteka.desktop`.
const DATA_STORE: [u8; 16] = *b"noteka-perf-0001";

/// La ventana `main` se crea en `setup` con el almacén propio, no desde la configuración.
pub fn prepare<R: tauri::Runtime>(context: &mut tauri::Context<R>) {
    for window in &mut context.config_mut().app.windows {
        window.create = false;
    }
}

pub fn setup(app: &mut tauri::App) -> Result<(), Box<dyn std::error::Error>> {
    let workspace =
        std::env::var("NOTEKA_PERF_WORKSPACE").map_err(|_| "NOTEKA_PERF_WORKSPACE requerido")?;
    let config = app
        .config()
        .app
        .windows
        .first()
        .cloned()
        .ok_or("Ventana main ausente")?;
    let script = format!(
        "localStorage.setItem('noteka.workspace-path.v1', {});\n{}",
        serde_json::to_string(&workspace)?,
        include_str!("../../tests/native/perf.js")
    );
    let window = WebviewWindowBuilder::from_config(app.handle(), &config)?
        .data_store_identifier(DATA_STORE)
        // Sólo en medición: tapada u oculta en otro escritorio, WebKit pausa frames y la portada.
        .always_on_top(true)
        .visible_on_all_workspaces(true)
        .initialization_script(script)
        .build()?;
    let _ = window.set_focus();
    let handle = app.handle().clone();
    // Una orden por línea: `step <escenario>`, `minimize`, `restore` o `exit`.
    std::thread::spawn(move || {
        for line in std::io::stdin().lock().lines().map_while(Result::ok) {
            let command = line.trim();
            if let Some(step) = command.strip_prefix("step ") {
                let _ = window.eval(format!("window.__nPerf.step({})", Value::from(step)));
            } else if command == "minimize" {
                let ok = window.minimize().is_ok();
                report(json!({ "event": "ack", "command": command, "ok": ok }));
            } else if command == "restore" {
                let ok = window.unminimize().is_ok() && window.set_focus().is_ok();
                report(json!({ "event": "ack", "command": command, "ok": ok }));
            } else if command == "exit" {
                handle.exit(0);
                break;
            }
        }
    });
    Ok(())
}

#[tauri::command]
pub fn perf_report(report: Value) {
    self::report(report);
}

fn report(value: Value) {
    let mut out = std::io::stdout().lock();
    let _ = writeln!(out, "NOTEKA_PERF {value}");
    let _ = out.flush();
}
