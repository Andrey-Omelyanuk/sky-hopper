//! Compares a Rust benchmark report with a Godot scaling report.
//!
//! The two runners measure different things (a fixed simulation tick vs a full
//! physics frame), so this tool prints both numbers and their delta instead of
//! pretending they are directly equivalent. It also normalises the two field
//! layouts, because the Godot harness keeps a few legacy flat fields.
//!
//! Usage:
//!   sky-compare <rust_report.json> <godot_report.json> [--json] [--strict]
//!
//! `--strict` exits with failure when the scenario parameters differ (for
//! example memory probes or solids), which is useful in CI.

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use serde_json::{json, Value};

#[derive(Clone, Copy)]
struct Metric {
    label: &'static str,
    rust: &'static [&'static str],
    godot: &'static [&'static str],
    precision: usize,
    ratio: bool,
}

const METRICS: &[Metric] = &[
    Metric {
        label: "entities",
        rust: &["entities"],
        godot: &["entities"],
        precision: 0,
        ratio: false,
    },
    Metric {
        label: "coins",
        rust: &["coins"],
        godot: &["coins"],
        precision: 0,
        ratio: false,
    },
    Metric {
        label: "blocking",
        rust: &["blocking"],
        godot: &["blocking"],
        precision: 0,
        ratio: false,
    },
    Metric {
        label: "ticks",
        rust: &["ticks"],
        godot: &["ticks"],
        precision: 0,
        ratio: false,
    },
    Metric {
        label: "tick p50 ms",
        rust: &["tick_ms_p50"],
        godot: &["tick_ms_p50"],
        precision: 3,
        ratio: true,
    },
    Metric {
        label: "tick p95 ms",
        rust: &["tick_ms_p95"],
        godot: &["tick_ms_p95"],
        precision: 3,
        ratio: true,
    },
    Metric {
        label: "tick max ms",
        rust: &["tick_ms_max"],
        godot: &["tick_ms_max"],
        precision: 3,
        ratio: true,
    },
    Metric {
        label: "tick mean ms",
        rust: &["tick_ms_mean"],
        godot: &["tick_ms_mean"],
        precision: 3,
        ratio: true,
    },
    Metric {
        label: "total ms",
        rust: &["total_ms"],
        godot: &["total_ms"],
        precision: 3,
        ratio: true,
    },
    Metric {
        label: "ticks/s",
        rust: &["ticks_per_sec"],
        godot: &["ticks_per_sec"],
        precision: 0,
        ratio: true,
    },
    Metric {
        label: "memory objects",
        rust: &["synthetic.memory"],
        godot: &["synthetic.memory", "memory_probes"],
        precision: 0,
        ratio: false,
    },
    Metric {
        label: "solids",
        rust: &["synthetic.solids"],
        godot: &["synthetic.solids", "synthetic_solids"],
        precision: 0,
        ratio: false,
    },
    Metric {
        label: "memory entries",
        rust: &["memory.entries"],
        godot: &["memory.entries", "fog_entries"],
        precision: 0,
        ratio: false,
    },
    Metric {
        label: "seen cells",
        rust: &["memory.seen_cells"],
        godot: &["memory.seen_cells", "seen_cells"],
        precision: 0,
        ratio: false,
    },
    Metric {
        label: "rss kb",
        rust: &["rss_kb"],
        godot: &["rss_kb"],
        precision: 0,
        ratio: false,
    },
    Metric {
        label: "godot static kb",
        rust: &[],
        godot: &["static_memory_kb"],
        precision: 0,
        ratio: false,
    },
];

const SCENARIO_FIELDS: &[(&str, &[&str], &[&str])] = &[
    (
        "memory objects",
        &["synthetic.memory"],
        &["synthetic.memory", "memory_probes"],
    ),
    (
        "solids",
        &["synthetic.solids"],
        &["synthetic.solids", "synthetic_solids"],
    ),
    ("ticks", &["ticks"], &["ticks"]),
    (
        "seed",
        &["synthetic.seed", "seed"],
        &["synthetic.seed", "seed"],
    ),
];

