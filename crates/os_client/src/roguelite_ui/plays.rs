//! Card faces and HUD thumbnails sample different areas of the same original.
use std::collections::HashMap;

use bevy::prelude::*;

use os_core::CardId;

use super::art::ArtCtx;
use super::title_and_draft::{area, art_at, NAVY};
use crate::pixel_art::{illustrations, PixelArtAssets};

// Original file name followed by left, top, right and bottom in native pixels.
type Frames = HashMap<CardId, (String, u32, u32, u32, u32)>;

fn source_path(name: &str) -> Option<String> {
    if !name
        .bytes()
        .all(|c| c.is_ascii_alphanumeric() || b"_-. ".contains(&c))
    {
        return None;
    }
    // Only purpose-drawn play illustrations live here. Never fall back to a
    // portrait, turnaround or splash image as a move illustration.
    name.ends_with("_actions.png")
        .then(|| format!("ui/plays/{name}"))
}

#[derive(Clone)]
pub(crate) struct PlayArt {
    pub(super) image: Handle<Image>,
    size: Vec2,
    bounds: Rect,
}

impl PlayArt {
    // The three paper originals were landscape studies. Their portrait
    // replacements have painted backgrounds, including deliberate whites.
    pub(super) fn is_paper_study(&self, id: CardId) -> bool {
        self.bounds.width() == 2. * self.bounds.height()
            && matches!(
                id,
                CardId::JulietteFirePunch | CardId::EstelleChargedShot | CardId::ZentaroFlashCut
            )
    }

    // Offset and scale map the full face into the original texture. The three
    // existing white-paper illustrations have individual focal points. Keep
    // the full master available below the HUD crop (Charged Shot).
    pub(super) fn face_uv(&self, id: CardId, aspect: f32) -> Vec4 {
        let (center, top, height) = match (self.is_paper_study(id), id) {
            (true, CardId::JulietteFirePunch) => (0.705, 0.058, 0.80),
            (true, CardId::EstelleChargedShot) => (0.334, 0.041, 0.638),
            (true, CardId::ZentaroFlashCut) => (0.415, -0.035, 0.79),
            _ => (0.5, 0., 1.),
        };
        let scale = if self.bounds.height() > self.bounds.width() {
            self.bounds.height().min(self.bounds.width() / aspect)
        } else {
            self.bounds.height() / height
        };
        let span = Vec2::new(aspect * scale, scale);
        let origin = self.bounds.min + Vec2::new(self.bounds.width() * center, 0.)
            - span * Vec2::new(0.5, top);
        let offset = origin / self.size;
        let ratio = span / self.size;
        Vec4::new(offset.x, offset.y, ratio.x, ratio.y)
    }

    pub(crate) fn image_node(&self, aspect: f32) -> ImageNode {
        let mut image = ImageNode::new(self.image.clone());
        image.rect = Some(cover(self.bounds, aspect));
        image
    }
}

impl ArtCtx<'_> {
    pub(crate) fn plays(&self, images: &mut Assets<Image>) -> HashMap<CardId, PlayArt> {
        let path = self.assets_root.join("ui/plays/frames.json");
        let Ok(file) = std::fs::File::open(&path) else {
            error!("Missing card framing file {}", path.display());
            return HashMap::new();
        };
        let frames: Frames = match serde_json::from_reader(file) {
            Ok(data) => data,
            Err(e) => {
                error!("Invalid card framing file {}: {e}", path.display());
                return HashMap::new();
            }
        };
        // Share textures across all cards that use the same source.
        let mut sources = HashMap::new();
        frames
            .into_iter()
            .filter_map(|(id, (name, l, t, r, b))| {
                let rel = source_path(&name)?;
                let image = sources
                    .entry(rel.clone())
                    .or_insert_with(|| {
                        illustrations::load(&self.assets_root.join(rel), false, images)
                            .map(|(image, _)| image)
                    })
                    .clone()?;
                let bounds = Rect::new(l as f32, t as f32, r as f32, b as f32);
                let size = images.get(&image)?.size_f32();
                Some((
                    id,
                    PlayArt {
                        image,
                        size,
                        bounds,
                    },
                ))
            })
            .collect()
    }
}

fn cover(bounds: Rect, aspect: f32) -> Rect {
    let width = bounds.width().min(bounds.height() * aspect);
    Rect::from_center_size(bounds.center(), Vec2::new(width, width / aspect))
}

pub(crate) fn thumbnail(
    parent: &mut ChildBuilder,
    assets: &PixelArtAssets,
    id: CardId,
    height: f32,
) {
    let width = height * 2.;
    let frame = Node {
        width: Val::Px(width),
        height: Val::Px(height),
        flex_shrink: 0.,
        ..default()
    };
    spawn_play(parent, assets, id, frame, width, height);
}

