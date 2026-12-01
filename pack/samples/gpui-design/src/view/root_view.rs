use super::header_view::HeaderView;
use super::home_view::HomeView;
use super::setting_view::SettingView;
use crate::support::color::oklch;
use crate::win::{Route, RouteState};
use gpui::{AppContext, Context, Entity, IntoElement, ParentElement, Render, Styled, Window, div, px};

const BORDER_WIDTH: f32 = 2.;
pub const INNER_RADIUS: f32 = 12.;

pub struct RootView {
	// -- States
	route: Entity<RouteState>,

	// -- Subviews
	header: Entity<HeaderView>,
	home: Entity<HomeView>,
	settings: Entity<SettingView>,
}

/// Constructor
impl RootView {
	pub fn new(win: &mut Window, cx: &mut Context<Self>) -> Self {
		// -- States
		let route = cx.new(|_| RouteState::default());

		// -- Subviews
		let header = cx.new(|_| HeaderView::new(route.clone()));
		let home = cx.new(|cx| HomeView::new(win, cx));
		let settings = cx.new(|cx| SettingView::new(win, cx));
		Self { header, home, settings, route }
	}
}

/// Rendering
impl Render for RootView {
	fn render(&mut self, _win: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
		let route = self.route.read(cx).route();

		// -- Render
		div()
			// -- Layout
			.size_full()
			.flex()
			.flex_col()
			.px(px(BORDER_WIDTH))
			.pb(px(BORDER_WIDTH))
			// -- Style
			.bg(oklch(0.13, 0., 0.)) // border color
			.text_color(oklch(0.95, 0.015, 200.))
			.rounded(px(INNER_RADIUS + BORDER_WIDTH))
			.text_xl()
			// -- Content
			.child(self.header.clone())
			.child(match route {
				Route::Home => self.home.clone().into_any_element(),
				Route::Settings => div()
					// -- Layout
					.flex_1()
					.flex()
					// -- Style
					.bg(oklch(0.22, 0.025, 255.))
					.rounded_b(px(INNER_RADIUS))
					// -- Content
					.child(self.settings.clone())
					.into_any_element(),
			})
	}
}
