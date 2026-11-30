# GPUI Best Practices

## When to use this guide

Use this guide when writing or reviewing Rust GPUI applications. It covers dependency compatibility, internal helpers, and how to structure rendered entities.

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

- Keep app startup and window creation separate from entity rendering.

- Put shared color and window helpers in `src/support/color.rs` and `src/support/win.rs`. Declare `mod support;` at the application crate root and use `pub(crate)` for the child modules and helper functions that other application modules need. Callers can import `crate::support::color::oklch` and `crate::support::win::pos_win` without exposing `color` or `win` as top-level modules.

- Follow the Rust10x module conventions: use `src/support/mod.rs` for module declarations and intentional reexports, not implementation code.

## Define colors in OKLCH

Define app-authored colors with `oklch(lightness, chroma, hue)` or `oklcha(lightness, chroma, hue, alpha)`. Prefer these helpers over inline hex literals when defining a palette or choosing component colors.

In `src/support/color.rs`, use `palette` to convert OKLCH to HSL and return `gpui::Hsla`. Keep the conversion out of views. The input hue is in degrees, so normalize the converted HSL hue to GPUI's `0..1` scale by dividing its positive degree value by `360`. Preserve the supplied alpha, and have `oklch` delegate to `oklcha` with an alpha of `1.0`.

## Centralize window placement

Keep reusable placement logic in `src/support/win.rs`. Use a `pos_win` helper that takes an `&App` and a `Size<Pixels>` and returns `Bounds<Pixels>` for `WindowBounds::Windowed`.

For top-right placement, subtract the window width and right offset from the primary display's right edge, then add the top offset to the display's top edge. If no primary display is available, use a defined fallback origin. Choose offsets and fallback coordinates that suit the application's window layout.

## Separate constructor, render, and factory implementations

Keep the blocks separate and in this order in the entity's source file. This lets readers find state initialization first, scan the main UI tree next, and open the child-building details only when needed:

1. Use an inherent `impl` for constructors that take initial data, such as `new(text: impl Into<SharedString>)`. Use a separate `impl Default` when the initial state needs no arguments.
2. Use a dedicated `impl Render for Entity`. Derive display values from entity state before building the element tree, and keep the main structure visible in `render`.
3. When needed, add a separate inherent `impl` after `Render` for subcomponent factories. Keep small factories beside the entity. Give a child its own entity file when it needs to own its state or lifecycle.

Entity file: `src/status.rs`

```rust
use gpui::{Context, IntoElement, ParentElement, Render, SharedString, Styled, Window, div};

use crate::support::color::oklch;

pub(crate) struct Status {
	text: SharedString,
}

impl Status {
	pub(crate) fn new(text: impl Into<SharedString>) -> Self {
		Self { text: text.into() }
	}
}

impl Render for Status {
	fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
		div().child(self.status_label())
	}
}

impl Status {
	fn status_label(&self) -> impl IntoElement {
		div().text_color(oklch(0.68, 0.16, 255.)).child(self.text.clone())
	}
}
```

## Make the render chain easy to scan

Use Rust10x `// -- ...` section markers for distinct parts of an element chain. Omit sections that do not apply. Use the same ordering in child factories:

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
	.on_click(cx.listener(|this, _event, _window, cx| {
		let id = ElementId::from("blue");
		this.sel_id = (this.sel_id.as_ref() != Some(&id)).then_some(id);
		cx.notify();
	}))
```

Use `cx.listener` to mutate the entity when an event arrives, and call `cx.notify()` when the change should redraw the view. Use stable IDs for stateful interactions. Raw mouse-move handlers do not require an ID just to receive events.
