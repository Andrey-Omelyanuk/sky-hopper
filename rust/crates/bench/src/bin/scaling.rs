//! Runs the same workload at several synthetic object counts and prints a
//! Markdown table. This is the first scalability report for the Rust version.
//!
//! Usage:
//!   cargo run --release -p sky-bench --bin scaling
//!   cargo run --release -p sky-bench --bin scaling -- \
//!     --counts 1000,5000,10000 --solids 1000 --ticks 600

use std::path::PathBuf;
use std::time::{Duration, Instant};

use serde_json::json;
use sky_sim::level::Level;
use sky_sim::{
    with_synthetic, Replay, ReplayCursor, Sim, SyntheticOptions, DEFAULT_DT, DEFAULT_TICK_RATE,
};

const DEFAULT_LEVEL: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../levels/level1.json");
const DEFAULT_REPLAY: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../../levels/replays/jump_right.json"
);
const WARMUP_TICKS: u64 = 30;

struct Args {
    level: PathBuf,
    replay: PathBuf,
    counts: Vec<usize>,
    solids: usize,
    ticks: u64,
    seed: u64,
    json: bool,
}

impl Default for Args {
    fn default() -> Self {
        Self {
            level: PathBuf::from(DEFAULT_LEVEL),
            replay: PathBuf::from(DEFAULT_REPLAY),
            counts: vec![1_000, 5_000, 10_000],
            solids: 1_000,
            ticks: 600,
            seed: 1,
            json: false,
        }
    }
}

fn parse_args() -> Result<Args, String> {
    let mut args = Args::default();
    let mut it = std::env::args().skip(1);

    while let Some(arg) = it.next() {
        match arg.as_str() {
            "--level" => args.level = PathBuf::from(it.next().ok_or("--level needs a value")?),
            "--replay" => args.replay = PathBuf::from(it.next().ok_or("--replay needs a value")?),
            "--counts" => {
                let value = it.next().ok_or("--counts needs a value")?;
                args.counts = value
                    .split(',')
                    .map(|part| {
                        part.trim()
                            .parse()
                            .map_err(|_| format!("invalid count: {part}"))
                    })
                    .collect::<Result<_, _>>()?;
            }
            "--solids" => {
                args.solids = it
                    .next()
                    .ok_or("--solids needs a value")?
                    .parse()
                    .map_err(|_| "--solids must be an integer")?;
            }
            "--ticks" => {
                args.ticks = it
                    .next()
                    .ok_or("--ticks needs a value")?
                    .parse()
                    .map_err(|_| "--ticks must be an integer")?;
            }
            "--seed" => {
                args.seed = it
                    .next()
                    .ok_or("--seed needs a value")?
                    .parse()
                    .map_err(|_| "--seed must be an integer")?;
            }
            "--json" => args.json = true,
            "-h" | "--help" => {
                print_help();
                std::process::exit(0);
            }
            other => return Err(format!("unknown argument: {other}")),
        }
    }

    Ok(args)
}

fn print_help() {
    println!(
        "sky-bench scaling — run several synthetic object counts\n\
         \n\
         USAGE:\n    scaling [OPTIONS]\n\
         \n\
         OPTIONS:\n\
         \x20   --counts <A,B,C>  Synthetic memory objects (default: 1000,5000,10000)\n\
         \x20   --solids <N>      Synthetic platforms per run (default: 1000)\n\
         \x20   --ticks <N>       Measured ticks per run (default: 600)\n\
         \x20   --seed <N>        Placement seed (default: 1)\n\
         \x20   --level <PATH>    Base level JSON\n\
         \x20   --replay <PATH>   Replay input JSON\n\
         \x20   --json            Print a JSON array instead of a table\n\
         \x20   -h, --help        Show this help\n\
         \n\
         Build in release mode for realistic numbers."
    );
}

