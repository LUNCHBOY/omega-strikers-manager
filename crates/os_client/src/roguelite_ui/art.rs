//! Icon art lookup for roguelite screens (event scenes, card art, relic art).
//!
//! Art lives under `assets/ui/art/{event_icons,cards,relics}/<snake_case_id>.png`. Missing files
//! return `None` so screens can fall back to backdrops or category icons while art is produced.

use std::path::PathBuf;

use bevy::image::{ImageLoaderSettings, ImageSampler};
use bevy::prelude::*;
use os_core::{CardId, ClubEventId, CoachRelicId};

pub struct ArtCtx<'a> {
    pub server: &'a AssetServer,
    pub assets_root: PathBuf,
}

impl<'a> ArtCtx<'a> {
    pub fn new(server: &'a AssetServer, data_dir: &std::path::Path) -> Self {
        let assets_root = data_dir
            .parent()
            .map(|p| p.to_path_buf())
            .unwrap_or_else(|| PathBuf::from("assets"));
        Self {
            server,
            assets_root,
        }
    }

    pub(super) fn load_if_exists(&self, rel: String) -> Option<Handle<Image>> {
        if !self.assets_root.join(&rel).exists() {
            return None;
        }
        Some(
            self.server
                .load_with_settings(rel, |s: &mut ImageLoaderSettings| {
                    s.sampler = ImageSampler::linear();
                }),
        )
    }

    pub fn event(&self, ev: ClubEventId) -> Option<Handle<Image>> {
        self.load_if_exists(format!(
            "ui/art/event_icons/{}.png",
            snake_case(&format!("{:?}", ev))
        ))
    }

    pub fn card(&self, id: CardId) -> Option<Handle<Image>> {
        self.load_if_exists(format!(
            "ui/art/cards/{}.png",
            snake_case(&format!("{:?}", id))
        ))
    }

    pub fn relic(&self, r: CoachRelicId) -> Option<Handle<Image>> {
        self.load_if_exists(format!(
            "ui/art/relics/{}.png",
            snake_case(&format!("{:?}", r))
        ))
    }
}

/// `ClarionChain1Invite` -> `clarion_chain1_invite`.
pub fn snake_case(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 8);
    for (i, ch) in s.chars().enumerate() {
        if ch.is_ascii_uppercase() {
            if i > 0 {
                out.push('_');
            }
            out.push(ch.to_ascii_lowercase());
        } else {
            out.push(ch);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::snake_case;

    #[test]
    fn required_art_and_optional_card_icons_are_valid() {
        use os_core::{CardId, ClubEventId, CoachRelicId};
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/ui/art");
        let check = |folder: &str, name: String| {
            let file = root.join(folder).join(format!("{}.png", snake_case(&name)));
            let (w, h) =
                image::image_dimensions(&file).unwrap_or_else(|e| panic!("{} {e}", file.display()));
            assert!(w >= 256 && h >= 160, "{}", file.display());
        };
        for id in CardId::ALL_BUILTINS {
            // The plays module decodes and checks a distinct illustration
            // for every built-in. The secondary badge is optional.
            let name = format!("{id:?}");
            if root.join("cards").join(format!("{}.png", snake_case(&name))).is_file() {
                check("cards", name);
            }
        }
        for id in ClubEventId::ALL {
            check("event_icons", format!("{id:?}"));
        }
        for id in CoachRelicId::ALL {
            check("relics", format!("{id:?}"));
        }
        for id in os_core::all_strikers()
            .into_iter()
            .flat_map(os_core::awakening_pool_for_striker)
        {
            check("awakenings", format!("{id:?}"));
        }
    }

    #[test]
    fn snake_case_matches_art_file_names() {
        assert_eq!(snake_case("ClarionChain1Invite"), "clarion_chain1_invite");
        assert_eq!(snake_case("DuoBobaHangout"), "duo_boba_hangout");
        assert_eq!(snake_case("AcademyGuestMentor"), "academy_guest_mentor");
    }
}
