use glam::Vec2;
use serde::{Deserialize, Serialize};

/// The court and AI share the same field boundaries and acceleration model.
#[derive(Default, Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Venue {
    #[default]
    Ahten,
    Breakwater,
    Summit,
    Afterdark,
}
impl Venue {
    pub const ALL: [Self; 4] = [Self::Ahten, Self::Breakwater, Self::Summit, Self::Afterdark];

    pub fn for_round(seed: u64, week: u32, playoff: Option<u32>) -> Self {
        if let Some(i) = playoff {
            return Self::ALL[(i + 1).min(3) as usize];
        }
        let i = (week.saturating_sub(1) % 4) as usize;
        if i == 0 {
            return Self::Ahten;
        }
        let offset = (seed % 3) as usize + usize::from(week > 4);
        Self::ALL[1 + (i - 1 + offset) % 3]
    }
    pub fn name(self) -> &'static str {
        match self {
            Self::Ahten => "AHTEN",
            Self::Breakwater => "BREAKWATER",
            Self::Summit => "SUMMIT",
            Self::Afterdark => "AFTERDARK",
        }
    }
    pub fn rule(self) -> &'static str {
        match self {
            Self::Ahten => "Standard court",
            Self::Breakwater => "Tidal pools bend the Core toward their centers.",
            Self::Summit => "Ice lanes preserve Core speed along both wings.",
            Self::Afterdark => "Center strip accelerates the Core in either direction.",
        }
    }

    pub fn in_zone(self, p: Vec2) -> bool {
        match self {
            Self::Ahten => false,
            Self::Breakwater => (p.abs() - Vec2::new(310., 0.)).length_squared() < 155. * 155.,
            Self::Summit => p.y.abs() >= 240. && p.x.abs() <= 510.,
            Self::Afterdark => p.x.abs() <= 100. && p.y.abs() <= 390.,
        }
    }
    pub fn apply(self, p: Vec2, v: &mut Vec2, dt: f32, drag: f32, max: f32) {
        let speed = v.length();
        let mut friction = drag;
        if speed > 5. && self.in_zone(p) {
            match self {
                Self::Breakwater => {
                    let center = Vec2::new(310. * p.x.signum(), 0.);
                    let toward = center - p;
                    let side = v.perp() / speed;
                    let turn = toward.dot(side) * 3.2 * dt;
                    *v = (*v + side * turn).normalize_or_zero() * speed;
                }
                Self::Summit => friction = 0.,
                Self::Afterdark => {
                    if speed < max {
                        *v *= ((speed + 560. * dt).min(max)) / speed;
                    }
                    friction = 0.;
                }
                Self::Ahten => {}
            }
        }
        if speed > 380. && friction > 0. {
            *v *= (-friction * dt).exp();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn tours_cover_all_courts_and_fields_are_symmetric() {
        for seed in 0..6 {
            for venue in Venue::ALL {
                assert_eq!(
                    (1..=8)
                        .filter(|w| Venue::for_round(seed, *w, None) == venue)
                        .count(),
                    2
                );
                let pt = match venue {
                    Venue::Breakwater => Vec2::new(300., 60.),
                    Venue::Summit => Vec2::new(260., 300.),
                    _ => Vec2::ZERO,
                };
                let mut v = Vec2::new(500., 0.);
                let mut mirrored = -v;
                venue.apply(pt, &mut v, 0.1, 0.42, 900.);
                venue.apply(-pt, &mut mirrored, 0.1, 0.42, 900.);
                assert!((v + mirrored).length() < 0.01);
                match venue {
                    Venue::Ahten => assert!(v.x < 500.),
                    Venue::Breakwater => assert!(v.y < 0.),
                    Venue::Summit => assert_eq!(v.x, 500.),
                    Venue::Afterdark => assert!(v.x > 500.),
                }
            }
        }
    }
}
