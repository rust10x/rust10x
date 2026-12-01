# GPUI Best Practices

## When to use this guide

Use this guide when writing or reviewing Rust GPUI applications. It covers dependency compatibility, internal helpers, and how to structure rendered entities.

For application views and components, initialize window-dependent state in a `new(win, cx)` constructor called from `open_window`. Keep `render()` focused on describing the UI, retain subscriptions on the owning view when callbacks are needed, and read entity state during rendering when all you need is to display its value. See [GPUI View and Component Best Practices](gpui-view.md) for these patterns, illustrated with an input from `gpui-component`.

## Pin the GPUI pre-release crates together

Use exact, matching versions for the direct `gpui-pre` crates in `Cargo.toml`. The configuration below pins the core, platform, and Apple crates to `=0.3.14`:

```toml
[target.'cfg(target_os = "macos")'.dependencies]
gpui-pre-apple = { version = "=0.3.14", features = ["runtime_shaders"] }

[dependencies]
gpui-pre = "=0.3.14"
gpui-pre-platform = { version = "=0.3.14", features = ["font-kit"] }
gpui-component = "0.11.0"
palette = "0.7.7"
```

Treat `0.3.14` as a baseline, not a permanent version requirement. Upgrade the direct `gpui-pre` crates together, let Cargo update `Cargo.lock`, and check that `gpui-component` uses the same resolved `gpui-pre` version. This matters when passing GPUI types across crate boundaries. Use `cargo tree -d` to check for duplicate versions and build the affected targets. Keep the Apple dependency under the macOS target configuration.

## Organize entities and shared helpers

- Give each rendered entity its own source file. Keep the entity type, its constructor or `Default` implementation, its `Render` implementation, and its entity-specific factories together.

- Group application views under `src/view/`. Name Rust source files in `snake_case`: use `src/view/root_view.rs`, not `src/view/root-view.rs`.

- Keep `src/view/mod.rs` focused on module declarations and intentional reexports. Reexport commonly used views at the `view` level so callers can use `crate::view::RootView` without repeating the file module name. Keep the view implementation in its own file.

- Keep app startup and window creation separate from entity rendering.

- Put shared color and window helpers in `src/support/color.rs` and `src/support/win.rs`. Declare `mod support;` at the binary's crate root. Use `pub` for child modules and helpers that other application modules need, and keep implementation details private. Callers can import `crate::support::color::oklch` and `crate::support::win::pos_win` without exposing `color` or `win` as top-level modules. A binary rooted at `main.rs` does not need `pub(crate)` on each shared item.

- Follow the Rust10x module conventions: use `src/support/mod.rs` for module declarations and intentional reexports, not implementation code.

View module: `src/view/mod.rs`

```rust
// region:    --- Modules

pub mod root_view;

// Note: For now, flatten most views
pub use root_view::*;

// endregion: --- Modules
```

## Define colors in OKLCH

Define app-authored colors with `oklch(lightness, chroma, hue)` or `oklcha(lightness, chroma, hue, alpha)`. Prefer these helpers over inline hex literals when defining a palette or choosing component colors.

In `src/support/color.rs`, use `palette` to convert OKLCH to HSL and return `gpui::Hsla`. Keep the conversion out of views. The input hue is in degrees, so normalize the converted HSL hue to GPUI's `0..1` scale by dividing its positive degree value by `360`. Preserve the supplied alpha, and have `oklch` delegate to `oklcha` with an alpha of `1.0`.

## Centralize window placement

Keep reusable placement logic in `src/support/win.rs`. Use a `pos_win` helper that takes an `&App` and a `Size<Pixels>` and returns `Bounds<Pixels>` for `WindowBounds::Windowed`.

For top-right placement, use separate constants for the horizontal and vertical offsets so each inset can be tuned independently. Subtract the window width and `WINDOW_TOP_RIGHT_OFFSET_X` from the primary display's right edge, then add `WINDOW_TOP_RIGHT_OFFSET_Y` to its top edge. If no primary display is available, use the two offsets as the fallback origin. The prototype uses 32 pixels from the right and 128 pixels from the top.

Declare placement constants immediately below the imports in `src/support/win.rs`. Keep the initial window dimensions together in an `INITIAL_WINDOW` tuple immediately below the imports in `src/app.rs`, and document the tuple order as `(width, height)`.

Window placement helper: `src/support/win.rs`

```rust
use gpui::{App, Bounds, Pixels, Size, point, px};

const WINDOW_TOP_RIGHT_OFFSET_X: Pixels = px(32.);
const WINDOW_TOP_RIGHT_OFFSET_Y: Pixels = px(128.);

pub fn pos_win(app: &App, size: Size<Pixels>) -> Bounds<Pixels> {
	let origin = app.primary_display().map_or_else(
		|| point(WINDOW_TOP_RIGHT_OFFSET_X, WINDOW_TOP_RIGHT_OFFSET_Y),
		|display| {
			let bounds = display.bounds();
			point(
				bounds.origin.x + bounds.size.width - size.width - WINDOW_TOP_RIGHT_OFFSET_X,
				bounds.origin.y + WINDOW_TOP_RIGHT_OFFSET_Y,
			)
		},
	);

	Bounds { origin, size }
}
```

## Structure app startup and window lifecycle

Keep `main` as the entry point and have it call `app::run_app()`. Declare `mod app;`, `mod support;`, and `mod view;` at the crate root. Declare `root_view` inside `view`, then import its reexport as `crate::view::RootView` in `app.rs`. In `src/support/mod.rs`, declare `pub mod color;` and `pub mod win;` so sibling modules can use the helpers through `crate::support` without making them top-level modules.

