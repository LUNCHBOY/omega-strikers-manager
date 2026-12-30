use super::{MatchResource, PitchViewport};
use bevy::{
    asset::RenderAssetUsages,
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};
use os_core::Venue;

#[derive(Component)]
pub struct Field(Venue);

/// One pixel per court-grid cell. Nothing on this layer extends beyond the effect.
fn ink(venue: Venue, p: Vec2) -> [u8; 4] {
    if !venue.in_zone(p) {
        return [0; 4];
    }
    let p = p.abs();
    match venue {
        Venue::Ahten => [0; 4],
        Venue::Breakwater => {
            let q = p - Vec2::new(310., 0.);
            let r = q.length();
            let phase = (q.y.atan2(q.x.abs()) * 6. + r * 0.051).sin();
            if r > 149. || (r < 136. && r > 125. && phase > 0.) {
                [107, 245, 243, 180]
            } else if r < 22. || (phase > 0.82 && r < 105.) {
                [93, 233, 246, 95]
            } else {
                [9, 185, 191, 48]
            }
        }
        Venue::Summit => {
            let edge = (p.y - 240.).min(510. - p.x);
            let icy = ((p.x + p.y * 0.65) % 156.) < 16. || ((p.x + p.y * 0.65) % 156.) > 150.;
            if edge < 5. {
                [173, 227, 255, 202]
            } else if icy {
                [208, 243, 255, 68]
            } else {
                [92, 188, 255, 44]
            }
        }
        Venue::Afterdark => {
            let chevron = (p.x + (p.y % 120. - 60.).abs() * 0.65) % 48.;
            if p.x > 94. || p.y > 384. {
                [255, 163, 88, 190]
            } else if (7.0..17.0).contains(&chevron) {
                [255, 142, 65, 116]
            } else {
                [255, 40, 146, 42]
            }
        }
    }
}

pub fn setup_fields(mut commands: Commands, mut images: ResMut<Assets<Image>>) {
    for venue in Venue::ALL.into_iter().skip(1) {
        let mut data = Vec::with_capacity(480 * 270 * 4);
        for y in 0..270 {
            for x in 0..480 {
                let pos = Vec2::new(x as f32 - 239.5, 134.5 - y as f32) / 0.3;
                data.extend_from_slice(&ink(venue, pos));
            }
        }
        let img = Image::new(
            Extent3d {
                width: 480,
                height: 270,
                depth_or_array_layers: 1,
            },
            TextureDimension::D2,
            data,
            TextureFormat::Rgba8UnormSrgb,
            RenderAssetUsages::RENDER_WORLD,
        );
        commands.spawn((
            Sprite::from_image(images.add(img)),
            Visibility::Hidden,
            Field(venue),
        ));
    }
}

pub fn sync_fields(
    state: Res<MatchResource>,
    vp: Res<PitchViewport>,
    time: Res<Time>,
    mut q: Query<(&Field, &mut Sprite, &mut Transform, &mut Visibility)>,
) {
    for (field, mut sp, mut tf, mut vis) in &mut q {
        if state.match_state.arena.venue != field.0 {
            *vis = Visibility::Hidden;
            continue;
        }
        *vis = Visibility::Visible;
        sp.color = Color::WHITE.with_alpha(0.86 + 0.13 * (time.elapsed_secs() * 3.).sin());
        sp.custom_size = Some(Vec2::new(1600., 900.) * vp.scale);
        tf.translation = vp.center.extend(-4.);
    }
}
