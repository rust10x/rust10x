use super::root_view::INNER_RADIUS;
use crate::support::color::oklch;
use gpui::{
	AppContext, Context, Entity, InteractiveElement, IntoElement, ParentElement, Render, StatefulInteractiveElement,
	Styled, Window, div, px, rems,
};
use gpui_component::input::{Input, InputState};

const HOME_INSET_Y: f32 = 6.;

pub struct HomeView {
	// -- States
	name_input: Entity<InputState>,
}

/// Constructor
impl HomeView {
	pub fn new(win: &mut Window, cx: &mut Context<Self>) -> Self {
		let name_input = cx.new(|cx| InputState::new(win, cx).placeholder("Type your name"));
		Self { name_input }
	}
}

/// Rendering
impl Render for HomeView {
	fn render(&mut self, _win: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
		// -- Compute Text to Display
		let name = self.name_input.read(cx).value();
		let greeting = if name.is_empty() {
			"Hello from RootView".to_owned()
		} else {
			format!("Hello {name}")
		};

		div()
			// -- Identity
			.id("home-content")
			// -- Layout
			.flex_1()
			.min_h(px(0.))
			.flex()
			.flex_col()
			.items_center()
			.px_4()
			.overflow_y_scroll()
			// -- Style
			.bg(oklch(0.22, 0.025, 255.))
			.rounded_b(px(INNER_RADIUS))
			// -- Content
			.child(self.div_home_spacer())
			.child(self.div_input())
			.child(self.div_text(greeting))
			.child(self.div_home_spacer())
	}
}

/// Sub Divs
impl HomeView {
	fn div_input(&self) -> impl IntoElement {
		div()
			// -- Layout
			.flex_none()
			.w_full()
			.max_w(rems(8.75))
			// -- Content
			.child(Input::new(&self.name_input))
			// -- Behavior
			// click outside → drop focus
			.on_mouse_down_out(|_evt, win, app| win.blur(app))
	}

	fn div_text(&self, greeting: String) -> impl IntoElement {
		div()
			// -- Layout
			.flex_none()
			.w_full()
			.mt_3()
			// -- Style
			.text_center()
			// -- Content
			.child(greeting)
	}
}

/// Home layout
impl HomeView {
	fn div_home_spacer(&self) -> impl IntoElement {
		div()
			// -- Layout
			.flex_1()
			.min_h(px(HOME_INSET_Y))
	}
}
