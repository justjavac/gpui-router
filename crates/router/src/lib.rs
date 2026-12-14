//! A router for GPUI applications, providing declarative routing capabilities.

mod hooks;
mod layout;
mod matcher;
mod nav_link;
mod outlet;
mod redirect;
mod route;
#[cfg(test)]
mod router_tests;
mod routes;
mod search;
mod state;

pub use gpui_router_macros::*;
pub use hooks::*;
pub use layout::*;
pub use nav_link::*;
pub use outlet::*;
pub use redirect::*;
pub use route::*;
pub use routes::*;
pub use search::*;
pub use state::*;
pub(crate) use state::{normalize_pathname, normalize_shared_pathname};

/// Implementation details referenced by `gpui-router-macros` output.
///
/// GPUI is re-exported here so derive macros do not require
/// applications to depend on a crate literally named `gpui`.
#[doc(hidden)]
pub mod __private {
  pub use ::gpui;
}

/// Initializes the router system within a GPUI application context.
///
/// Call this once per `App`, before any window opens or any `use_*` hook or
/// `Routes` element runs — typically right after `App::new()` and before the
/// first `open_window`. Panics if called twice on the same context.
///
/// ```ignore
/// // Called with the `App` being set up, before any window opens.
/// gpui_router::init(cx);
/// ```
pub fn init(cx: &mut gpui::App) {
  RouterState::init(cx);
}

/// Everything an application normally imports at once:
///
/// ```ignore
/// use gpui_router::prelude::*;
/// ```
pub mod prelude {
  pub use crate::{
    IntoLayout, Layout, Link, Location, Match, NavLink, NavigationType, Navigator, Outlet, Redirect, Relative, Route,
    RouterState, Routes, SearchParams, SearchParamsSetter, init, link, nav_link, outlet, route, use_location,
    use_match, use_matches, use_navigate, use_navigation_type, use_params, use_pattern, use_search_params,
    use_set_search_params,
  };
}

#[cfg(test)]
mod prelude_tests {
  use crate::prelude::*;

  #[test]
  fn test_prelude_exports_the_common_surface() {
    let routes = Routes::new().child(Route::new().path("about").element(|_, _| Outlet::new()));
    let _link = Link::new().to("about").relative(Relative::Route);
    let _nav_link = NavLink::new().to("/about").end(true);
    let _redirect = Redirect::to("/about").replace(true);
    let _params = SearchParams::default().set("q", "1");
    let _outlet = Outlet::new();
    let _navigation_type = NavigationType::Pop;

    assert_eq!(routes.routes().len(), 1);
    assert_eq!(Location::default().pathname, "/");
  }
}
