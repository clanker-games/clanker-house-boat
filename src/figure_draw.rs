//! How a person looks, aboard or ashore: a small figure seen from above and a
//! little to the south, with a head of hair, a face, a shirt and legs. The
//! point it is drawn at is the middle of its chest; the head keeps to the four
//! rows over it, so hats and loads sit on it at the same places for everyone.

use engine::prelude::*;

use crate::boat_draw::{HAIR, SHIRT, SKIN};
use crate::colors::*;

/// The trousers people wear.
const LEGS: [Color; 4] = [STONE1, WOOD1, WATER1, MARSH1];

/// A color a step darker, for the side of a thing turned from the light.
fn shade(c: Color) -> Color {
    let k = |v: u8, by: u32| (u32::from(v) * by / 100) as u8;
    Color::rgb(k(c.r, 74), k(c.g, 70), k(c.b, 80))
}

/// How a figure holds itself.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pose {
    /// Which foot is forward in a walk: 0 standing, 1 or 2 stepping.
    pub step: u32,
    /// Whether each arm hangs at its side; one that does something else is
    /// left for the caller to draw.
    pub left: bool,
    pub right: bool,
    /// Whether the eyes show: not under a hat's brim, nor asleep.
    pub awake: bool,
}

impl Pose {
    pub const STAND: Pose = Pose {
        step: 0,
        left: true,
        right: true,
        awake: true,
    };
}

/// The shadow at a figure's feet.
pub fn shadow(d: &mut DrawList, p: Vec2, tag: &'static str, id: u32) {
    d.rect(Rect::new(p.x - 3.0, p.y + 5.0, 9.0, 2.0), INK)
        .blend(Blend::Darker)
        .tag(tag, id);
    d.rect(Rect::new(p.x - 1.0, p.y + 7.0, 6.0, 1.0), INK)
        .blend(Blend::Darker)
        .tag(tag, id);
}

/// A person at `p`, their looks from `look`.
pub fn figure(d: &mut DrawList, p: Vec2, look: u32, pose: Pose, tag: &'static str, id: u32) {
    let skin = SKIN[(look % 4) as usize];
    let hair = HAIR[((look / 4) % 5) as usize];
    let shirt = SHIRT[((look / 20) % 6) as usize];
    let legs = LEGS[((look / 7) % 4) as usize];
    let mut put = |x: f32, y: f32, w: f32, h: f32, c: Color| {
        d.rect(Rect::new(p.x + x, p.y + y, w, h), c).tag(tag, id);
    };
    // Legs and boots, one lifted in a step.
    let (a, b) = match pose.step {
        1 => (1.0, 0.0),
        2 => (0.0, 1.0),
        _ => (0.0, 0.0),
    };
    put(-2.0, 4.0, 2.0, 2.0 - a, legs);
    put(1.0, 4.0, 2.0, 2.0 - b, legs);
    put(-2.0, 6.0 - a, 2.0, 1.0, INK);
    put(1.0, 6.0 - b, 2.0, 1.0, INK);
    // Arms at the sides, swinging with the step.
    if pose.left {
        put(-4.0, 1.0, 1.0, 2.0, shirt);
        put(-4.0, 3.0 - b, 1.0, 1.0, skin);
    }
    if pose.right {
        put(4.0, 1.0, 1.0, 2.0, shade(shirt));
        put(4.0, 3.0 - a, 1.0, 1.0, skin);
    }
    // The shirt, darker down its right side and at the hem.
    put(-3.0, 1.0, 7.0, 3.0, shirt);
    put(3.0, 1.0, 1.0, 3.0, shade(shirt));
    put(-3.0, 4.0, 7.0, 1.0, shade(shirt));
    match (look / 11) % 4 {
        // Braces, an apron, a stripe, or a plain shirt.
        0 => {
            put(-2.0, 1.0, 1.0, 3.0, legs);
            put(2.0, 1.0, 1.0, 3.0, legs);
        }
        1 => {
            put(-1.0, 2.0, 3.0, 3.0, CLOTH2);
            put(-1.0, 4.0, 3.0, 1.0, CLOTH1);
        }
        2 => put(-3.0, 2.0, 7.0, 1.0, WHITE),
        _ => {}
    }
    // The head: a face under its hair.
    put(-2.0, -3.0, 5.0, 5.0, skin);
    put(2.0, -1.0, 1.0, 3.0, shade(skin));
    if pose.awake {
        put(-1.0, -1.0, 1.0, 1.0, INK);
        put(1.0, -1.0, 1.0, 1.0, INK);
    }
    put(-2.0, -4.0, 5.0, 1.0, hair);
    match (look / 3) % 4 {
        // Short, long to the shoulders, a bun, or a fringe over a beard.
        0 => {
            put(-3.0, -3.0, 7.0, 1.0, hair);
            put(-3.0, -2.0, 1.0, 1.0, hair);
            put(3.0, -2.0, 1.0, 1.0, hair);
        }
        1 => {
            put(-3.0, -3.0, 7.0, 1.0, hair);
            put(-3.0, -2.0, 1.0, 4.0, hair);
            put(3.0, -2.0, 1.0, 4.0, shade(hair));
        }
        2 => {
            put(-3.0, -3.0, 7.0, 1.0, hair);
            put(-3.0, -2.0, 1.0, 2.0, hair);
            put(3.0, -2.0, 1.0, 2.0, hair);
            put(-1.0, -6.0, 3.0, 2.0, hair);
        }
        _ => {
            put(-3.0, -3.0, 7.0, 1.0, hair);
            put(-2.0, 0.0, 5.0, 2.0, hair);
            put(0.0, 0.0, 1.0, 1.0, shade(skin));
        }
    }
    // Light on the crown.
    let [r, g, bl] = [hair.r, hair.g, hair.b].map(|v| v.saturating_add(34));
    put(-1.0, -4.0, 2.0, 1.0, Color::rgb(r, g, bl));
}
