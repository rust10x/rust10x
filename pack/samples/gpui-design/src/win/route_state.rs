use gpui::Context;

#[derive(Default)]
pub struct RouteState {
	route: Route,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Route {
	#[default]
	Home,
	Settings,
}

/// Routing
impl RouteState {
	pub fn route(&self) -> Route {
		self.route
	}

	pub fn go(&mut self, route: Route, cx: &mut Context<Self>) {
		if self.route != route {
			self.route = route;
			cx.notify();
		}
	}
}
