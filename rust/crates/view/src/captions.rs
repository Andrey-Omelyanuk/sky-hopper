//! HUD captions at the bottom of the screen.
//!
//! The queue is presentation-only and deliberately independent from the
//! simulation: the level intro and future scripted dialogues both enqueue
//! lines here, and the HUD plays them one after another.

use std::collections::VecDeque;

use macroquad::prelude::*;

use crate::camera::Camera;

pub const LEVEL_HINT_SECONDS: f32 = 8.0;
const FADE_SECONDS: f32 = 0.25;
const PANEL_WIDTH: f32 = 960.0;
const PANEL_BOTTOM_MARGIN: f32 = 24.0;
const PADDING: f32 = 14.0;
const SPEAKER_FONT_SIZE: f32 = 15.0;
const TEXT_FONT_SIZE: f32 = 19.0;

#[derive(Debug, Clone, PartialEq)]
pub struct CaptionLine {
    pub speaker: Option<String>,
    pub text: String,
    pub duration: f32,
}

#[derive(Debug, Default)]
pub struct Captions {
    queue: VecDeque<CaptionLine>,
    active: Option<CaptionLine>,
    remaining: f32,
}

impl Captions {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn clear(&mut self) {
        self.queue.clear();
        self.active = None;
        self.remaining = 0.0;
    }

    /// Queue a line. `speaker = None` is narrator/objective text.
    pub fn enqueue(&mut self, speaker: Option<String>, text: impl Into<String>, duration: f32) {
        let line = CaptionLine {
            speaker,
            text: text.into(),
            duration: duration.max(0.1),
        };
        if self.active.is_none() {
            self.remaining = line.duration;
            self.active = Some(line);
        } else {
            self.queue.push_back(line);
        }
    }

    /// Show the purpose of the current level at the bottom of the HUD.
    pub fn level_hint(&mut self, text: impl Into<String>) {
        self.dialogue("LEVEL", text, LEVEL_HINT_SECONDS);
    }

    /// Queue a spoken dialogue line.
    pub fn dialogue(&mut self, speaker: impl Into<String>, text: impl Into<String>, duration: f32) {
        self.enqueue(Some(speaker.into()), text, duration);
    }

    pub fn update(&mut self, dt: f32) {
        let mut remaining_dt = dt.max(0.0);
        while self.active.is_some() {
            if remaining_dt < self.remaining {
                self.remaining -= remaining_dt;
                break;
            }
            remaining_dt -= self.remaining;
            if let Some(next) = self.queue.pop_front() {
                self.remaining = next.duration;
                self.active = Some(next);
            } else {
                self.active = None;
                self.remaining = 0.0;
                break;
            }
        }
    }

    pub fn active(&self) -> Option<&CaptionLine> {
        self.active.as_ref()
    }

    pub fn remaining(&self) -> f32 {
        self.remaining
    }

    #[cfg(test)]
    pub fn queued(&self) -> usize {
        self.queue.len()
    }
}

/// Draw the active caption as a bottom HUD panel.
pub fn draw(captions: &Captions, camera: &Camera) {
    let Some(line) = captions.active() else {
        return;
    };

    let ui = camera.ui_scale();
    let text_size = (TEXT_FONT_SIZE * ui).max(10.0).round() as u16;
    let speaker_size = (SPEAKER_FONT_SIZE * ui).max(9.0).round() as u16;
    let panel_width = PANEL_WIDTH * ui;
    let max_text_width = panel_width - PADDING * 2.0 * ui;
    let wrapped = wrap_text(&line.text, text_size, max_text_width);
    let line_height = text_size as f32 * 1.35;
    let speaker_height = if line.speaker.is_some() {
        speaker_size as f32 * 1.55
    } else {
        0.0
    };
    let panel_height = PADDING * 2.0 * ui + speaker_height + wrapped.len() as f32 * line_height;
    let x = (screen_width() - panel_width) * 0.5;
    let y = (screen_height() - panel_height - PANEL_BOTTOM_MARGIN * ui).max(0.0);
    let alpha = (captions.remaining() / FADE_SECONDS).clamp(0.0, 1.0);

    draw_rectangle(
        x,
        y,
        panel_width,
        panel_height,
        Color::new(0.02, 0.031, 0.059, 0.86 * alpha),
    );
    draw_rectangle_lines(
        x,
        y,
        panel_width,
        panel_height,
        1.0 * ui,
        Color::new(0.741, 0.851, 0.949, 0.24 * alpha),
    );

    let mut text_y = y + PADDING * ui;
    if let Some(speaker) = &line.speaker {
        draw_centered(
            &format!("{}:", speaker.to_uppercase()),
            text_y,
            speaker_size as f32,
            Color::new(1.0, 0.459, 0.4, alpha),
        );
        text_y += speaker_height;
    }
    for row in &wrapped {
        draw_centered(
            row,
            text_y,
            text_size as f32,
            Color::new(0.85, 0.92, 1.0, 0.96 * alpha),
        );
        text_y += line_height;
    }
}

fn wrap_text(text: &str, font_size: u16, max_width: f32) -> Vec<String> {
    let mut lines = Vec::new();
    for paragraph in text.lines() {
        let mut current = String::new();
        for word in paragraph.split_whitespace() {
            let candidate = if current.is_empty() {
                word.to_string()
            } else {
                format!("{current} {word}")
            };
            let width = measure_text(&candidate, None, font_size, 1.0).width;
            if current.is_empty() || width <= max_width {
                current = candidate;
            } else {
                lines.push(current);
                current = word.to_string();
            }
        }
        if !current.is_empty() {
            lines.push(current);
        }
    }
    if lines.is_empty() {
        lines.push(String::new());
    }
    lines
}

fn draw_centered(text: &str, y: f32, font_size: f32, color: Color) {
    let dimensions = measure_text(text, None, font_size.round() as u16, 1.0);
    draw_text(
        text,
        (screen_width() - dimensions.width) * 0.5,
        y + font_size,
        font_size,
        color,
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn captions_play_queued_lines_one_after_another() {
        let mut captions = Captions::new();
        assert!(captions.active().is_none());

        captions.level_hint("Short and long jumps");
        captions.dialogue("Scout", "Watch the ledge.", 1.5);
        assert_eq!(captions.queued(), 1);
        assert_eq!(captions.active().unwrap().speaker.as_deref(), Some("LEVEL"));

        captions.update(LEVEL_HINT_SECONDS - 1.0);
        assert!((captions.remaining() - 1.0).abs() < 0.001);
        assert_eq!(captions.active().unwrap().text, "Short and long jumps");

        captions.update(1.2);
        let dialogue = captions.active().expect("dialogue starts next");
        assert_eq!(dialogue.speaker.as_deref(), Some("Scout"));
        assert_eq!(dialogue.text, "Watch the ledge.");
        assert!((captions.remaining() - 1.3).abs() < 0.001);
        assert_eq!(captions.queued(), 0);

        captions.update(2.0);
        assert!(captions.active().is_none());
    }

    #[test]
    fn clearing_captions_drops_the_queue() {
        let mut captions = Captions::new();
        captions.dialogue("Guide", "First", 2.0);
        captions.dialogue("Guide", "Second", 2.0);
        captions.clear();

        assert!(captions.active().is_none());
        assert_eq!(captions.queued(), 0);
        assert_eq!(captions.remaining(), 0.0);
    }
}
