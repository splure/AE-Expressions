//! Entrance motion from Splure OS Apex.

fn clamp01(v: f32) -> f32 {
    v.clamp(0.0, 1.0)
}

fn ease(v: f32) -> f32 {
    1.0 - (1.0 - clamp01(v)).powi(3)
}

/// CSS `cubic-bezier(x1, y1, x2, y2)`, evaluated at progress `x`.
fn bezier(x1: f32, y1: f32, x2: f32, y2: f32, x: f32) -> f32 {
    let x = clamp01(x);
    if x <= 0.0 || x >= 1.0 {
        return x;
    }
    let f = |a: f32, b: f32, t: f32| {
        let u = 1.0 - t;
        3.0 * u * u * t * a + 3.0 * u * t * t * b + t * t * t
    };
    let (mut lo, mut hi) = (0.0f32, 1.0f32);
    for _ in 0..24 {
        let mid = (lo + hi) * 0.5;
        if f(x1, x2, mid) < x {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    f(y1, y2, (lo + hi) * 0.5)
}

/// How far something still has to rise, and how visible it is.
#[derive(Clone, Copy)]
pub struct Rise {
    pub dy: f32,
    pub alpha: f32,
}

impl Rise {
    pub fn then(self, other: Self) -> Self {
        Self {
            dy: self.dy + other.dy,
            alpha: self.alpha * other.alpha,
        }
    }
}

/// Fades in while rising 18px over a second.
pub fn fade_up(t: f32, delay: f32) -> Rise {
    let k = bezier(0.16, 1.0, 0.3, 1.0, t - delay);
    Rise {
        dy: 18.0 * (1.0 - k),
        alpha: k,
    }
}

/// Visible fraction of a heading that opens left to right over two seconds.
pub fn wipe(t: f32) -> f32 {
    -0.02 + 1.04 * bezier(0.33, 1.0, 0.68, 1.0, t / 2.0)
}

/// Cards rise in as they scroll up from the bottom of the view. `top` is the
/// card's distance from the top of the view, `remaining` the scroll left.
pub fn scroll_in(top: f32, view: f32, remaining: f32) -> Rise {
    let bonus = (view * 0.28 + 40.0 - remaining).max(0.0);
    let k = ease((view * 0.97 + bonus - top) / (view * 0.28));
    Rise {
        dy: (1.0 - k) * 40.0,
        alpha: k,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn everything_settles() {
        assert_eq!(fade_up(100.0, 0.5).alpha, 1.0);
        assert_eq!(fade_up(100.0, 0.5).dy, 0.0);
        assert!(wipe(100.0) >= 1.0);
        // The top of the page, and the very end of it, are always fully shown.
        assert_eq!(scroll_in(0.0, 600.0, 900.0).alpha, 1.0);
        assert_eq!(scroll_in(580.0, 600.0, 0.0).alpha, 1.0);
    }
}