/// The icon remains a small secondary cue. A missing illustration falls back to the icon alone.
pub(crate) fn spawn_play(
    parent: &mut ChildBuilder,
    assets: &PixelArtAssets,
    id: CardId,
    frame: Node,
    width: f32,
    height: f32,
) {
    let art = assets.plays.get(&id);
    parent
        .spawn((frame, BackgroundColor(NAVY), PickingBehavior::IGNORE))
        .with_children(|p| {
            if let Some(art) = art {
                let image = art.image_node(width / height);
                p.spawn((image, area(0., 0., width, height), PickingBehavior::IGNORE));
            } else {
                let icon = assets.cards.get(&id).cloned().unwrap_or_else(|| {
                    let def = os_core::card_def(id, os_core::CardOwner::Manager);
                    assets.card_category_icon(def.category, id.is_coach_card())
                });
                let size = height.min(width) * 0.72;
                art_at(p, icon, (width - size) * 0.5, (height - size) * 0.5, size);
            }
        });
}

#[cfg(test)]
mod tests {
    use super::*;
    use os_core::strikers::{striker_card_ids, striker_slug};

    #[test]
    fn portrait_face_fills_every_card_and_preserves_the_source_aspect() {
        let art = PlayArt {
            image: Handle::default(),
            bounds: Rect::new(0., 0., 1000., 1500.),
            size: Vec2::new(1000., 1500.),
        };
        for aspect in [
            340. / 490.,
            192. / 310.,
            192. / 282.,
            224. / 360.,
            344. / 278.,
        ] {
            let map = art.face_uv(CardId::JulietteFireSurge, aspect);
            assert!(map.x >= -1e-6 && map.x + map.z <= 1.000001);
            assert!(map.y >= -1e-6 && map.y + map.w <= 1.000001);
            assert!((map.z * 1000. / (map.w * 1500.) - aspect).abs() < 0.0001);
        }
    }

    #[test]
    fn portrait_replacements_preserve_painted_whites_and_use_their_own_frames() {
        let mut art = PlayArt {
            image: Handle::default(),
            bounds: Rect::new(0., 40., 980., 1536.),
            size: Vec2::new(1024., 1536.),
        };
        for id in [CardId::JulietteFirePunch, CardId::EstelleChargedShot, CardId::ZentaroFlashCut] {
            assert!(!art.is_paper_study(id));
            for aspect in [340. / 490., 192. / 295., 192. / 282., 224. / 360., 224. / 298.] {
                let map = art.face_uv(id, aspect);
                assert_eq!(map, art.face_uv(CardId::JulietteFireSurge, aspect));
                assert!(map.x >= -1e-6 && map.x + map.z <= 980. / 1024. + 1e-6);
                assert_eq!(map.y, 40. / 1536.);
                assert!(map.y + map.w <= 1.000001);
            }
        }
        art.bounds = Rect::new(0., 0., 1024., 512.);
        assert!(art.is_paper_study(CardId::ZentaroFlashCut));
        assert!(!art.is_paper_study(CardId::JulietteFireSurge));
    }

    #[test]
    fn design_references_cannot_be_card_art() {
        for file in [
            "ensemble.png",
            "juliette_splash.png",
            "juliette_goal.jpg",
            "juliette_concept.jpg",
            "../bad_actions.png",
        ] {
            assert!(source_path(file).is_none());
        }
    }

    #[test]
    fn every_card_has_dedicated_art_or_an_explicit_pending_entry() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets");
        let frames: Frames =
            serde_json::from_slice(&std::fs::read(root.join("ui/plays/frames.json")).unwrap())
                .unwrap();
        let pending: Vec<CardId> =
            serde_json::from_slice(&std::fs::read(root.join("ui/plays/pending.json")).unwrap())
                .unwrap();
        assert_eq!(frames.len() + pending.len(), CardId::ALL_BUILTINS.len());
        let pending: std::collections::HashSet<_> = pending.into_iter().collect();
        let mut seen = std::collections::HashSet::new();
        for id in CardId::ALL_BUILTINS.iter() {
            assert_ne!(pending.contains(id), frames.contains_key(id), "{id:?}");
            if pending.contains(id) {
                continue;
            }
            let frame = &frames[id];
            let (name, l, t, r, b) = frame;
            let path = root.join(source_path(name).unwrap());
            let (w, h) = ::image::image_dimensions(&path).unwrap();
            assert!(
                r > l
                    && b > t
                    && *r <= w
                    && *b <= h
                    && (r - l == (b - t) * 2
                        || (3 * (b - t)..=4 * (b - t)).contains(&(5 * (r - l)))),
                "{id:?}: {frame:?}"
            );
            assert!(seen.insert(frame), "Duplicate crop {id:?}");
        }
        for striker in os_core::all_strikers() {
            let slug = striker_slug(striker);
            for id in striker_card_ids(striker) {
                if pending.contains(&id) {
                    continue;
                }
                let source = &frames[&id].0;
                assert!(source.starts_with(&format!("{slug}_")), "{id:?}: {source}");
            }
            assert!(root.join(format!("ui/busts_hd/{slug}.png")).is_file());
            assert_eq!(
                ::image::image_dimensions(root.join(format!("sprites/{slug}_sheet.png"))).unwrap(),
                (512, 1280)
            );
        }
    }
}
