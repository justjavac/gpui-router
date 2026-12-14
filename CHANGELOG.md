# Changelog

All notable changes to this project are documented in this file. The format
follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and the
project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.8.1] - 2026-12-14

### Changed

- Drop the declared `rust-version` to match GPUI 0.3, which declares none. Rust 1.100 remains the de-facto minimum because `gpui-macros` expands `str::trim_prefix`, stabilized in 1.100.
- Upgrade dependencies: `matchit` 0.9, `syn` 3, `hashbrown` 0.17, `smallvec` 1.16, `quote` 1.0.47 and `proc-macro2` 1.0.107.

## [0.8.0] - 2026-12-14

### Breaking

- Upgrade to `gpui` 0.3 and remove the `gpui-pre` dependency and the `gpui` /
  `gpui-pre` backend-selection features. GPUI is now an unconditional dependency.
- Raise the minimum supported Rust version to 1.100 for stable APIs used by
  GPUI 0.3's dependencies.
- Remove `macos-blade` and `runtime_shaders`, which GPUI 0.3 no longer exposes.
  Forward `screen-capture` to GPUI's feature of the same name.
- Start examples with `gpui_platform::application()` and use asynchronous
  window creation, as required by GPUI 0.3.
- Remove the `gpui-kit-compat` test harness and its CI workflow, which depended
  on the retired `gpui-pre` backend.

### Fixed

