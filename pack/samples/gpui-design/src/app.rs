use crate::action::bind_zoom_shortcuts;
use crate::global::ThemeState;
use crate::support::color::oklch;
use crate::view::RootView;
use crate::{Result, win};
use gpui::{App, AppContext, TitlebarOptions, WindowBounds, WindowOptions, point, px, size};
use gpui_component::{Theme, ThemeMode};

const INITIAL_WINDOW: (f32, f32) = (480., 280.); // (width, height)
const REM_BASE_SIZE: f32 = 32.;
pub const TITLEBAR_H: f32 = 38.;
const TRAFFIC_LIGHT_H: f32 = 14.;

pub fn run_app() {
	gpui_platform::application().run(|app: &mut App| {
		// -- init gpui component
		gpui_component::init(app);

		// -- Theme Setup
		Theme::change(ThemeMode::Dark, None, app);
		let theme_state = ThemeState::new(REM_BASE_SIZE);
		let theme = Theme::global_mut(app);
		theme.font_size = px(theme_state.rem_size());
		theme.ring = oklch(0.68, 0.16, 255.); // blue focus ring

		// -- Global State and Shortcuts
		app.set_global(theme_state);
		bind_zoom_shortcuts(app);

		// -- Win Options
		let (width, height) = INITIAL_WINDOW;
		let options = WindowOptions {
			window_bounds: Some(WindowBounds::Windowed(win::pos_win(app, size(px(width), px(height))))),
			titlebar: Some(TitlebarOptions {
				appears_transparent: true,
				traffic_light_position: Some(point(px(12.), px((TITLEBAR_H - TRAFFIC_LIGHT_H) / 2.))),
				..Default::default()
			}),
			..Default::default()
		};

		// -- Open App
		if let Err(error) = open_root_window(app, options) {
			eprintln!("Could not open the app window: {error}");
			app.quit();
			return;
		}

		// -- bring window to front (first click not swallowed)
		app.activate(true); // if false, won't set focus on (nice for dev)

		// -- Quit on close window
		app.on_window_closed(|app, _win_id| {
			if app.windows().is_empty() {
				app.quit();
			}
		})
		.detach();
	});
}

// region:    --- Support

fn open_root_window(app: &mut App, options: WindowOptions) -> Result<()> {
	app.open_window(options, |window, app| {
		// window.set_rem_size(px(REM_BASE_SIZE)); // when no in gpui-component

		let view = app.new(|cx| RootView::new(window, cx));
		app.new(|cx| gpui_component::Root::new(view, window, cx))
	})
	.map_err(|error| error.to_string())?;
	Ok(())
}

// endregion: --- Support
