# GPUI View and Component Best Practices

Use this guide for application view and component patterns: initializing state, reading it during rendering, and managing subscriptions. The examples use `gpui-component` to illustrate these patterns.

## Initialize window-dependent state before rendering

Create component entities that need a `Window`, such as `InputState`, in the owning view's `new(window, cx)` constructor. Call the constructor from `app.open_window`, where both the window and the application context are available. Store required state as `Entity<InputState>` rather than using `Option` just because `Default` cannot initialize it.

Keep `render()` focused on reading state and describing the UI. Initializing entities or registering subscriptions in `render()` couples setup to redraws and can repeat that setup if the lazy state is reset.

View file: `src/view/root_view.rs`

```rust
use gpui::{AppContext, Context, Entity, IntoElement, ParentElement, Render, Window, div};
use gpui_component::input::{Input, InputState};

pub struct RootView {
	name_input: Entity<InputState>,
}

impl RootView {
	pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
		let name_input = cx.new(|cx| InputState::new(window, cx).placeholder("Type your name"));
		Self { name_input }
	}
}

impl Render for RootView {
	fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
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
let result = app.open_window(options, |window, app| {
	app.new(|cx| RootView::new(window, cx))
});
```

The input example above uses `gpui-component`, so its window needs the initialization and root wrapper shown in [gpui-component Best Practices](gpui-component.md#wrap-the-application-view-only-when-using-gpui-component). In either case, handle `result` as described in [GPUI Best Practices](gpui-overall.md#structure-app-startup-and-window-lifecycle).

## Scope subscriptions to the owning view

When a view needs to react to an event, register the subscription in its constructor and retain the returned `Subscription` on the view. Use a field such as `_input_subscription: Subscription` for one handle or `_subs: Vec<Subscription>` for several. Dropping the handle cancels the subscription, so storing it on the view makes the intended lifetime explicit. Avoid `.detach()` for subscriptions that should end with the view.

## Subscribe to input changes only when there is work to do

If a view only displays the input value, read it during `render()`, as in the example above. The read registers the window's dependency on the input entity. When the input state notifies GPUI of a change, GPUI schedules a redraw of that window. An `InputEvent::Change` subscription whose only purpose is to call `cx.notify()` is redundant in that case.

Subscribe to `InputEvent::Change` when the view needs to do explicit work on edits, such as validating or saving the value. If the handler updates the view's own state and that update requires a redraw, call `cx.notify()` for that state change.