Name arguments and local variables of type `App`, `&App`, or `&mut App` `app`, not `ctx`. This applies to startup, window callbacks, and helpers like `pos_win`. Name `Window` arguments and local variables `win`, including borrowed windows. Use `_win` for unused arguments. Use `cx` for an entity's `Context<Self>` to distinguish entity-level work from application-level work.

In `run_app`, calculate the initial bounds, then open the window and construct its root entity. If opening the window fails, report the error, quit, and return. After a successful open, call `app.activate(true)` to bring the app forward so the first click is not used just to activate it. Register `on_window_closed`, detach the subscription so it stays registered after startup returns, and quit only when `app.windows().is_empty()`. Closing one window should not quit an app that still has others open.

Startup file: `src/app.rs`

```rust
use crate::support::win;
use crate::view::RootView;
use gpui::{App, AppContext, TitlebarOptions, WindowBounds, WindowOptions, px, size};

const INITIAL_WINDOW: (f32, f32) = (480., 280.); // (width, height)

pub fn run_app() {
	gpui_platform::application().run(|app: &mut App| {
		// -- Win Options
		let (width, height) = INITIAL_WINDOW;
		let bounds = win::pos_win(app, size(px(width), px(height)));
		let options = WindowOptions {
			window_bounds: Some(WindowBounds::Windowed(bounds)),
			titlebar: Some(TitlebarOptions {
				appears_transparent: true,
				..Default::default()
			}),
			is_resizable: true,
			..Default::default()
		};

		// -- Open App
		if let Err(error) = app.open_window(options, |_win, app| app.new(|_ctx| RootView::default())) {
			eprintln!("Could not open the app window: {error}");
			app.quit();
			return;
		}

		// -- bring window to front (first click not swallowed)
		app.activate(true);

		// -- Quit on close window
		app.on_window_closed(|app, _win_id| {
			if app.windows().is_empty() {
				app.quit();
			}
		})
		.detach();
	});
}
```

## Separate constructor, render, and factory implementations

Keep the blocks separate and in this order in the entity's source file. This lets readers find state initialization first, scan the main UI tree next, and open the child-building details only when needed:

1. Use an inherent `impl` for constructors that take initial data, such as `new(text: impl Into<SharedString>)`. Use a separate `impl Default` when the initial state needs no arguments.
2. Use a dedicated `impl Render for Entity`. Derive display values from entity state before building the element tree, and keep the main structure visible in `render`.
3. When needed, add a separate inherent `impl` after `Render` for subcomponent factories. Keep small factories beside the entity. Give a child its own entity file when it needs to own its state or lifecycle.

Entity file: `src/view/status.rs`

```rust
use gpui::{Context, IntoElement, ParentElement, Render, SharedString, Styled, Window, div};

use crate::support::color::oklch;

pub struct Status {
	text: SharedString,
}

impl Status {
	pub fn new(text: impl Into<SharedString>) -> Self {
		Self { text: text.into() }
	}
}

impl Render for Status {
	fn render(&mut self, _win: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
		div()
			// -- Layout
			.flex()
			.items_center()
			// -- Content
			.child(self.status_label())
	}
}

impl Status {
	fn status_label(&self) -> impl IntoElement {
		div()
			// -- Style
			.text_color(oklch(0.68, 0.16, 255.))
			// -- Content
			.child(self.text.clone())
	}
}
```

## Use the entity GPUI lends you

In `render()`, access your own entity through `self`; in an `update` closure, use `this`. Reading or updating that same entity through an `Entity<T>` handle panics while GPUI has lent it out. You can still use handles to other entities, such as `self.name_input.read(cx)`.

## Make the render chain easy to scan

Use Rust10x `// -- ...` section markers on every new `div()`, including children and grandchildren written inline and `div()` chains returned by child factories. Each `div()` gets its own markers; the parent's `// -- Content` does not replace the nested `div()`'s markers. Put each marker directly above the calls it groups, such as `// -- Layout` above sizing and alignment calls. Omit sections that do not apply, and use the same order at every depth:

1. **Identity:** Give the element a stable `.id(...)` before methods that need a `Stateful<Div>`, such as `.active(...)` or `.on_click(...)`.
2. **Layout:** Set size, flex direction, alignment, and spacing.
3. **Style:** Set backgrounds, borders, text styles, cursors, and shadows.
4. **Content:** Add text, children, and conditional elements.
5. **Behavior:** Put every interaction registration under `// -- Behavior`, including event listeners such as `.on_click(...)` and any activation hooks. Keep interaction styles such as `.active(...)` here too, even though they configure styling. Use `// -- Style` for styles that do not depend on interaction state.

```rust
div()
	// -- Identity
	.id("blue")
	// -- Layout
	.size_16()
	.flex()
	.items_center()
	.justify_center()
	// -- Style
	.bg(oklch(0.68, 0.16, 255.))
	.cursor_pointer()
	// -- Content
	.child("Blue")
	// -- Behavior
	.on_click(cx.listener(|this, _event, _win, cx| {
		let id = ElementId::from("blue");
		this.sel_id = (this.sel_id.as_ref() != Some(&id)).then_some(id);
		cx.notify();
	}))
```

Use `cx.listener` to mutate the entity when an event arrives, and call `cx.notify()` when the change should redraw the view. Use stable IDs for stateful interactions. Raw mouse-move handlers do not require an ID just to receive events.

In this example, the outer `// -- Content` groups the `.child(...)` call, and the inline child uses its own `// -- Layout` and `// -- Content` markers:

```rust
div()
	// -- Layout
	.px_4()
	// -- Style
	.bg(oklch(0.22, 0.025, 255.))
	// -- Content
	.child(
		div()
			// -- Layout
			.w_full()
			.max_w(px(280.))
			// -- Content
			.child(Input::new(&self.name_input)),
	)
```
