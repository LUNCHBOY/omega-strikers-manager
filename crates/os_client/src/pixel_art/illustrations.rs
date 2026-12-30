//! Preserve the native image and build smaller GPU levels for UI minification.
//! Pixel icons, sprite sheets and gameplay textures keep their own samplers.
use bevy::prelude::*;
use std::collections::HashMap;
use std::path::Path;

pub(crate) type Portraits = HashMap<String, (Handle<Image>, Vec2)>;

pub(crate) fn portraits(root: &Path, images: &mut Assets<Image>) -> Portraits {
    os_core::all_strikers()
        .into_iter()
        .filter_map(|id| {
            let slug = os_core::strikers::striker_slug(id);
            let rel = format!("ui/busts_hd/{slug}.png");
            let (handle, offset) = load(&root.join(rel), true, images)?;
            Some((slug.to_owned(), (handle, offset)))
        })
        .collect()
}

pub(crate) fn load(
    path: &Path,
    square: bool,
    images: &mut Assets<Image>,
) -> Option<(Handle<Image>, Vec2)> {
    let pixels = ::image::open(path)
        .map_err(|e| error!("Cannot read {}: {e}", path.display()))
        .ok()?
        .into_rgba8();
    let (texture, offset) = prepare(pixels, square);
    Some((images.add(texture), offset))
}

fn prepare(pixels: ::image::RgbaImage, square: bool) -> (Image, Vec2) {
    let (w, h) = pixels.dimensions();
    // Portrait nodes are square. Center the unscaled art on transparent padding,
    // retaining the offset so card rectangles still address the original pixels.
    let (pixels, offset) = if square && w != h {
        let size = w.max(h);
        let (x, y) = ((size - w) / 2, (size - h) / 2);
        let mut padded = ::image::RgbaImage::new(size, size);
        ::image::imageops::replace(&mut padded, &pixels, x.into(), y.into());
        (padded, Vec2::new(x as f32, y as f32))
    } else {
        (pixels, Vec2::ZERO)
    };
    let (mut w, mut h) = pixels.dimensions();
    let mut texture = Image::from_dynamic(
        ::image::DynamicImage::ImageRgba8(pixels),
        true,
        bevy::asset::RenderAssetUsages::RENDER_WORLD,
    );
    texture.sampler = bevy::image::ImageSampler::linear();
    // RGBA8, single layer, consecutive levels as expected by wgpu. Weight color
    // by coverage to avoid dark fringes around transparent hair and equipment.
    let mut start = 0;
    texture.data.reserve(texture.data.len() / 3);
    while w.min(h) >= 16 {
        let (nw, nh) = (w / 2, h / 2);
        let next = texture.data.len();
        for y in 0..nh {
            let sy = (y * h + nh / 2) / nh;
            for x in 0..nw {
                let sx = (x * w + nw / 2) / nw;
                let i = start + 4 * (sy * w + sx) as usize;
                let j = i + 4 * w as usize;
                let mut rgba = [0u32; 4];
                for base in [i, i + 4, j, j + 4] {
                    let p = &texture.data[base..base + 4];
                    let alpha = p[3] as u32;
                    for k in 0..3 {
                        rgba[k] += p[k] as u32 * alpha;
                    }
                    rgba[3] += alpha;
                }
                let a = rgba[3].max(1);
                for v in &rgba[..3] {
                    texture.data.push(((v + a / 2) / a) as u8);
                }
                texture.data.push(((rgba[3] + 2) / 4) as u8);
            }
        }
        texture.texture_descriptor.mip_level_count += 1;
        (w, h, start) = (nw, nh, next);
    }
    (texture, offset)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn portrait_pixels_and_mips_keep_aspect_and_transparent_edges() {
        let mut pixels = ::image::RgbaImage::new(17, 21);
        pixels.put_pixel(0, 0, ::image::Rgba([255, 105, 78, 255]));
        let (image, offset) = prepare(pixels, true);
        assert_eq!(offset, Vec2::new(2., 0.));
        assert_eq!(&image.data[8..12], &[255, 105, 78, 255]);
        assert_eq!(image.texture_descriptor.mip_level_count, 2);
        assert_eq!(image.data.len(), 4 * (21 * 21 + 10 * 10));
        let index = 4 * (21 * 21 + 1);
        assert_eq!(&image.data[index..index + 4], &[255, 105, 78, 64]);
    }
}
