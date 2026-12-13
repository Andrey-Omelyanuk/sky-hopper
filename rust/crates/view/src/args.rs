//! Command-line options for `sky-view`.
//!
//! The renderer is meant to be usable both interactively and from scripts:
//! replay mode plus `--screenshot`/`--at-tick` gives a deterministic frame for
//! comparison with the Godot build.

use std::path::PathBuf;

pub const DEFAULT_LEVEL: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../levels/level1.json");
pub const DEFAULT_ZOOM: f32 = 1.1;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum OverlayMode {
    #[default]
    None,
    Menu,
    Win,
    Settings,
}

#[derive(Debug, Clone)]
pub struct Args {
    pub level: PathBuf,
    pub replay: Option<PathBuf>,
    pub screenshot: Option<PathBuf>,
    /// Optional player spawn override for debugging/screenshots.
    pub spawn: Option<(f32, f32)>,
    /// Tick to render when taking a screenshot. Defaults to the replay length,
    /// or zero (just after the spawn settle tick) without a replay.
    pub at_tick: Option<u64>,
    pub zoom: f32,
    pub show_vision: bool,
    pub show_memory: bool,
    pub show_seen_grid: bool,
    /// `None` means: HUD on interactively, off for screenshots.
    pub hud: Option<bool>,
    /// Force a UI overlay into a screenshot (menu/win screen).
    pub overlay: OverlayMode,
    pub audio: bool,
    /// Play every synthesized effect once and exit (`--sfx-test`).
    pub sfx_test: bool,
    /// Measure N rendered frames and exit. Used to profile the view without
    /// a separate benchmark binary.
    pub bench_frames: u32,
}

impl Default for Args {
    fn default() -> Self {
        Self {
            level: PathBuf::from(DEFAULT_LEVEL),
            replay: None,
            screenshot: None,
            spawn: None,
            at_tick: None,
            zoom: DEFAULT_ZOOM,
            show_vision: true,
            show_memory: true,
            show_seen_grid: false,
            hud: None,
            overlay: OverlayMode::None,
            audio: true,
            sfx_test: false,
            bench_frames: 0,
        }
    }
}

pub fn parse_env() -> Result<Option<Args>, String> {
    parse(std::env::args().skip(1))
}

pub fn parse<I>(args: I) -> Result<Option<Args>, String>
where
    I: IntoIterator<Item = String>,
{
    let mut out = Args::default();
    let mut it = args.into_iter();

    while let Some(arg) = it.next() {
        match arg.as_str() {
            "--level" => out.level = PathBuf::from(value(&mut it, "--level")?),
            "--replay" => out.replay = Some(PathBuf::from(value(&mut it, "--replay")?)),
            "--screenshot" => {
                out.screenshot = Some(PathBuf::from(value(&mut it, "--screenshot")?));
            }
            "--spawn" => {
                let value = value(&mut it, "--spawn")?;
                let (x, y) = value
                    .split_once(',')
                    .ok_or_else(|| "--spawn must be formatted as x,y".to_string())?;
                let x: f32 = x
                    .trim()
                    .parse()
                    .map_err(|_| "--spawn x must be a number".to_string())?;
                let y: f32 = y
                    .trim()
                    .parse()
                    .map_err(|_| "--spawn y must be a number".to_string())?;
                if !(x.is_finite() && y.is_finite()) {
                    return Err("--spawn coordinates must be finite".to_string());
                }
                out.spawn = Some((x, y));
            }
            "--at-tick" => {
                out.at_tick = Some(
                    value(&mut it, "--at-tick")?
                        .parse()
                        .map_err(|_| "--at-tick must be a non-negative integer".to_string())?,
                );
            }
            "--zoom" => {
                let zoom: f32 = value(&mut it, "--zoom")?
                    .parse()
                    .map_err(|_| "--zoom must be a number".to_string())?;
                if !(zoom.is_finite() && zoom > 0.0) {
                    return Err("--zoom must be positive".to_string());
                }
                out.zoom = zoom;
            }
            "--no-vision" => out.show_vision = false,
            "--no-memory" => out.show_memory = false,
            "--seen-grid" => out.show_seen_grid = true,
            "--hud" => out.hud = Some(true),
            "--no-hud" => out.hud = Some(false),
            "--overlay" => {
                out.overlay = match value(&mut it, "--overlay")?.as_str() {
                    "none" => OverlayMode::None,
                    "menu" => OverlayMode::Menu,
                    "win" => OverlayMode::Win,
                    "settings" => OverlayMode::Settings,
                    other => {
                        return Err(format!(
                            "--overlay must be none, menu, win or settings (got {other})"
                        ))
                    }
                };
            }
            "--no-audio" => out.audio = false,
            "--sfx-test" => out.sfx_test = true,
            "--bench" => {
                out.bench_frames = value(&mut it, "--bench")?
                    .parse()
                    .map_err(|_| "--bench must be a non-negative integer".to_string())?;
            }
            "-h" | "--help" => return Ok(None),
            other => return Err(format!("unknown argument: {other}")),
        }
    }

    Ok(Some(out))
}