fn main() -> ExitCode {
    let mut paths = Vec::new();
    let mut as_json = false;
    let mut strict = false;
    for arg in std::env::args().skip(1) {
        match arg.as_str() {
            "--json" => as_json = true,
            "--strict" => strict = true,
            "-h" | "--help" => {
                print_help();
                return ExitCode::SUCCESS;
            }
            other if other.starts_with('-') => {
                eprintln!("error: unknown argument: {other}");
                return ExitCode::from(2);
            }
            other => paths.push(PathBuf::from(other)),
        }
    }

    if paths.len() != 2 {
        eprintln!("usage: sky-compare <rust_report.json> <godot_report.json> [--json] [--strict]");
        return ExitCode::from(2);
    }

    let rust = match load(&paths[0]) {
        Ok(value) => value,
        Err(error) => {
            eprintln!("error: {}: {error}", paths[0].display());
            return ExitCode::FAILURE;
        }
    };
    let godot = match load(&paths[1]) {
        Ok(value) => value,
        Err(error) => {
            eprintln!("error: {}: {error}", paths[1].display());
            return ExitCode::FAILURE;
        }
    };

    let comparison = compare(&rust, &godot);
    if as_json {
        println!(
            "{}",
            serde_json::to_string_pretty(&comparison).expect("comparison is serializable")
        );
    } else {
        print_table(&paths, &rust, &godot, &comparison);
    }

    let warnings = comparison["warnings"].as_array().map(Vec::len).unwrap_or(0);
    if strict && warnings > 0 {
        return ExitCode::FAILURE;
    }

    ExitCode::SUCCESS
}

fn load(path: &Path) -> Result<Value, Box<dyn std::error::Error>> {
    let text = std::fs::read_to_string(path)?;
    Ok(serde_json::from_str(&text)?)
}

fn compare(rust: &Value, godot: &Value) -> Value {
    let metrics: Vec<Value> = METRICS
        .iter()
        .filter_map(|metric| {
            let rust_value = number(rust, metric.rust);
            let godot_value = number(godot, metric.godot);
            if rust_value.is_none() && godot_value.is_none() {
                return None;
            }

            let delta = match (rust_value, godot_value) {
                (Some(rust_value), Some(godot_value)) => Some(godot_value - rust_value),
                _ => None,
            };
            let ratio = match (rust_value, godot_value) {
                (Some(rust_value), Some(godot_value))
                    if metric.ratio && rust_value.abs() > f64::EPSILON =>
                {
                    Some(godot_value / rust_value)
                }
                _ => None,
            };

            Some(json!({
                "label": metric.label,
                "rust": rust_value,
                "godot": godot_value,
                "delta": delta,
                "ratio": ratio,
                "precision": metric.precision,
            }))
        })
        .collect();

    json!({
        "rust": {
            "engine": label(rust),
            "scenario": scenario(rust),
            "level": level(rust),
        },
        "godot": {
            "engine": label(godot),
            "scenario": scenario(godot),
            "level": level(godot),
        },
        "warnings": scenario_warnings(rust, godot),
        "metrics": metrics,
    })
}

fn scenario_warnings(rust: &Value, godot: &Value) -> Vec<String> {
    let mut warnings = Vec::new();

    for (name, rust_paths, godot_paths) in SCENARIO_FIELDS {
        let Some(rust_value) = number(rust, rust_paths) else {
            continue;
        };
        let Some(godot_value) = number(godot, godot_paths) else {
            continue;
        };
        if (rust_value - godot_value).abs() > f64::EPSILON {
            warnings.push(format!(
                "{name}: rust={rust_value:.0}, godot={godot_value:.0}"
            ));
        }
    }

    warnings
}

fn print_table(paths: &[PathBuf], rust: &Value, godot: &Value, comparison: &Value) {
    println!(
        "rust  = {} · {} · {} ({})",
        label(rust),
        scenario(rust),
        level(rust),
        paths[0].display()
    );
    println!(
        "godot = {} · {} · {} ({})",
        label(godot),
        scenario(godot),
        level(godot),
        paths[1].display()
    );
    println!();
    println!(
        "{:<20} {:>14} {:>14} {:>14} {:>10}",
        "metric", "rust", "godot", "delta", "ratio"
    );

    if let Some(metrics) = comparison["metrics"].as_array() {
        for metric in metrics {
            let precision = metric["precision"].as_u64().unwrap_or(3) as usize;
            let rust_value = metric["rust"].as_f64();
            let godot_value = metric["godot"].as_f64();
            let delta = metric["delta"].as_f64();
            let ratio = metric["ratio"].as_f64();

            println!(
                "{:<20} {:>14} {:>14} {:>14} {:>10}",
                metric["label"].as_str().unwrap_or("?"),
                format_value(rust_value, precision),
                format_value(godot_value, precision),
                format_value(delta, precision),
                match ratio {
                    Some(ratio) => format!("{ratio:.2}x"),
                    None => "-".to_string(),
                },
            );
        }
    }

    let warnings = comparison["warnings"]
        .as_array()
        .cloned()
        .unwrap_or_default();
    if !warnings.is_empty() {
        println!();
        println!("warnings:");
        for warning in warnings {
            if let Some(warning) = warning.as_str() {
                println!("  - {warning}");
            }
        }
    }
}

