//! Headless benchmark / comparison harness for the Rust simulation.
//!
//! Emits a JSON report with a stable shape so the Godot headless runner can
//! produce the same fields and both can be diffed by a script.

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use serde::Serialize;
use serde_json::json;
use sky_sim::level::Level;
use sky_sim::{
    with_synthetic, MovementSummary, PlayerFrame, Replay, ReplayCursor, Sim, SyntheticOptions,
    DEFAULT_DT, DEFAULT_TICK_RATE,
};

const DEFAULT_LEVEL: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../levels/level1.json");

#[derive(Debug)]
struct Args {
    level: PathBuf,
    ticks: Option<u64>,
    warmup: u64,
    scenario: String,
    replay: Option<PathBuf>,
    trace_out: Option<PathBuf>,
    synthetic_memory: usize,
    synthetic_solids: usize,
    seed: u64,
    json: bool,
}

impl Default for Args {
    fn default() -> Self {
        Self {
            level: PathBuf::from(DEFAULT_LEVEL),
            ticks: None,
            warmup: 100,
            scenario: String::from("empty-tick"),
            replay: None,
            trace_out: None,
            synthetic_memory: 0,
            synthetic_solids: 0,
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
            "--level" => {
                args.level = PathBuf::from(it.next().ok_or("--level needs a value")?);
            }
            "--ticks" => {
                args.ticks = Some(
                    it.next()
                        .ok_or("--ticks needs a value")?
                        .parse()
                        .map_err(|_| "--ticks must be a non-negative integer")?,
                );
            }
            "--warmup" => {
                args.warmup = it
                    .next()
                    .ok_or("--warmup needs a value")?
                    .parse()
                    .map_err(|_| "--warmup must be a non-negative integer")?;
            }
            "--scenario" => {
                args.scenario = it.next().ok_or("--scenario needs a value")?;
            }
            "--replay" => {
                args.replay = Some(PathBuf::from(it.next().ok_or("--replay needs a value")?));
            }
            "--trace-out" => {
                args.trace_out = Some(PathBuf::from(it.next().ok_or("--trace-out needs a value")?));
            }
            "--synthetic-memory" => {
                args.synthetic_memory = it
                    .next()
                    .ok_or("--synthetic-memory needs a value")?
                    .parse()
                    .map_err(|_| "--synthetic-memory must be an integer")?;
            }
            "--synthetic-solids" => {
                args.synthetic_solids = it
                    .next()
                    .ok_or("--synthetic-solids needs a value")?
                    .parse()
                    .map_err(|_| "--synthetic-solids must be an integer")?;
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
        "sky-bench — headless benchmark for the Rust simulation\n\
         \n\
         USAGE:\n    sky-bench [OPTIONS]\n\
         \n\
         OPTIONS:\n\
         \x20   --level <PATH>     Level JSON (default: levels/level1.json)\n\
         \x20   --ticks <N>        Timed ticks (default: 5000, or replay length)\n\
         \x20   --warmup <N>       Untimed ticks before measuring (default: 100)\n\
         \x20   --replay <PATH>    Replay input JSON to drive the player\n\
         \x20   --trace-out <PATH> Write the per-tick player trace as JSON\n\
         \x20   --synthetic-memory <N> Extra coins for fog-memory load\n\
         \x20   --synthetic-solids <N> Extra platforms for vision/solid load\n\
         \x20   --seed <N>         Seed for synthetic placement (default: 1)\n\
         \x20   --scenario <NAME>  Label written to the report (default: empty-tick)\n\
         \x20   --json             Print a single JSON line instead of a summary\n\
         \x20   -h, --help         Show this help"
    );
}

#[derive(Serialize)]
struct TraceFile<'a> {
    engine: &'a str,
    level: &'a str,
    replay: String,
    tick_rate: f64,
    frames: &'a [PlayerFrame],
    summary: &'a MovementSummary,
}

fn percentile_ms(sorted: &[Duration], p: f64) -> f64 {
    if sorted.is_empty() {
        return 0.0;
    }
    let idx = ((sorted.len() - 1) as f64 * p).round() as usize;
    sorted[idx].as_secs_f64() * 1000.0
}

/// Approximate resident set size on Linux. Returns `None` on other systems.
fn rss_kb() -> Option<u64> {
    let statm = std::fs::read_to_string("/proc/self/statm").ok()?;
    let pages: u64 = statm.split_whitespace().nth(1)?.parse().ok()?;
    // Page size is 4096 on the x86_64/arm64 targets we care about.
    Some(pages * 4096 / 1024)
}

fn main() {
    let mut args = match parse_args() {
        Ok(a) => a,
        Err(e) => {
            eprintln!("error: {e}");
            eprintln!("try --help");
            std::process::exit(2);
        }
    };

    let level = match Level::from_path(&args.level) {
        Ok(l) => l,
        Err(e) => {
            eprintln!("error: failed to load {}: {e}", args.level.display());
            std::process::exit(1);
        }
    };
    if let Err(e) = level.validate() {
        eprintln!("error: invalid level {}: {e}", args.level.display());
        std::process::exit(1);
    }

    let level_path = std::fs::canonicalize(&args.level).unwrap_or_else(|_| args.level.clone());

    if args.replay.is_some() && args.scenario == "empty-tick" {
        args.scenario = String::from("replay");
    }

    let level = with_synthetic(
        &level,
        SyntheticOptions {
            memory: args.synthetic_memory,
            solids: args.synthetic_solids,
            seed: args.seed,
        },
    );

    if let Some(replay_path) = &args.replay {
        run_replay(&args, &level, &level_path, replay_path);
    } else {
        run_empty(&args, &level, &level_path);
    }
}

fn run_empty(args: &Args, level: &Level, level_path: &Path) {
    let ticks = args.ticks.unwrap_or(5_000);
    let mut sim = Sim::new(level, DEFAULT_DT);
    for _ in 0..args.warmup {
        sim.step();
    }

    let mut samples = Vec::with_capacity(ticks as usize);
    let wall = Instant::now();
    for _ in 0..ticks {
        let start = Instant::now();
        sim.step();
        samples.push(start.elapsed());
    }
    let total = wall.elapsed();
    let memory = sim.memory_stats();

    let report = json!({
        "engine": "rust-sim",
        "mode": "empty",
        "scenario": args.scenario,
        "level": level_path.display().to_string(),
        "level_name": level.name,
        "entities": level.entity_count(),
        "coins": level.coin_count(),
        "blocking": level.blocking_count(),
        "synthetic": {
            "memory": args.synthetic_memory,
            "solids": args.synthetic_solids,
            "seed": args.seed,
        },
        "memory": memory,
        "gameplay": {
            "coins_taken": sim.gameplay().coins_taken,
            "coins_total": sim.gameplay().coins_total,
            "deaths": sim.gameplay().deaths,
            "goal_reached": sim.gameplay().goal_reached,
            "spiders_alive": sim.gameplay().spiders_alive(),
        },
        "ticks": ticks,
        "warmup": args.warmup,
        "tick_rate": DEFAULT_TICK_RATE,
        "tick_ms_p50": percentile_ms_sorted(&samples, 0.50),
        "tick_ms_p95": percentile_ms_sorted(&samples, 0.95),
        "tick_ms_max": max_ms(&samples),
        "tick_ms_mean": mean_ms(&samples),
        "total_ms": total.as_secs_f64() * 1000.0,
        "ticks_per_sec": ticks_per_sec(ticks, total),
        "rss_kb": rss_kb(),
    });

    print_report(args, &report);
}

fn run_replay(args: &Args, level: &Level, level_path: &Path, replay_path: &Path) {
    let replay = match Replay::from_path(replay_path) {
        Ok(r) => r,
        Err(e) => {
            eprintln!("error: failed to load {}: {e}", replay_path.display());
            std::process::exit(1);
        }
    };
    if let Err(e) = replay.validate(Some(&level.name)) {
        eprintln!("error: invalid replay {}: {e}", replay_path.display());
        std::process::exit(1);
    }

    let total_ticks = args.ticks.unwrap_or_else(|| replay.total_ticks());
    let mut sim = Sim::new(level, DEFAULT_DT);
    let mut cursor = ReplayCursor::new(&replay);

    // One untimed settle tick after spawn, matching the Godot harness.
    sim.step();

    let mut frames = Vec::with_capacity(total_ticks as usize);
    let mut samples = Vec::with_capacity(total_ticks as usize);
    let wall = Instant::now();
    for tick in 0..total_ticks {
        let input = cursor.advance(tick);
        let start = Instant::now();
        sim.step_with_input(input);
        samples.push(start.elapsed());

        let player = sim.player();
        frames.push(PlayerFrame {
            tick,
            x: player.pos.x,
            y: player.pos.y,
            vx: player.velocity.x,
            vy: player.velocity.y,
            grounded: player.grounded,
            alive: player.alive,
        });
    }
    let total = wall.elapsed();
    let summary = MovementSummary::from_frames(&frames);

    if let Some(trace_path) = &args.trace_out {
        let Some(summary) = &summary else {
            eprintln!("error: cannot write a trace without frames");
            std::process::exit(1);
        };
        let trace = TraceFile {
            engine: "rust-sim",
            level: &level.name,
            replay: replay_path.display().to_string(),
            tick_rate: DEFAULT_TICK_RATE,
            frames: &frames,
            summary,
        };
        let text = serde_json::to_string_pretty(&trace).expect("trace is serializable");
        if let Err(e) = std::fs::write(trace_path, text) {
            eprintln!("error: failed to write {}: {e}", trace_path.display());
            std::process::exit(1);
        }
    }

    let report = json!({
        "engine": "rust-sim",
        "mode": "replay",
        "scenario": args.scenario,
        "level": level_path.display().to_string(),
        "level_name": level.name,
        "replay": replay_path.display().to_string(),
        "entities": level.entity_count(),
        "coins": level.coin_count(),
        "blocking": level.blocking_count(),
        "synthetic": {
            "memory": args.synthetic_memory,
            "solids": args.synthetic_solids,
            "seed": args.seed,
        },
        "memory": sim.memory_stats(),
        "gameplay": {
            "coins_taken": sim.gameplay().coins_taken,
            "coins_total": sim.gameplay().coins_total,
            "deaths": sim.gameplay().deaths,
            "goal_reached": sim.gameplay().goal_reached,
            "spiders_alive": sim.gameplay().spiders_alive(),
        },
        "ticks": total_ticks,
        "warmup": 0,
        "tick_rate": DEFAULT_TICK_RATE,
        "tick_ms_p50": percentile_ms_sorted(&samples, 0.50),
        "tick_ms_p95": percentile_ms_sorted(&samples, 0.95),
        "tick_ms_max": max_ms(&samples),
        "tick_ms_mean": mean_ms(&samples),
        "total_ms": total.as_secs_f64() * 1000.0,
        "ticks_per_sec": ticks_per_sec(total_ticks, total),
        "rss_kb": rss_kb(),
        "summary": &summary,
    });

    print_report(args, &report);
}

fn print_report(args: &Args, report: &serde_json::Value) {
    if args.json {
        println!(
            "{}",
            serde_json::to_string(report).expect("report is serializable")
        );
        return;
    }

    let level_name = report["level_name"].as_str().unwrap_or("(unnamed)");
    println!(
        "sky-sim · scenario={} · level={}",
        args.scenario, level_name
    );
    println!(
        "mode={} entities={} coins={} blocking={}",
        report["mode"], report["entities"], report["coins"], report["blocking"]
    );
    println!(
        "ticks={} warmup={} ({:.0} Hz)",
        report["ticks"], report["warmup"], DEFAULT_TICK_RATE
    );
    println!(
        "tick ms: p50={:.4} p95={:.4} max={:.4} mean={:.4}",
        report["tick_ms_p50"], report["tick_ms_p95"], report["tick_ms_max"], report["tick_ms_mean"]
    );
    println!(
        "throughput: {:.0} ticks/s · rss: {}",
        report["ticks_per_sec"], report["rss_kb"]
    );
    if let Some(memory) = report.get("memory").filter(|m| !m.is_null()) {
        println!(
            "memory: entries={} candidates={} visible={} remembered={} seen_cells={}",
            memory["entries"],
            memory["candidates"],
            memory["visible"],
            memory["remembered"],
            memory["seen_cells"]
        );
    }
    if let Some(gameplay) = report.get("gameplay").filter(|g| !g.is_null()) {
        println!(
            "gameplay: coins={}/{} deaths={} goal={} spiders_alive={}",
            gameplay["coins_taken"],
            gameplay["coins_total"],
            gameplay["deaths"],
            gameplay["goal_reached"],
            gameplay["spiders_alive"]
        );
    }
    if let Some(summary) = report.get("summary").filter(|s| !s.is_null()) {
        println!(
            "jump: tick={} apex_height={} landed={} air_ticks={} distance={}",
            summary["jump_tick"],
            summary["apex_height"],
            summary["landed_tick"],
            summary["air_time_ticks"],
            summary["horizontal_distance"]
        );
        println!(
            "final: x={:.3} y={:.3} max_speed={:.3} died={}",
            summary["final_x"].as_f64().unwrap_or(0.0),
            summary["final_y"].as_f64().unwrap_or(0.0),
            summary["max_speed"].as_f64().unwrap_or(0.0),
            summary["died_tick"]
        );
    }
}

fn mean_ms(samples: &[Duration]) -> f64 {
    if samples.is_empty() {
        0.0
    } else {
        samples.iter().map(|d| d.as_secs_f64()).sum::<f64>() * 1000.0 / samples.len() as f64
    }
}

fn max_ms(samples: &[Duration]) -> f64 {
    samples
        .iter()
        .map(|d| d.as_secs_f64() * 1000.0)
        .fold(0.0, f64::max)
}

fn ticks_per_sec(ticks: u64, total: Duration) -> f64 {
    if total.as_secs_f64() > 0.0 {
        ticks as f64 / total.as_secs_f64()
    } else {
        0.0
    }
}

fn percentile_ms_sorted(samples: &[Duration], p: f64) -> f64 {
    let mut sorted = samples.to_vec();
    sorted.sort_unstable();
    percentile_ms(&sorted, p)
}