fn value<I>(it: &mut I, flag: &str) -> Result<String, String>
where
    I: Iterator<Item = String>,
{
    it.next().ok_or_else(|| format!("{flag} needs a value"))
}

pub fn help() -> &'static str {
    "sky-view — interactive renderer for the Rust Sky Hopper simulation\n\
     \n\
     USAGE:\n    sky-view [OPTIONS]\n\
     \n\
     OPTIONS:\n\
     \x20   --level <PATH>       Level JSON (default: levels/level1.json)\n\
     \x20   --replay <PATH>      Replay input JSON; disables keyboard control\n\
     \x20   --screenshot <PATH>  Render one frame, save it as PNG, and exit\n\
     \x20   --spawn <X,Y>        Override the player spawn (debug/screenshots)\n\
     \x20   --at-tick <N>        Tick to capture with --screenshot\n\
     \x20   --zoom <F>           Camera scale (default: 1.1, matches Godot)\n\
     \x20   --no-vision          Hide the FOV/torch overlay\n\
     \x20   --no-memory          Hide remembered silhouettes\n\
     \x20   --seen-grid          Show the debug seen-cell grid\n\
     \x20   --hud / --no-hud     Force the HUD on or off\n\
     \x20   --overlay <MODE>     Screenshot overlay: none, menu, win or settings\n\
     \x20   --no-audio           Disable synthesized sound effects\n\
     \x20   --sfx-test           Play every sound once and exit\n\
     \x20   --bench <N>          Measure N frames (sim/draw/present) and exit\n\
     \x20   -h, --help           Show this help\n\
     \n\
     CONTROLS:\n\
     \x20   A/D or arrows  move, Space/W/Up jump, mouse aims the cone\n\
     \x20   E/LMB shoot, 1/2 laser/fireball, F vision, M memory, G grid\n\
     \x20   R restart, Enter/Space start, Esc menu/quit\n\
     \x20   Menu: Up/Down select, Enter play, E edit, S settings\n\
     \x20   Editor: LMB move, RMB/Delete remove, 1-4 palette,\n\
     \x20           S save, Enter play, Esc menu\n\
     \x20   F12 save /tmp/sky-hopper-view.png"
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse_vec(args: &[&str]) -> Result<Option<Args>, String> {
        parse(args.iter().map(|s| s.to_string()))
    }

    #[test]
    fn defaults_point_at_the_shared_level() {
        let args = parse_vec(&[]).unwrap().unwrap();
        assert_eq!(args.level, PathBuf::from(DEFAULT_LEVEL));
        assert!(args.show_vision);
        assert!(args.show_memory);
        assert!(!args.show_seen_grid);
        assert_eq!(args.zoom, DEFAULT_ZOOM);
        assert_eq!(args.overlay, OverlayMode::None);
        assert!(args.audio);
        assert!(!args.sfx_test);
        assert_eq!(args.bench_frames, 0);
    }

    #[test]
    fn parses_screenshot_options() {
        let args = parse_vec(&[
            "--level",
            "x.json",
            "--replay",
            "r.json",
            "--screenshot",
            "out.png",
            "--spawn",
            "2960,600",
            "--at-tick",
            "140",
            "--zoom",
            "2",
            "--no-vision",
            "--no-memory",
            "--seen-grid",
            "--no-hud",
            "--overlay",
            "menu",
            "--no-audio",
            "--sfx-test",
            "--bench",
            "120",
        ])
        .unwrap()
        .unwrap();

        assert_eq!(args.level, PathBuf::from("x.json"));
        assert_eq!(args.replay, Some(PathBuf::from("r.json")));
        assert_eq!(args.screenshot, Some(PathBuf::from("out.png")));
        assert_eq!(args.spawn, Some((2960.0, 600.0)));
        assert_eq!(args.at_tick, Some(140));
        assert_eq!(args.zoom, 2.0);
        assert!(!args.show_vision);
        assert!(!args.show_memory);
        assert!(args.show_seen_grid);
        assert_eq!(args.hud, Some(false));
        assert_eq!(args.overlay, OverlayMode::Menu);
        assert!(!args.audio);
        assert!(args.sfx_test);
        assert_eq!(args.bench_frames, 120);
    }

    #[test]
    fn rejects_bad_values() {
        assert!(parse_vec(&["--zoom", "0"]).is_err());
        assert!(parse_vec(&["--zoom", "-1"]).is_err());
        assert!(parse_vec(&["--at-tick", "x"]).is_err());
        assert!(parse_vec(&["--bench", "x"]).is_err());
        assert!(parse_vec(&["--spawn", "1"]).is_err());
        assert!(parse_vec(&["--spawn", "x,2"]).is_err());
        assert!(parse_vec(&["--level"]).is_err());
        assert!(parse_vec(&["--wat"]).is_err());
        assert!(parse_vec(&["--overlay", "nope"]).is_err());
        assert!(parse_vec(&["--help"]).unwrap().is_none());
    }
}
