# gpui-router

[![ci](https://github.com/justjavac/gpui-router/actions/workflows/build.yml/badge.svg)](https://github.com/justjavac/gpui-router/actions/workflows/build.yml)
[![Crate](https://img.shields.io/crates/v/gpui-router.svg)](https://crates.io/crates/gpui-router)
[![Crates.io Total Downloads](https://img.shields.io/crates/d/gpui-router)](https://crates.io/crates/gpui-router)
[![Documentation](https://docs.rs/gpui-router/badge.svg)](https://docs.rs/gpui-router)
![License](https://img.shields.io/crates/l/gpui-router.svg)

A router for [GPUI](https://www.gpui.rs/) App, inspired by React-Router.

## Features

- Nested Routes
- Index Routes
- Dynamic Segments
- Wildcard Routes
- Navigation Links

## Coming from React Router?

The API follows React Router, so most of the knowledge transfers directly:

| React Router | `gpui-router` |
| --- | --- |
| `<Routes>` / `createBrowserRouter` | `Routes::new().children(vec![...])` |
| `<Route path element index>` | `Route::new().path("users/:id").element(\|_, _\| ...)`, `.index()` |
| `<Outlet />` | `Outlet::new()` |
| `path="users/:id"` | the same, and `{id}` also works |
| `path="*"` | the same, and it matches `/` like React Router |
| `to="about"`, `to="../sibling"` | the same, resolved against the route that renders the link (`relative="path"` is available as `Relative::Path`) |
| `<Link to>` | `Link::new().to(...)` |
| `<Link to replace />` | `Link::new().to(...).replace(true)` |
| `<NavLink to>` | `NavLink::new().to(...).active(...).end(...)` |
| `useParams()`, `useLocation()` | `use_params(cx)`, `use_location(cx)` |
| `useMatches()`, `useMatch(pattern)` | `use_matches(cx)`, `use_match(cx, "users/:id")` |
| `useNavigate()` | `use_navigate(window, cx)`, a `Navigator` with `push` / `replace` / `back` / `forward` |
| `useNavigationType()` | `use_navigation_type(cx)`, a `NavigationType` |
| `navigate(-1)`, `navigate(1)` | `nav.back()`, `nav.forward()` |
| `useSearchParams()` | `use_search_params(cx)` to read, `use_set_search_params(window, cx)` to write |
| `navigate(to, { state })`, `location.state` | `nav.state([("returnTo", "/x")]).push(to)` and `use_location(cx).state` |
| `<Navigate to replace />` | `Redirect::to("/login").replace(true)` |
| `loader`, `action`, `errorElement` | not planned yet; the plan covers a design pass first |

`docs/react-router-alignment.md` keeps the full register of what is aligned,
what is adapted to Rust and GPUI, and what is still open (`<Link replace>`,
`useNavigationType`, `useBlocker`, and the data APIs).

Two deliberate differences: `Route::layout(...)` plus `#[derive(IntoLayout)]` has
no React Router equivalent (it is an optional, explicit alternative to an
element with an `Outlet`), and GPUI has no context lookup, so `useOutletContext`
becomes passing an entity instead.

## GPUI versions

`gpui-router` requires GPUI 0.3 and Rust 1.100 or newer. The `gpui-pre` dependency and backend-selection
features have been removed; applications use `gpui` directly:

```toml
gpui = "0.3"
gpui_platform = { version = "0.3", features = ["font-kit", "wayland", "x11", "runtime_shaders"] }
gpui-router = "0.8"
```

The `font-kit`, `wayland`, `x11`, `screen-capture`, `inspector`, `leak-detection`
and `test-support` features forward directly to GPUI. `macos-blade` and
`runtime_shaders` have been removed because GPUI 0.3 no longer exposes them.

Derive macros expand through `gpui_router::__private::gpui`, so applications
using a re-export of GPUI do not need a dependency literally named `gpui`.
All GPUI types in the application must come from the same `gpui` 0.3 release.

Native applications start with `gpui_platform::application()` and open windows
asynchronously. The examples enable `runtime_shaders` on `gpui_platform` so
macOS builds do not require the Xcode Metal compiler.

The dev-dependency enables GPUI's `test-support` feature, so the full router
test suite runs with either default features or `--no-default-features`:

```sh
cargo test
cargo test --no-default-features
```

## Usage

```rust
use gpui::prelude::*;
use gpui::{App, Context, Window, WindowOptions, div};
use gpui_platform::application;
use gpui_router::prelude::*;

struct HelloWorld {}

impl Render for HelloWorld {
  fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
    div()
      .child(
        div()
          .child(NavLink::new().to("/").child(div().child("Home")))
          .child(NavLink::new().to("/about").child(div().child("About")))
          .child(NavLink::new().to("/dashboard").child(div().child("Dashboard")))
          .child(NavLink::new().to("/nothing-here").child(div().child("Not Match"))),
      )
      .child(
        Routes::new()
          .basename("/")
          .child(Route::new().index().element(|_, _| home()))
          .child(Route::new().path("about").element(|_, _| about()))
          .child(Route::new().path("dashboard").element(|_, _| dashboard()))
          .child(Route::new().path("{*not_match}").element(|_, _| not_match())),
      )
  }
}

fn home() -> impl IntoElement {
  div().child("Home")
}

fn about() -> impl IntoElement {
  div().child("About")
}

fn dashboard() -> impl IntoElement {
  div().child("Dashboard")
}

fn not_match() -> impl IntoElement {
  div()
    .child(div().child("Nothing to see here!"))
    .child(NavLink::new().to("/").child(div().child("Go to the home page")))
}

fn main() {
  application().run(|cx: &mut App| {
    init(cx);
    cx.activate(true);
    cx.open_window(WindowOptions::default(), |_, cx| cx.new(|_cx| HelloWorld {}))
      .detach_and_log_err(cx);
  });
}
```

**Note:** The `element()` method now accepts a closure that returns an `IntoElement`. This allows for lazy evaluation of route elements - they are only rendered when the route matches, improving performance when you have many routes.

**Note:** Router state is per window. Each window that renders a `Routes` tree
gets its own state, created lazily the first time the tree renders, so two
windows can show different routes without fighting over a single application-wide
state. A window should render one top-level `Routes` tree: nested trees (an
`Outlet` that renders another `Routes`) are isolated by their own render frame,
but two sibling trees in the same window share that window's `location`, and the
last tree to render wins the match chain. Call `gpui_router::init` once during
startup to register the state map; rendering without that call panics with the
line to add, instead of silently rendering the wrong thing.

### Reading the location

Hooks read the router state of the window whose `Routes` tree is currently being
laid out:

| Hook | Returns |
| --- | --- |
| `use_location(cx)` | the current `Location`: normalized `pathname`, `search`, `hash`, `key` and `state` |
| `use_pattern(cx)` | the route pattern that matched, for example `/users/:id` |
| `use_params(cx)` | the dynamic parameters of the current match |
| `use_matches(cx)` | the matched routes from the root to the leaf, for breadcrumbs |
| `use_match(cx, pattern)` | whether the `pathname` matches the current location; query strings are not part of the match |
| `use_search_params(cx)` | the query string, parsed into key/value pairs |
| `use_set_search_params(window, cx)` | a setter that navigates with new query parameters |
| `use_navigate(window, cx)` | a `Navigator` with `push`, `replace`, `back` and `forward` |
| `use_navigation_type(cx)` | how the current location was reached: `NavigationType::{Pop, Push, Replace}` |

```rust
use gpui_router::{use_params, use_pattern};

fn user_page(cx: &App) -> impl IntoElement {
  let id = use_params(cx).get("id").cloned().unwrap_or_default();
  let pattern = use_pattern(cx).cloned();

  div().child(format!("{id} matched {pattern:?}"))
}
```

The hooks read a snapshot of the router state: it is refreshed while the
`Routes` tree renders, so values seen in an event handler that navigates are
from the previous frame until the next one renders. `use_navigate` and
`use_set_search_params` take the `window` they navigate in so they can refresh
it themselves, which is why a click handler no longer needs to call
`window.refresh()` by hand.

The read hooks do not take a `Window`. In a single-window app they also work from
event handlers, where they see the last rendered frame. In a multi-window app,
call them inside the routed subtree: an event handler in one window can read the
state of whichever window rendered a `Routes` tree last. Window-aware read hooks
are planned for 0.8.

### Async navigation

An event handler has the `&mut Window` the interaction happened in, but an
async task does not. Navigate from a task by updating the window first, for
example with the handle an `open_window` call returned:

```rust
window_handle.update(cx, |_, window, cx| use_navigate(window, cx).push("/about"));
```

or, when only the location matters and a repaint of every window is acceptable,
fall back to `App::refresh_windows()` after updating the router state directly.
The router deliberately does not refresh windows implicitly for async
navigation, because it cannot know which window a cross-window navigation
belongs to.

### Nested routes

Paths use React Router's syntax: `users/:id` for a dynamic segment and `*` for
a splat. The `{id}` and `{*splat}` spellings of the matcher keep working, so
existing routes do not have to change. A splat also matches its parent path,
the way React Router's `*` does: `path("*")` covers `/` and `files/*` covers
`/files` with an empty `params["*"]`, while a real route such as an index route
still wins that path. Optional segments (`docs/:page?`) are not supported yet:
they panic with the route path instead of compiling to a parameter that would
silently never match `/docs`; use an index route plus a route with the segment.

Give a route children and render an `Outlet` where the matched child should
appear:

```rust
use gpui_router::{NavLink, Outlet, Route, Routes};

Routes::new().child(
  Route::new()
    .path("/")
    .element(|_, _| layout())
    .children(vec![
      Route::new().index().element(|_, _| home()),
      Route::new().path("dashboard").element(|_, _| dashboard()),
      Route::new().path("{*not_match}").element(|_, _| not_match()),
    ]),
)

fn layout() -> impl IntoElement {
  div()
    .child(NavLink::new().to("/").child(div().child("Home")))
    .child(NavLink::new().to("/dashboard").child(div().child("Dashboard")))
    .child(Outlet::new())
}
```

An outlet picks up the matched child while the route's element is built, so it
has to be created inside that element closure. Nesting deeper works the same
way: give a child route its own `.element(...)` plus children. Only the first
outlet of an element receives the child, and an element that never creates one
renders no child content.

This is the React Router shape, and the recommended one. When the shared chrome
needs its own type and state, an optional alternative is to implement `Layout`
and pass it with `Route::layout(...)`; `#[derive(IntoLayout)]` wires the outlet
of a struct that has an `outlet` field. See
[examples/nested_router.rs](./crates/router/examples/nested_router.rs) for a
complete two-level example of that style.

### Using with gpui-kit

[gpui-kit](https://crates.io/crates/gpui-kit) re-exports GPUI together with its component, asset, and base layers, so an application only needs `gpui-kit` and `gpui-router`:

```toml
[dependencies]
gpui-kit = "1"
gpui-router = "0.8"
```

Call `gpui_kit::init(cx)` before `gpui_router::init(cx)` during startup. The example below uses gpui-kit components (`Label`, `Button`) and assets while keeping the router API unchanged:

```rust
use gpui_kit::component::{
  button::{Button, ButtonVariants},
  label::Label,
};
use gpui_kit::*;
use gpui_router::prelude::*;

struct HelloWorld {}

impl Render for HelloWorld {
  fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
    Routes::new()
      .basename("/")
      .child(
        Route::new()
          .path("/")
          .element(|_, _| layout())
          .children(vec![
            Route::new().index().element(|_, _| home()),
            Route::new().path("about").element(|_, _| about()),
            Route::new().path("dashboard").element(|_, _| dashboard()),
            Route::new().path("{*not_match}").element(|_, _| not_match()),
          ]),
      )
  }
}

fn layout() -> impl IntoElement {
  div()
    .flex()
    .flex_col()
    .gap_4()
    .size_full()
    .p_4()
    .child(Label::new("GPUI Router Example"))
    .child(
      div()
        .flex()
        .gap_4()
        .child(NavLink::new().to("/").child(Label::new("Home")))
        .child(NavLink::new().to("/about").child(Label::new("About")))
        .child(NavLink::new().to("/dashboard").child(Label::new("Dashboard")))
        .child(NavLink::new().to("/nothing-here").child(Label::new("Not Match"))),
    )
    .child(Outlet::new())
}

fn home() -> impl IntoElement {
  div()
    .flex()
    .flex_col()
    .items_start()
    .gap_2()
    .child(Label::new("Home"))
    .child(
      Button::new("go-about")
        .primary()
        .label("Go to About")
        .on_click(|_, window, cx| {
          use_navigate(window, cx).push("/about");
        }),
    )
}

fn about() -> impl IntoElement {
  Label::new("About")
}

fn dashboard() -> impl IntoElement {
  Label::new("Dashboard")
}

fn not_match() -> impl IntoElement {
  div()
    .flex()
    .flex_col()
    .gap_2()
    .child(Label::new("Nothing to see here!"))
    .child(NavLink::new().to("/").child(Label::new("Go to the home page")))
}

fn main() {
  application().with_assets(assets::Assets).run(|cx| {
    gpui_kit::init(cx);
    gpui_router::init(cx);
    cx.activate(true);

    open_window(WindowOptions::default(), cx, |_, cx| {
      cx.new(|_| HelloWorld {})
    })
    .detach_and_log_err(cx);
  });
}
```

## Examples

See the [examples](./crates/router/examples) folder for more usage examples.

## License

This project is licensed under the MIT License.
See [LICENSE](./LICENSE) for details.
