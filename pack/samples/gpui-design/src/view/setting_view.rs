use crate::global::ThemeState;
use gpui::{AppContext, Context, Div, Entity, IntoElement, ParentElement, Rems, Render, Styled, Subscription, Window, div, rems};
use gpui_component::button::Button;
use gpui_component::input::{Input, InputEvent, InputState};

const SETTINGS_FORM_MAX_WIDTH: Rems = rems(12.);
const PROPERTY_LABEL_WIDTH: Rems = rems(4.);
const PROPERTY_COLUMN_GAP: Rems = rems(0.25);

pub struct SettingView {
	// -- States
	zoom_input: Entity<InputState>,
	_subs: Vec<Subscription>,
}

/// Constructor
impl SettingView {
	pub fn new(win: &mut Window, cx: &mut Context<Self>) -> Self {
		let level = cx.global::<ThemeState>().zoom_level();
		let zoom_input = cx.new(|cx| InputState::new(win, cx).default_value(level.to_string()));
		let input_sub = cx.subscribe_in(&zoom_input, win, |this, input, event, win, cx| {
			if let InputEvent::PressEnter { .. } = event {
				match input.read(cx).value().trim().parse::<i32>() {
					Ok(level) => ThemeState::apply_zoom(cx, |theme| theme.set_zoom_level(level)),
					Err(_) => this.sync_zoom_input(win, cx),
				}
			}
		});
		let zoom_sub = cx.observe_global_in::<ThemeState>(win, Self::sync_zoom_input);

		Self {
			zoom_input,
			_subs: vec![input_sub, zoom_sub],
		}
	}
}

/// Rendering
impl Render for SettingView {
	fn render(&mut self, _win: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
		div()
			// -- Layout
			.w_full()
			.max_w(SETTINGS_FORM_MAX_WIDTH)
			.flex()
			.flex_col()
			.items_start()
			.gap_1()
			.p_2()
			// -- Content
			.child(
				self.div_property_row()
					// -- Layout
					.items_center()
					// -- Content
					.child(
						div()
							// -- Layout
							.w(PROPERTY_LABEL_WIDTH)
							.flex_shrink_0()
							// -- Style
							.text_right()
							.whitespace_nowrap()
							// -- Content
							.child("Zoom:"),
					)
					.child(Button::new("zoom-out").label("-").on_click(|_, _win, app| {
						ThemeState::apply_zoom(app, ThemeState::zoom_out);
					}))
					.child(
						div()
							// -- Layout
							.w_8()
							// -- Content
							.child(Input::new(&self.zoom_input)),
					)
					.child(Button::new("zoom-in").label("+").on_click(|_, _win, app| {
						ThemeState::apply_zoom(app, ThemeState::zoom_in);
					}))
			)
			.child(
				self.div_property_row()
					// -- Layout
					.items_center()
					// -- Content
					.child(
						div()
							// -- Layout
							.w(PROPERTY_LABEL_WIDTH)
							.flex_shrink_0(),
					)
					.child(Button::new("zoom-reset").label("Reset").on_click(|_, _win, app| {
						ThemeState::apply_zoom(app, ThemeState::zoom_reset);
					})),
			)
	}
}

/// Sub Divs
impl SettingView {
	fn div_property_row(&self) -> Div {
		div()
			// -- Layout
			.w_full()
			.flex()
			.gap(PROPERTY_COLUMN_GAP)
	}
}

/// Keep the zoom field in sync with the shared setting.
impl SettingView {
	fn sync_zoom_input(&mut self, win: &mut Window, cx: &mut Context<Self>) {
		let value = cx.global::<ThemeState>().zoom_level().to_string();
		if self.zoom_input.read(cx).value().as_ref() != value.as_str() {
			self.zoom_input.update(cx, |input, cx| input.set_value(value, win, cx));
		}
	}
}
