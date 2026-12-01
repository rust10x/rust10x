use gpui::Hsla;
use palette::{FromColor, Hsl, Oklch, Srgb};

pub fn oklch(lightness: f32, chroma: f32, hue: f32) -> Hsla {
	oklcha(lightness, chroma, hue, 1.0)
}

pub fn oklcha(lightness: f32, chroma: f32, hue: f32, alpha: f32) -> Hsla {
	let rgb = Srgb::from_color(Oklch::new(lightness, chroma, hue));
	let hsl = Hsl::from_color(rgb);

	Hsla {
		h: hsl.hue.into_positive_degrees() / 360.0,
		s: hsl.saturation,
		l: hsl.lightness,
		a: alpha,
	}
}