fn number(value: &Value, paths: &[&str]) -> Option<f64> {
    paths.iter().find_map(|path| {
        resolve(value, path).and_then(|value| {
            value
                .as_f64()
                .or_else(|| value.as_u64().map(|value| value as f64))
                .or_else(|| value.as_i64().map(|value| value as f64))
        })
    })
}

fn resolve<'a>(value: &'a Value, path: &str) -> Option<&'a Value> {
    let mut current = value;
    for part in path.split('.') {
        current = current.get(part)?;
    }
    Some(current)
}

fn label(value: &Value) -> &str {
    value
        .get("engine")
        .and_then(Value::as_str)
        .unwrap_or("unknown")
}

fn scenario(value: &Value) -> &str {
    value
        .get("scenario")
        .and_then(Value::as_str)
        .or_else(|| value.get("mode").and_then(Value::as_str))
        .unwrap_or("?")
}

fn level(value: &Value) -> &str {
    value
        .get("level_name")
        .and_then(Value::as_str)
        .or_else(|| value.get("level").and_then(Value::as_str))
        .unwrap_or("?")
}

fn format_value(value: Option<f64>, precision: usize) -> String {
    match value {
        Some(value) => format!("{value:.precision$}"),
        None => "-".to_string(),
    }
}

fn print_help() {
    println!(
        "sky-compare — normalise Rust and Godot benchmark reports\n\
         \n\
         USAGE:\n    sky-compare <rust_report.json> <godot_report.json> [OPTIONS]\n\
         \n\
         OPTIONS:\n\
         \x20   --json     Print the comparison as JSON\n\
         \x20   --strict   Fail when scenario parameters differ\n\
         \x20   -h, --help Show this help"
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_rust() -> Value {
        json!({
            "engine": "rust-sim",
            "scenario": "empty-tick",
            "level_name": "level1_night_hills",
            "entities": 1040,
            "tick_ms_p50": 0.25,
            "tick_ms_p95": 0.5,
            "ticks": 300,
            "synthetic": {"memory": 1000, "solids": 0, "seed": 1},
            "memory": {"entries": 1040, "seen_cells": 1200}
        })
    }

    fn sample_godot() -> Value {
        json!({
            "engine": "godot",
            "mode": "scaling",
            "memory_probes": 1000,
            "synthetic_solids": 0,
            "ticks": 300,
            "seed": 1,
            "fog_entries": 1040,
            "seen_cells": 900,
            "tick_ms_p50": 2.5,
            "tick_ms_p95": 4.0,
            "tick_ms_mean": 2.8,
            "total_ms": 840.0,
            "ticks_per_sec": 357.0
        })
    }

    #[test]
    fn resolves_nested_and_aliased_fields() {
        let rust = sample_rust();
        let godot = sample_godot();

        assert_eq!(number(&rust, &["memory.entries"]), Some(1040.0));
        assert_eq!(
            number(&godot, &["synthetic.memory", "memory_probes"]),
            Some(1000.0)
        );
        assert_eq!(
            number(&godot, &["memory.entries", "fog_entries"]),
            Some(1040.0)
        );
        assert_eq!(number(&godot, &["missing"]), None);
    }

    #[test]
    fn comparison_contains_deltas_and_ratios() {
        let comparison = compare(&sample_rust(), &sample_godot());
        let metrics = comparison["metrics"].as_array().expect("metrics");

        let p50 = metrics
            .iter()
            .find(|metric| metric["label"] == "tick p50 ms")
            .expect("p50 metric");
        assert_eq!(p50["rust"].as_f64(), Some(0.25));
        assert_eq!(p50["godot"].as_f64(), Some(2.5));
        assert!((p50["delta"].as_f64().unwrap() - 2.25).abs() < 1e-9);
        assert!((p50["ratio"].as_f64().unwrap() - 10.0).abs() < 1e-9);
    }

    #[test]
    fn matching_scenarios_have_no_warnings() {
        let comparison = compare(&sample_rust(), &sample_godot());
        assert!(comparison["warnings"].as_array().unwrap().is_empty());
    }

    #[test]
    fn scenario_mismatch_is_reported() {
        let mut godot = sample_godot();
        godot["memory_probes"] = json!(5000);
        let comparison = compare(&sample_rust(), &godot);
        let warnings = comparison["warnings"].as_array().unwrap();
        assert_eq!(warnings.len(), 1);
        assert!(warnings[0].as_str().unwrap().contains("memory objects"));
    }
}
