# GPUI View and Component Best Practices

Use this guide for application view and component patterns: initializing state, reading it during rendering, and managing subscriptions. The examples use `gpui-component` to illustrate these patterns.

## Initialize window-dependent state before rendering

Create component entities that need a `Window`, such as `InputState`, in the owning view's `new(win, cx)` constructor. Call the constructor from `app.open_window`, where both the window and the application context are available. Store required state as `Entity<InputState>` rather than using `Option` just because `Default` cannot initialize it.

Keep `render()` focused on reading state and describing the UI. Initializing entities or registering subscriptions in `render()` couples setup to redraws and can repeat that setup if the lazy state is reset.

View file: `src/view/root_view.rs`

```rust
use gpui::{AppContext, Context, Entity, IntoElement, ParentElement, Render, Window, div};
use gpui_component::input::{Input, InputState};

pub struct RootView {
	// -- States
	name_input: Entity<InputState>,
}

impl RootView {
	pub fn new(win: &mut Window, cx: &mut Context<Self>) -> Self {
		let name_input = cx.new(|cx| InputState::new(win, cx).placeholder("Type your name"));
		Self { name_input }
	}
}

impl Render for RootView {
	fn render(&mut self, _win: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
		let name = self.name_input.read(cx).value();

		div()
			// -- Content
			.child(Input::new(&self.name_input))
			.child(format!("Hello {name}"))
	}
}
```

In plain GPUI, return the application view directly from the `open_window` callback in `src/app.rs`:

```rust
let result = app.open_window(options, |win, app| {
	app.new(|cx| RootView::new(win, cx))
});
```

The input example above uses `gpui-component`, so its window needs the initialization and root wrapper shown in [gpui-component Best Practices](gpui-component.md#wrap-the-application-view-only-when-using-gpui-component). In either case, handle `result` as described in [GPUI Best Practices](gpui-overall.md#structure-app-startup-and-window-lifecycle).

## Scope subscriptions to the owning view

When a view needs to react to an event, register the subscription in its constructor and retain the returned `Subscription` on the view. Use a field such as `_input_subscription: Subscription` for one handle or `_subs: Vec<Subscription>` for several. Dropping the handle cancels the subscription, so storing it on the view makes the intended lifetime explicit. Avoid `.detach()` for subscriptions that should end with the view.

## Subscribe to input changes only when there is work to do

If a view only displays the input value, read it during `render()`, as in the example above. The read registers the window's dependency on the input entity. When the input state notifies GPUI of a change, GPUI schedules a redraw of that window. An `InputEvent::Change` subscription whose only purpose is to call `cx.notify()` is redundant in that case.

Subscribe to `InputEvent::Change` when the view needs to do explicit work on edits, such as validating or saving the value. If the handler updates the view's own state and that update requires a redraw, call `cx.notify()` for that state change.

## Compose views and extract sub-divs

Give substantial parts of a screen their own rendered entities. In the GPUI sample, `RootView` keeps the window layout and owns the route state. `HeaderView` uses the same route handle to highlight the active tab and navigate. `HomeView` owns its input state. The root creates both views in its constructor and retains Home even when Settings is displayed, so returning to Home preserves the input.

For smaller pieces that do not need their own state or lifecycle, return `impl IntoElement` from private factories in a separate inherent `impl` labeled `/// Sub Divs` after `impl Render`. Name each factory `div_...` and take `&self` even when it does not read view fields. For example, use `div_input(&self)` for a factory that reads view state and `div_text(&self, greeting: String)` for one that only needs a display value. Call both through `self` so the render chain reads consistently. Keep each factory's own layout, style, content, and behavior markers. This lets `render()` show how the page fits together without putting each child's element chain inline.

### Group state and subview fields

- Use `// -- States` for state entity handles, whether the view creates them or receives them from a parent. For example, `HomeView` creates its `Entity<InputState>`, while `HeaderView` receives a shared `Entity<RouteState>`.

- Use `// -- Subviews` for retained child view entities. When both groups are present, put state first and separate the groups with a blank line. Omit markers for empty groups.

- When a constructor initializes both groups, mirror the same markers above the initialization blocks. The sample's `RootView::new` creates route state first, then creates the header and Home views. A constructor that only stores a passed-in handle or initializes one group does not need to repeat the field marker.
