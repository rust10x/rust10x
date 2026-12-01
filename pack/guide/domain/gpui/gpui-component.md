# gpui-component Best Practices

Use this guide when adding the `gpui-component` crate to a GPUI application. For view construction and subscriptions, see [GPUI View and Component Best Practices](gpui-view.md).

## Keep GPUI dependencies compatible

```toml
[dependencies]
gpui-pre = "=0.3.14"
gpui-pre-platform = { version = "=0.3.14", features = ["font-kit"] }
gpui-component = "=0.11.0"

[target.'cfg(target_os = "macos")'.dependencies]
gpui-pre-apple = { version = "=0.3.14", features = ["runtime_shaders"] }
```

These versions may change over time. Upgrade the direct `gpui-pre` crates together. Run `cargo tree -d` to check that the app and `gpui-component` resolve the same `gpui-pre` version so their GPUI types are compatible.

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

Call `configure_components(app)` once from `run_app`, before opening the window, in place of a separate `gpui_component::init(app)` call. For a plain GPUI window without `gpui_component::Root`, set the rem base with `win.set_rem_size(px(REM_BASE_SIZE))` in the window-opening callback instead.

## Update the rem size at runtime

If the app offers zoom shortcuts, initialize `ThemeState` from `REM_BASE_SIZE` and use its value for the initial `Theme::global_mut(app).font_size`. Install the state as a GPUI global before binding the actions. This gives startup and the shortcuts one source of truth for the current rem size.

In `src/action/zoom.rs`, bind `ZoomIn` to `cmd-+` and `ZoomOut` to `cmd--`. The prototype also binds `cmd-=` and `cmd-shift-=` to `ZoomIn` for keyboards that share the plus and equals key. Each handler delegates to the same helper, passing either `ThemeState::zoom_in` or `ThemeState::zoom_out`.

Excerpt from `src/action/zoom.rs`:

```rust
fn apply_zoom(
	app: &mut App,
	update: impl FnOnce(&mut ThemeState),
) {
	let theme_state = app.global_mut::<ThemeState>();
	update(theme_state);
	let rem_size = px(theme_state.rem_size());
	Theme::global_mut(app).font_size = rem_size;
	app.refresh_windows();
}
```

Update the theme font size rather than setting a separate rem size on each component window. Refreshing the windows lets the component root apply the new scale without reopening them. Use rem-based sizes for layout that should scale, and pixel values for measurements that should stay fixed. Verify zooming in and out with and without a focused input, and check that zooming out stops at the minimum.

## Wrap the application view only when using gpui-component

In plain GPUI, return the `RootView` entity directly from the `open_window` callback. When the window uses `gpui-component`, create `RootView` in the same callback, but return a `gpui_component::Root` entity that wraps it. The application view still owns its state, while the wrapper provides the window-level root for the component crate.

Window-opening callback in `src/app.rs`:

```rust
app.open_window(options, |win, app| {
	let view = app.new(|cx| RootView::new(win, cx));
	app.new(|cx| gpui_component::Root::new(view, win, cx))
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
