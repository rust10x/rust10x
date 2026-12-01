use crate::global::ThemeState;
use gpui::{App, KeyBinding, actions};

actions!(zoom, [ZoomIn, ZoomOut, ZoomReset]);

pub fn bind_zoom_shortcuts(app: &mut App) {
	// -- Key Bindings
	app.bind_keys([
		KeyBinding::new("cmd-+", ZoomIn, None),
		KeyBinding::new("cmd-=", ZoomIn, None),
		KeyBinding::new("cmd-shift-=", ZoomIn, None),
		KeyBinding::new("cmd--", ZoomOut, None),
		KeyBinding::new("cmd-0", ZoomReset, None),
	]);

	// -- Action Handlers
	app.on_action(zoom_handler::<ZoomIn>(ThemeState::zoom_in));
	app.on_action(zoom_handler::<ZoomOut>(ThemeState::zoom_out));
	app.on_action(zoom_handler::<ZoomReset>(ThemeState::zoom_reset));
}

// region:    --- Support

fn zoom_handler<A>(update: fn(&mut ThemeState)) -> impl Fn(&A, &mut App) + 'static {
	move |_, app| ThemeState::apply_zoom(app, update)
}

// endregion: --- Support
