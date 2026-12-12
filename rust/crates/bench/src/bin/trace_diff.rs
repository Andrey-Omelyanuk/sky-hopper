//! Compares two movement traces produced by the Rust and Godot harnesses.
//!
//! Usage:
//!   cargo run -p sky-bench --bin trace_diff -- rust_trace.json godot_trace.json

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use serde_json::Value;

const SUMMARY_FIELDS: &[&str] = &[
    "final_x",
    "final_y",
    "jump_tick",
    "landed_tick",
    "apex_tick",
    "apex_height",
    "air_time_ticks",
    "horizontal_distance",
    "max_speed",
];

fn main() -> ExitCode {
    let mut args = std::env::args().skip(1);
    let Some(rust_path) = args.next().map(PathBuf::from) else {
        eprintln!("usage: trace_diff <rust_trace.json> <godot_trace.json>");
        return ExitCode::from(2);
    };
    let Some(godot_path) = args.next().map(PathBuf::from) else {
        eprintln!("usage: trace_diff <rust_trace.json> <godot_trace.json>");
        return ExitCode::from(2);
    };

    let rust = match load(&rust_path) {
        Ok(v) => v,
        Err(e) => {
            eprintln!("error: {}: {e}", rust_path.display());
            return ExitCode::FAILURE;
        }
    };
    let godot = match load(&godot_path) {
        Ok(v) => v,
        Err(e) => {
            eprintln!("error: {}: {e}", godot_path.display());
            return ExitCode::FAILURE;
        }
    };

    println!("rust  = {} ({})", label(&rust), rust_path.display());
    println!("godot = {} ({})", label(&godot), godot_path.display());
    println!();
    println!(
        "{:<20} {:>14} {:>14} {:>14}",
        "summary", "rust", "godot", "delta"
    );

    for field in SUMMARY_FIELDS {
        let a = number(&rust, field);
        let b = number(&godot, field);
        let delta = match (a, b) {
            (Some(a), Some(b)) => format!("{:.4}", b - a),
            _ => "-".to_string(),
        };
        println!(
            "{:<20} {:>14} {:>14} {:>14}",
            field,
            format_value(a),
            format_value(b),
            delta
        );
    }

    println!();
    compare_frames(&rust, &godot);
    ExitCode::SUCCESS
}

fn load(path: &Path) -> Result<Value, Box<dyn std::error::Error>> {
    let text = std::fs::read_to_string(path)?;
    Ok(serde_json::from_str(&text)?)
}

fn label(trace: &Value) -> &str {
    trace
        .get("engine")
        .and_then(Value::as_str)
        .unwrap_or("unknown")
}

fn number(trace: &Value, field: &str) -> Option<f64> {
    trace.get("summary")?.get(field)?.as_f64()
}

fn format_value(value: Option<f64>) -> String {
    match value {
        Some(v) => format!("{v:.4}"),
        None => "-".to_string(),
    }
}

fn compare_frames(rust: &Value, godot: &Value) {
    let (Some(rust), Some(godot)) = (
        rust.get("frames").and_then(Value::as_array),
        godot.get("frames").and_then(Value::as_array),
    ) else {
        println!("frames: одна из траекторий не содержит кадров");
        return;
    };

    let count = rust.len().min(godot.len());
    if rust.len() != godot.len() {
        println!(
            "frames: разная длина (rust {}, godot {}), сравниваю {}",
            rust.len(),
            godot.len(),
            count
        );
    }

    let mut max_dx = 0.0_f64;
    let mut max_dy = 0.0_f64;
    let mut max_dvx = 0.0_f64;
    let mut max_dvy = 0.0_f64;
    let mut worst_tick = 0_u64;

    for i in 0..count {
        let (Some(r), Some(g)) = (rust.get(i), godot.get(i)) else {
            continue;
        };
        let dx = diff(r, g, "x");
        let dy = diff(r, g, "y");
        let dvx = diff(r, g, "vx");
        let dvy = diff(r, g, "vy");
        if dy.abs() > max_dy.abs() {
            worst_tick = r.get("tick").and_then(Value::as_u64).unwrap_or(i as u64);
        }
        max_dx = max_dx.max(dx.abs());
        max_dy = max_dy.max(dy.abs());
        max_dvx = max_dvx.max(dvx.abs());
        max_dvy = max_dvy.max(dvy.abs());
    }

    println!(
        "frames: {count}; max |dx|={max_dx:.3}, |dy|={max_dy:.3}, |dvx|={max_dvx:.3}, |dvy|={max_dvy:.3} (worst y tick {worst_tick})"
    );
}

fn diff(a: &Value, b: &Value, field: &str) -> f64 {
    let a = a.get(field).and_then(Value::as_f64).unwrap_or(0.0);
    let b = b.get(field).and_then(Value::as_f64).unwrap_or(0.0);
    b - a
}
