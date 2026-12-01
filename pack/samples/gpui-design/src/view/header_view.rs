use crate::app::TITLEBAR_H;
use crate::support::color::oklch;
use crate::win::{Route, RouteState};
use gpui::{
	Context, Entity, InteractiveElement, IntoElement, MouseButton, ParentElement, Render, StatefulInteractiveElement,
	Styled, Window, div, px, rems,
};

const TRAFFIC_LIGHTS_W: f32 = 78.;
const TITLEBAR_INSET_Y: f32 = 6.;

pub struct HeaderView {
	// -- States
	route: Entity<RouteState>,
}

/// Constructor
impl HeaderView {
	pub fn new(route: Entity<RouteState>) -> Self {
		Self { route }
	}
}

/// Rendering
impl Render for HeaderView {
	fn render(&mut self, _win: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
		let route = self.route.read(cx).route();

		div()
			// -- Layout
			.min_h(px(TITLEBAR_H))
			.w_full()
			.flex_none()
			.flex()
			.items_center()
			// -- Content
			.child(self.div_titlebar_drag_area(TRAFFIC_LIGHTS_W))
			.child(
				div()
					// -- Layout
					.flex_none()
					.flex()
					.items_center()
					.gap(px(6.))
					.px(px(8.))
					.py(px(TITLEBAR_INSET_Y))
					// -- Content
					.child(self.div_route_tab("home", "Home", Route::Home, route))
					.child(self.div_route_tab("settings", "Settings", Route::Settings, route)),
			)
			.child(self.div_titlebar_drag_area(0.))
	}
}

/// Navigation controls
impl HeaderView {
	fn div_titlebar_drag_area(&self, min_width: f32) -> impl IntoElement {
		div()
			// -- Layout
			.flex_1()
			.self_stretch()
			.min_w(px(min_width))
			// -- Behavior
			.on_mouse_down(MouseButton::Left, |_evt, win, _app| win.start_window_move())
	}

	fn div_route_tab(&self, id: &'static str, label: &'static str, target: Route, current: Route) -> impl IntoElement {
		let route = self.route.clone();
		let background = if target == current {
			oklch(0.40, 0.065, 255.)
		} else {
			oklch(0.22, 0.012, 255.)
		};

		div()
			// -- Identity
			.id(id)
			// -- Layout
			.px(px(10.))
			.py(px(4.))
			.flex()
			.items_center()
			.justify_center()
			// -- Style
			.bg(background)
			.rounded(px(6.))
			.text_size(rems(0.4375))
			.line_height(rems(0.5625))
			.cursor_pointer()
			// -- Content
			.child(label)
			// -- Behavior
			.on_click(move |_evt, _win, app| {
				route.update(app, |state, cx| state.go(target, cx));
			})
	}
}
