# gpui-component Best Practices

Use this guide when adding the `gpui-component` crate to a GPUI application. For view construction and subscriptions, see [GPUI View and Component Best Practices](gpui-view.md).

## Keep GPUI dependencies compatible

The prototype uses `gpui-component = "0.11.0"` with exact `=0.3.14` pins for `gpui-pre`, `gpui-pre-platform`, and the macOS-only `gpui-pre-apple`. It enables `font-kit` on the platform crate and `runtime_shaders` on the Apple crate.

Treat these versions as a known baseline, not permanent requirements. When upgrading, update the direct GPUI pins together and use `cargo tree -d` to check that `gpui-component` and your app resolve to the same `gpui-pre` version. Otherwise, GPUI types passed between the app and the component crate can be incompatible. See [GPUI dependency compatibility](gpui-overall.md#pin-the-gpui-pre-release-crates-together) for the manifest example.

## Initialize components before opening windows

Call `gpui_component::init(app)` in `run_app` before opening any window that uses the crate. If the app chooses an explicit theme, set it after initialization. The prototype chooses dark mode with `Theme::change(ThemeMode::Dark, None, app)`.

## Customize the theme at startup

Select the theme mode before applying overrides. In `src/app.rs`, use `Theme::global_mut(app)` after `Theme::change` and before opening the window. This keeps shared defaults out of individual views. The prototype sets the theme font size to control the root's rem scale and uses the app's OKLCH helper to customize the focus ring.

```rust
use crate::support::color::oklch;
use gpui::px;
use gpui_component::{Theme, ThemeMode};

const REM_BASE_SIZE: f32 = 32.;

fn configure_components(app: &mut gpui::App) {
	// -- init gpui component
	gpui_component::init(app);
	Theme::change(ThemeMode::Dark, None, app);
	let theme = Theme::global_mut(app);
	theme.font_size = px(REM_BASE_SIZE);
	theme.ring = oklch(0.68, 0.16, 255.); // blue focus ring
}
```

Call `configure_components(app)` once from `run_app`, before opening the window, in place of a separate `gpui_component::init(app)` call. For a plain GPUI window without `gpui_component::Root`, set the rem base with `window.set_rem_size(px(REM_BASE_SIZE))` in the window-opening callback instead.

## Wrap the application view only when using gpui-component

In plain GPUI, return the `RootView` entity directly from the `open_window` callback. When the window uses `gpui-component`, create `RootView` in the same callback, but return a `gpui_component::Root` entity that wraps it. The application view still owns its state, while the wrapper provides the window-level root for the component crate.

Window-opening callback in `src/app.rs`:

```rust
app.open_window(options, |window, app| {
	let view = app.new(|cx| RootView::new(window, cx));
	app.new(|cx| gpui_component::Root::new(view, window, cx))
})
```

Keep handling window-opening errors as you would in a plain GPUI app. In the prototype, the callback lives in `open_root_window`, and `run_app` reports an open failure and quits.

## Clear input focus when clicking outside

For a view with one input, put the outside mouse-down handler on a wrapper sized to the input, not on the full window. GPUI checks the wrapper's bounds, so a click in the surrounding view calls `win.blur(app)`, while a click inside the wrapper can still focus or edit the input. Bring `gpui::InteractiveElement` into scope for `.on_mouse_down_out(...)`.

Excerpt from `src/view/root_view.rs`:

```rust
div()
	// -- Layout
	.w_full()
	.max_w(px(280.))
	// -- Content
	.child(Input::new(&self.name_input))
	// -- Behavior
	.on_mouse_down_out(|_evt, win, app| win.blur(app)) // click outside → drop focus
```

`win.blur(app)` clears the window's current focus, not just this input's focus. In a view with multiple focusable controls, check that the input owns focus before blurring so its outside handler does not clear focus from another control.