- A `Redirect` navigated while its window was being laid out, where
  `Window::refresh` cannot schedule a frame. The redirected route only appeared
  on the next unrelated repaint; redirects now defer the refresh until the
  update finishes ([#41]).

## [0.7.0] - 2026-10-19

### Breaking

- `use_navigate(window, cx)` and `use_set_search_params(window, cx)` take the
  window they navigate in, so they can refresh it after changing the location
  ([#41]). Event handlers no longer call `window.refresh()` by hand; async
  tasks update the window first (see the "Async navigation" section in the
  README).
- `RouterState` is no longer an application-wide singleton. The router now keeps
  one state per window, created lazily the first time a `Routes` tree renders in
  that window, so two windows can show different routes ([#40]). The read hooks
  keep their signatures: they resolve against the window that is rendering,
  which `Routes` binds while it lays out.

### Fixed

- Two windows shared one `location`, `history` and match chain, so navigating in
  one window moved the other. State is now per window ([#40]).
- A `Routes` tree nested inside another tree's element (e.g. the settings
  router in `sub_router.rs`) overwrote the outer tree's `matches`, `params` and
  `matched_pattern`, so the outer tree's breadcrumbs read the inner tree's
  chain. Each tree now renders in its own frame, which is saved when the tree
  enters and restored when it leaves ([#40]).
- Navigation changed the location without scheduling a repaint, so a click
  handler had to remember `window.refresh()` to see the new route. The navigator
  now refreshes the window it was created from ([#41]).

## [0.6.0] - 2026-10-07

### Fixed

- A route with children and neither an element nor a layout rendered nothing. It now renders the matched child directly, which is React Router's pathless layout route.
- A relative `to` inside a layout route resolved against the deepest match instead of the route that rendered it, so a `NavLink::new().to("security")` in a `/settings` layout went to `/settings/profile/security` while a child route was on screen. `Link`, `NavLink` and `Redirect` now resolve against the route that produced them, like React Router's `relative="route"` ([#35], [#36]).
- React Router's optional segment syntax (`docs/:page?`, and the matcher spelling `docs/{page?}`) compiled to a parameter named `page?`, which matched `/docs/intro` but never `/docs`. Unsupported optional segments now panic with the route path instead ([#37], [#38]).
- A `Redirect` compared its `to` string against the current location literally, so a relative target (e.g. `Redirect::to("profile")` inside `/settings`) looked different from the resolved path every render and navigated again. The guard now compares the resolved target, so a redirect that lands on its own destination renders stably ([#46]).
- Pathnames with consecutive slashes (`/about//team`) normalized to a path with a single separator instead of being stored verbatim and matching nothing ([#48]).
- Route builder conflicts (`path` + `index`, or `element` + `layout` on one route) only panicked in debug builds; they now panic identically in every build instead of silently choosing one ([#47]).

### Added

- `use_navigation_type(cx)` returns `NavigationType::{Pop, Push, Replace}` for the current entry, like React Router's `useNavigationType`: the initial location, `back` and `forward` are `Pop`, `Navigator::push` is `Push`, and `Navigator::replace` is `Replace` ([#44], [#45]).
- `Link::replace(true)` and `NavLink::replace(true)`, React Router's `replace` prop: the click replaces the current history entry instead of adding one ([#39], [#43]).
- `location.state`: `Navigator::state`, `Link::state`, `NavLink::state` and `Redirect::state` attach string pairs to a navigation, and `use_location(cx).state` reads them, including after `back` and `forward`. It is a sorted map rather than a `HashMap`, because that keeps the `Ord`/`PartialOrd` implementations `Location` already had.
- `gpui_router::prelude`, which exports the router types, hooks and `init` in one import (`use gpui_router::prelude::*;`).
- Relative targets, like React Router: `Link::new().to("about")` inside a route resolves against that route, `to=".."` climbs one route, and `Link::relative(Relative::Path)` (also on `NavLink` and `Navigator`) resolves against the current pathname instead. `Redirect` and `use_match` follow the same rule.
- `Redirect`, React Router's `<Navigate>`: `Redirect::to("/login")` navigates while it renders, and `.replace(true)` replaces the current history entry. A redirect whose target is already current does nothing, so a re-render cannot navigate twice.
- A location now carries `search` (the `?…` part), `hash` (the `#…` part) and `key`, like React Router's `location`, and navigating to `"/search?q=rust#results"` keeps those parts instead of treating them as a pathname. `use_search_params(cx)` reads the query string as key/value pairs, and `use_set_search_params(cx)` navigates with new ones (`push` or `replace`).
- `use_matches(cx)` returns the matched routes from the root to the leaf, with each route's pattern and concrete pathname, which is what breadcrumbs are built from in React Router. `use_match(cx, "users/:id")` answers whether a pattern matches the current location.
- `use_navigate(cx)` returns a `Navigator`: `push` is `navigate(to)`, `replace` is `navigate(to, { replace: true })`, and `back` / `forward` are `navigate(-1)` / `navigate(1)`. The router keeps a history of the last 100 locations.
- `Link`, React Router's plain navigation element, next to `NavLink`. `NavLink` gained `case_sensitive(false)`, matching React Router's `caseSensitive` default: the active check ignores case unless an application asks for exact matching.
- Paths accept React Router's syntax: `users/:id` for a dynamic segment and `*` for a splat (also exposed as `params["*"]`). The `{id}` / `{*splat}` spellings keep working.
- `use_pattern(cx)` returns the route pattern that matched the current location, for example `/users/:id` while the pathname is `/users/42`.
- `NavLink::element_id(...)` sets the id of the clickable element, which otherwise defaults to the target path.

### Removed

- `PathMatch` and `RouterState::path_match` were public but never populated: `path_match` was only ever set to `None`. `RouterState::matched_pattern` and `use_pattern` replace them. This is a breaking change, so the next release is 0.6.0.
- `Router` and `router()` did nothing but render their children in a `div`; the entry point is `Routes`, so the no-op wrapper is gone.

## [0.5.0] - 2026-09-24

### Added

- Nested routes written as `Route::element(...)` plus `.children(...)` now render the matched child into the first `Outlet` created by that element ([#12], [#9]).

### Changed

- A target that does not start with `/` is now relative, as it is in React Router: `to("about")` used to mean `/about` and now means the route's own child. Absolute targets are unaffected, and an event handler falls back to the deepest matched route, since no element is rendering at that point.
- `Location` gained the `search`, `hash` and `key` fields, so a literal `Location { pathname }` no longer compiles; `Location::default()` and the navigation APIs are unaffected. `RouterState` gained `search_params` next to the raw `location.search`.
- `use_navigate(cx)` returns a `Navigator` instead of a `FnMut(SharedString)` closure: `navigate("/about".into())` becomes `navigate.push("/about")`. `RouterState` gained the `history` and `history_index` fields; `with_path` replaces the current history entry.
- A missing `init(cx)` panics in every build, not only in debug builds, and the message names the call to add. Duplicate route paths and invalid patterns panic with the route path instead of a bare matcher error.
- A splat route also matches its parent path, like React Router's `*`: `path("*")` covers `/`, and `files/*` covers `/files` with an empty `params["*"]`. An index or static route still wins that path.
- Element routes also match their own path, so a parent renders with an empty outlet when no child matches; an index route still owns the parent path.

### Removed

- The debug panic that 0.4.1 added for `element(...)` plus `children(...)`.

## [0.4.1] - 2026-09-23

### Added

- Debug builds panic when a route with an element is given children, instead of silently rendering nothing ([#11], [#9]).

## [0.4.0] - 2026-09-23

### Added

- Backend selection through features: `gpui` (default, crates.io 0.2.x) and `gpui-pre` (the GPUI line behind `gpui-kit`) ([#7], [#8]).
- `gpui-kit-compat`, an unpublished workspace member that consumes the router the way a `gpui-kit` application does, plus a CI workflow that runs the `gpui-pre` backend on Ubuntu, macOS and Windows.

### Changed

- `#[derive(IntoLayout)]` expands through `gpui_router::__private::gpui`, so applications no longer need a dependency named `gpui`.
- `Route::render` calls `RenderOnce::render` explicitly, which newer GPUI releases require.

### Fixed

- The bundled examples declare `required-features = ["gpui"]` so they build on the default backend only.

[#7]: https://github.com/justjavac/gpui-router/pull/7
[#8]: https://github.com/justjavac/gpui-router/pull/8
[#9]: https://github.com/justjavac/gpui-router/issues/9
[#11]: https://github.com/justjavac/gpui-router/pull/11
[#12]: https://github.com/justjavac/gpui-router/pull/12
[#35]: https://github.com/justjavac/gpui-router/issues/35
[#36]: https://github.com/justjavac/gpui-router/pull/36
[#37]: https://github.com/justjavac/gpui-router/issues/37
[#38]: https://github.com/justjavac/gpui-router/pull/38
[#39]: https://github.com/justjavac/gpui-router/issues/39
[#43]: https://github.com/justjavac/gpui-router/pull/43
[#44]: https://github.com/justjavac/gpui-router/issues/44
[#45]: https://github.com/justjavac/gpui-router/pull/45
[#46]: https://github.com/justjavac/gpui-router/pull/46
[#47]: https://github.com/justjavac/gpui-router/pull/47
[#48]: https://github.com/justjavac/gpui-router/pull/48

[Unreleased]: https://github.com/justjavac/gpui-router/compare/v0.8.1...HEAD
[0.8.1]: https://github.com/justjavac/gpui-router/compare/v0.8.0...v0.8.1
[0.8.0]: https://github.com/justjavac/gpui-router/compare/v0.7.0...v0.8.0
[0.7.0]: https://github.com/justjavac/gpui-router/compare/v0.6.0...v0.7.0
[0.6.0]: https://github.com/justjavac/gpui-router/compare/v0.5.0...v0.6.0
[0.5.0]: https://github.com/justjavac/gpui-router/compare/v0.4.1...v0.5.0
[0.4.1]: https://github.com/justjavac/gpui-router/compare/v0.4.0...v0.4.1
[0.4.0]: https://github.com/justjavac/gpui-router/compare/v0.3.0...v0.4.0