fn main() {
    let args = match parse_args() {
        Ok(a) => a,
        Err(e) => {
            eprintln!("error: {e}");
            std::process::exit(2);
        }
    };

    let base = match Level::from_path(&args.level) {
        Ok(level) => level,
        Err(e) => {
            eprintln!("error: failed to load {}: {e}", args.level.display());
            std::process::exit(1);
        }
    };
    if let Err(e) = base.validate() {
        eprintln!("error: invalid level: {e}");
        std::process::exit(1);
    }

    let replay = match Replay::from_path(&args.replay) {
        Ok(replay) => replay,
        Err(e) => {
            eprintln!("error: failed to load {}: {e}", args.replay.display());
            std::process::exit(1);
        }
    };
    if let Err(e) = replay.validate(Some(&base.name)) {
        eprintln!("error: invalid replay: {e}");
        std::process::exit(1);
    }

    let mut rows = Vec::new();

    for &count in &args.counts {
        let level = with_synthetic(
            &base,
            SyntheticOptions {
                memory: count,
                solids: args.solids,
                seed: args.seed,
            },
        );

        let mut sim = Sim::new(&level, DEFAULT_DT);
        let mut cursor = ReplayCursor::new(&replay);
        for _ in 0..WARMUP_TICKS {
            sim.step();
        }

        let loop_len = replay.total_ticks().max(1);
        let mut samples = Vec::with_capacity(args.ticks as usize);
        let wall = Instant::now();

        for tick in 0..args.ticks {
            if tick > 0 && tick % loop_len == 0 {
                cursor = ReplayCursor::new(&replay);
            }
            let input = cursor.advance(tick % loop_len);
            let start = Instant::now();
            sim.step_with_input(input);
            samples.push(start.elapsed());
        }

        let total = wall.elapsed();
        samples.sort_unstable();
        let stats = sim.memory_stats();

        let row = json!({
            "engine": "rust-sim",
            "mode": "scaling",
            "scenario": format!("scaling-{count}-{}", args.solids),
            "level": args.level.display().to_string(),
            "level_name": base.name.clone(),
            "entities": level.entity_count(),
            "coins": level.coin_count(),
            "blocking": level.blocking_count(),
            "synthetic": {
                "memory": count,
                "solids": args.solids,
                "seed": args.seed,
            },
            "memory": {
                "entries": stats.entries,
                "candidates": stats.candidates,
                "visible": stats.visible,
                "remembered": stats.remembered,
                "seen_cells": stats.seen_cells,
                "revealed_last_tick": stats.revealed_last_tick,
            },
            "ticks": args.ticks,
            "warmup": WARMUP_TICKS,
            "tick_rate": DEFAULT_TICK_RATE,
            "tick_ms_p50": percentile_ms(&samples, 0.50),
            "tick_ms_p95": percentile_ms(&samples, 0.95),
            "tick_ms_max": samples.last().map(|d| d.as_secs_f64() * 1000.0).unwrap_or(0.0),
            "tick_ms_mean": mean_ms(&samples),
            "total_ms": total.as_secs_f64() * 1000.0,
            "ticks_per_sec": if total.as_secs_f64() > 0.0 {
                args.ticks as f64 / total.as_secs_f64()
            } else {
                0.0
            },
            "rss_kb": rss_kb(),
        });
        rows.push(row);
    }

    if args.json {
        println!("{}", serde_json::to_string(&rows).expect("rows serialize"));
        return;
    }

    println!(
        "scaling · ticks={} solids={} seed={} replay={}",
        args.ticks,
        args.solids,
        args.seed,
        args.replay.display()
    );
    println!();
    println!(
        "| memory | solids | entities | entries | p50 ms | p95 ms | max ms | ticks/s | seen cells | visible | remembered |"
    );
    println!("| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |");
    for row in &rows {
        println!(
            "| {} | {} | {} | {} | {:.3} | {:.3} | {:.3} | {:.0} | {} | {} | {} |",
            row["synthetic"]["memory"],
            row["synthetic"]["solids"],
            row["entities"],
            row["memory"]["entries"],
            row["tick_ms_p50"].as_f64().unwrap_or(0.0),
            row["tick_ms_p95"].as_f64().unwrap_or(0.0),
            row["tick_ms_max"].as_f64().unwrap_or(0.0),
            row["ticks_per_sec"].as_f64().unwrap_or(0.0),
            row["memory"]["seen_cells"],
            row["memory"]["visible"],
            row["memory"]["remembered"],
        );
    }
}

fn percentile_ms(sorted: &[Duration], p: f64) -> f64 {
    if sorted.is_empty() {
        return 0.0;
    }
    let index = ((sorted.len() - 1) as f64 * p).round() as usize;
    sorted[index].as_secs_f64() * 1000.0
}

fn mean_ms(samples: &[Duration]) -> f64 {
    if samples.is_empty() {
        0.0
    } else {
        samples.iter().map(|d| d.as_secs_f64()).sum::<f64>() * 1000.0 / samples.len() as f64
    }
}

fn rss_kb() -> Option<u64> {
    let statm = std::fs::read_to_string("/proc/self/statm").ok()?;
    let pages: u64 = statm.split_whitespace().nth(1)?.parse().ok()?;
    Some(pages * 4096 / 1024)
}
