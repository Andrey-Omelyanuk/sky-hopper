//! Geometry for the fog-of-war overlay.
//!
//! The simulation already casts 128 vision rays. The overlay turns those
//! distances into angular wedges: inside the cone the world is visible up to
//! the wall, outside it is dark. Angular softness mirrors
//! `resources/vision_mask.gdshader` (`edge_softness = 0.45`).

use macroquad::prelude::{vec2, Vec2};

#[derive(Debug, Clone, Copy)]
pub struct Wedge {
    pub a0: f32,
    pub a1: f32,
    /// Distance to the wall at each edge of the wedge, zero outside the cone.
    pub wall0: f32,
    pub wall1: f32,
    /// Darkness from the origin up to the wall. One outside the cone, zero in
    /// the centre of the cone.
    pub inner_alpha: f32,
}

pub fn build_wedges(
    distances: &[f32],
    facing: f32,
    half_angle: f32,
    edge_softness: f32,
    steps: usize,
) -> Vec<Wedge> {
    let steps = steps.max(8);
    let step = std::f32::consts::TAU / steps as f32;
    let start = -std::f32::consts::PI;
    let mut wedges = Vec::with_capacity(steps);

    for index in 0..steps {
        let a0 = start + step * index as f32;
        let a1 = a0 + step;
        let mid = a0 + step * 0.5;
        let rel = wrap_angle(mid - facing);
        let edge = edge_visibility(rel, half_angle, edge_softness);

        wedges.push(Wedge {
            a0,
            a1,
            wall0: wall_at_angle(distances, facing, half_angle, a0),
            wall1: wall_at_angle(distances, facing, half_angle, a1),
            inner_alpha: 1.0 - edge,
        });
    }

    wedges
}

/// Linear interpolation between stored rays, the same sampling the mask shader
/// uses for `rel_angle` in `[-half_angle, half_angle]`.
pub fn distance_at(distances: &[f32], half_angle: f32, rel_angle: f32) -> f32 {
    if distances.is_empty() {
        return 0.0;
    }
    if distances.len() == 1 {
        return distances[0];
    }

    let last = (distances.len() - 1) as f32;
    let t = ((rel_angle + half_angle) / (2.0 * half_angle) * last).clamp(0.0, last);
    let i0 = t.floor() as usize;
    let i1 = (i0 + 1).min(distances.len() - 1);
    let frac = t - i0 as f32;
    distances[i0] * (1.0 - frac) + distances[i1] * frac
}

pub fn wall_at_angle(distances: &[f32], facing: f32, half_angle: f32, angle: f32) -> f32 {
    let rel = wrap_angle(angle - facing);
    if rel.abs() > half_angle {
        0.0
    } else {
        distance_at(distances, half_angle, rel)
    }
}

pub fn edge_visibility(rel_angle: f32, half_angle: f32, edge_softness: f32) -> f32 {
    let abs = rel_angle.abs();
    if abs >= half_angle {
        return 0.0;
    }
    let softness = edge_softness.clamp(0.05, 0.95);
    let soft_start = half_angle * (1.0 - softness);
    1.0 - smoothstep(soft_start, half_angle, abs)
}

pub fn direction(angle: f32) -> Vec2 {
    vec2(angle.cos(), angle.sin())
}

pub fn wrap_angle(mut angle: f32) -> f32 {
    while angle > std::f32::consts::PI {
        angle -= std::f32::consts::TAU;
    }
    while angle < -std::f32::consts::PI {
        angle += std::f32::consts::TAU;
    }
    angle
}

fn smoothstep(edge0: f32, edge1: f32, x: f32) -> f32 {
    if edge0 >= edge1 {
        return if x < edge0 { 0.0 } else { 1.0 };
    }
    let t = ((x - edge0) / (edge1 - edge0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

#[cfg(test)]
mod tests {
    use super::*;

    const HALF: f32 = 0.628_318_5;

    #[test]
    fn interpolates_between_rays() {
        assert!((distance_at(&[100.0, 200.0], HALF, 0.0) - 150.0).abs() < 0.001);
        assert!((distance_at(&[100.0, 200.0], HALF, -HALF) - 100.0).abs() < 0.001);
        assert!((distance_at(&[100.0, 200.0], HALF, HALF) - 200.0).abs() < 0.001);
        assert_eq!(distance_at(&[], HALF, 0.0), 0.0);
        assert_eq!(distance_at(&[42.0], HALF, 0.0), 42.0);
    }

    #[test]
    fn center_of_cone_is_lit_and_back_is_dark() {
        let distances = vec![100.0; 128];
        let wedges = build_wedges(&distances, 0.0, HALF, 0.45, 256);

        let front = wedges
            .iter()
            .find(|w| {
                let mid = wrap_angle((w.a0 + w.a1) * 0.5);
                mid.abs() < 0.02
            })
            .expect("front wedge");
        assert!((front.wall0 - 100.0).abs() < 0.001);
        assert!(front.inner_alpha < 0.01);

        let back = wedges
            .iter()
            .find(|w| {
                let mid = wrap_angle((w.a0 + w.a1) * 0.5);
                (mid.abs() - std::f32::consts::PI).abs() < 0.02
            })
            .expect("back wedge");
        assert_eq!(back.wall0, 0.0);
        assert_eq!(back.wall1, 0.0);
        assert!(back.inner_alpha > 0.99);
    }

    #[test]
    fn moonlight_does_not_reveal_anything_outside_the_vision_cone() {
        let wedges = build_wedges(&[100.0; 128], 0.0, HALF, 0.45, 256);
        let back = wedges
            .iter()
            .find(|w| {
                let mid = wrap_angle((w.a0 + w.a1) * 0.5);
                (mid.abs() - std::f32::consts::PI).abs() < 0.02
            })
            .expect("back wedge");
        assert!(back.inner_alpha > 0.99);
    }

    #[test]
    fn cone_edges_fade_to_dark() {
        assert!(edge_visibility(0.0, HALF, 0.45) > 0.99);
        assert!(edge_visibility(HALF, HALF, 0.45) < 0.01);
        let near_edge = edge_visibility(HALF * 0.98, HALF, 0.45);
        assert!(near_edge < 0.2, "near edge visibility {near_edge}");
    }

    #[test]
    fn wedges_cover_full_circle() {
        let wedges = build_wedges(&[10.0; 4], 1.0, HALF, 0.45, 64);
        assert_eq!(wedges.len(), 64);
        assert!((wedges[0].a0 + std::f32::consts::PI).abs() < 0.001);
        assert!(
            (wedges[63].a1 - std::f32::consts::PI).abs() < 0.001,
            "end={}",
            wedges[63].a1
        );
    }
}
