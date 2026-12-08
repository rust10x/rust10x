# GPUI Data Model Pattern

Use this pattern when a GPUI application reads and writes data through an in-process model. The Space list is the reference example. For persistence and backend controller conventions, see [Model Controller Pattern](../data/data-model.md), [Model Manager](../data/data-model-manager.md), and [Backend Model Controllers](../data/data-model-bmcs.md). For entity construction and rendering, see [GPUI View and Component Best Practices](gpui-view.md).

## Responsibilities

- **Store**
  - Owns connections, SQL, row mapping, and transactions.
  - Remains private to the backend model.

- **Backend model controller (BMC)**
  - Provides typed async domain queries and commands, such as `SpaceBmc::list(&mm, ...).await`, even when the store uses a synchronous driver.
  - Takes `&ModelManager` and does not depend on GPUI.

- **Model manager (`mm`)**
  - Owns the initialized store and provides access to backend change events.
  - Is cheap to clone when backed by `Arc` and does not depend on GPUI.

- **Frontend model controller (FMC)**
  - Is a GPUI entity per domain, such as `SpaceFmc`, and holds a manager clone.
  - Runs backend work off the UI thread, returns GPUI tasks, and emits typed events.
  - Does not cache view data or call `notify()`.

- **State**
  - Is a GPUI entity per view or component, such as `SpaceListState`, and receives only the FMC handles it needs.
  - Owns fetching, displayed data, and loading, pagination, sort, and error state.
  - Notifies GPUI only when observable state changes.

- **View**
  - Owns layout, interactions, and visual state such as scroll position and selection.
  - Reads its state in `render()` and delegates data changes to state through handlers.
  - Never queries or awaits the backend during rendering.

`FmcRegistry` is a plain struct of entity handles, not a layer that performs queries. Create it once at startup and pass it explicitly to views. Each state receives the specific handles it needs, not the whole registry.

```text
Query:  View intent -> State -> FMC -> BMC with ModelManager -> Store
Result: Store -> BMC -> FMC task -> State cache -> View render
Change: Committed write -> Backend event -> GPUI bridge -> FMC event -> State
```

A useful module layout is:

```text
src/
  fmc/
    mod.rs            # FmcRegistry and spawn_event_bridge
    space_fmc.rs      # SpaceFmc and SpaceEvent
  state/
    mod.rs
    space_list.rs     # SpaceListState
  view/
    root_view.rs
    space_list.rs     # SpaceListView
```

## Registry and Startup

Create the controller entities through `App`. Cloning the registry clones the handles, not the controllers.

```rust
use crate::model::ModelManager;
use gpui::{App, AppContext, Entity};

#[derive(Clone)]
pub struct FmcRegistry {
	pub spaces: Entity<SpaceFmc>,
}

impl FmcRegistry {
	pub fn new(app: &mut App, mm: ModelManager) -> Self {
		Self {
			spaces: app.new(|_| SpaceFmc::new(mm)),
		}
	}
}
```

In `run_app`, keep the existing [gpui-component initialization](gpui-component.md), theme setup, `ThemeState` global, and zoom shortcuts. Initialize `ModelManager` before creating the registry. If initialization fails, log the error, call `app.quit()`, and return without opening a window. If initialization can block, run it off the UI thread and resume setup on the foreground only after it succeeds.

Build the registry with a clone of `mm`, then start one app-scoped bridge with a backend event receiver. Keep the existing window options and pass `fmcs` through `open_root_window(app, options, fmcs)` to `RootView::new(fmcs, win, cx)`. Continue wrapping the root view in `gpui_component::Root` when using that crate. `RootView` creates `SpaceListView` with a registry clone and places it in the layout, for example in a left panel below the title bar. Retain the registry in a view only if it needs it to create children later.

## Frontend Queries and Commands

`SpaceFmc` holds a `ModelManager` clone. Its methods return tasks so the caller can await results without blocking GPUI. For the Space list, the query API has this shape:

```rust
pub fn list_spaces(
	&self,
	sort: SpaceSort,
	offset: usize,
	limit: usize,
	cx: &App,
) -> Task<Result<Page<SpaceShort>>>;

pub fn get_space_short(&self, id: SpaceId, cx: &App) -> Task<Result<Option<SpaceShort>>>;
```

- Use the backend's actual ID type for `SpaceId`. A `SpaceShort` projection needs only `id`, `name`, and `running`. Backend types use ordinary Rust types, such as `String` for the name. If a GPUI row needs `SharedString`, convert it on the frontend.

- `SpaceSort` starts with `Latest` as the default and `Name` as the alternative. Pagination returns `Page<T> { items: Vec<T>, has_more: bool }`. Use deterministic backend ordering with an ID tie-breaker for each sort. Return `None` from `get_space_short` only for a missing row, not for a query failure.

- For an async BMC that does not require a separate runtime and whose future is `Send + 'static`, clone `mm` into `cx.background_spawn(async move { ... })` and await the operation there. With `rusqlite`, the store still owns the blocking boundary; the FMC does not run SQL or acquire connection locks.

- For a Tokio-bound BMC, use a handle to a Tokio runtime owned by the app. Run the BMC future on that runtime and send its result back through a runtime-agnostic oneshot, such as `futures::channel::oneshot`. Return a GPUI task that awaits the reply and maps a dropped sender to an error. GPUI's executor does not provide a Tokio runtime.

If the store later adopts an async connection pool or driver, the BMC methods can keep their async signatures and the state can keep awaiting the same GPUI tasks. Check the new dependency's runtime requirements. If they change, adjust where the FMC runs backend work rather than changing how state or views request data.

Commands follow the same execution rules. Return the command result to the caller, but let committed backend events drive cache invalidation. Do not also emit a duplicate change event from the command's completion handler.

## Route Committed Changes to GPUI

Publish backend change events only after a write commits. Use a runtime-agnostic async channel and keep its types and events independent of GPUI. See [Event Design](../event/event-design.md) for the channel boundary and [Atomic Writes and Change Events](../data/data-model-bmcs.md#atomic-writes-and-change-events) for publication rules.

The bridge awaits the receiver in an app-scoped GPUI task. For each event, update the corresponding FMC entity on the foreground and call `cx.emit(...)`. For example, route `DataEvent::SpaceChanged(id)` to `SpaceEvent::Changed(id)` and do the same for `Created` and `Deleted`. `SpaceFmc` implements `EventEmitter<SpaceEvent>` and does not call `notify()`.

The bridge is shared across windows. Stop it when the channel closes or the app can no longer update its FMCs. If it has an explicit owner, cancel the task on shutdown. If it is detached for the app lifetime, use weak entity handles or another explicit shutdown signal when strong handles would keep the manager and channel sender alive.

## Space List State

`SpaceListState` owns the `Entity<SpaceFmc>`, displayed `Vec<SpaceShort>`, current sort, loading flag, `has_more`, displayable error, request generation, and `_subs: Vec<Subscription>`. In `new(space_fmc, cx)`, subscribe to the FMC, retain the subscription, and start the first load. Expose read accessors such as `items()`, `sort()`, `loading()`, `has_more()`, and `error()`.

### Fetch and Reset

- `load_more(cx)` returns early if already loading or if there is no next page. Otherwise set `loading`, capture the generation, and request a page at offset `items.len()` with a limit of 100. Await the returned task in `cx.spawn`, then update the state through the weak entity handle. If the state disappeared, discard the result.

- Ignore a completion whose generation no longer matches. On success, append the page, update `has_more`, and clear the error. On failure, keep the existing rows and record the error. Clear `loading` and notify GPUI when the observable state changes. Pause automatic prefetch after an error so a redraw cannot create a tight retry loop; offer an explicit retry.

- `set_sort(sort, cx)` does nothing if the sort is unchanged. Otherwise set the new sort and reset: increment the generation, clear the rows and error, restore `has_more`, clear `loading`, and start the first page again. This keeps completions from the previous sort or refresh out of the new cache.

### Apply Change Events

- For `Changed(id)`, look for the row in the cache. If the change cannot affect list membership or ordering, ignore an uncached ID and re-fetch only a cached row with `get_space_short`. Before applying a reply, check that the generation still matches and that the row is still cached. Guard overlapping refreshes for the same ID with a per-row request token or serialize them so an older reply cannot overwrite a newer one. Replace the row and notify only if the displayed values changed.

- For `Created(_)` or `Deleted(_)`, reset the list. A change that can move a row under the active sort or filter also needs a reset, even for an uncached ID. If the event only gives an ID and does not distinguish display-only edits from those changes, reset conservatively. If a row refresh finds that the row no longer exists, reset rather than shifting the next offset by removing a row locally.

These rules keep page and row completions from restoring results after invalidation. Offset pagination is a baseline, not a consistent snapshot under concurrent writes. Use cursor or snapshot-based pagination if the list needs stronger guarantees.

## Space List View

`SpaceListView::new(fmcs, cx)` creates `SpaceListState` with a clone of `fmcs.spaces`. The view owns a `UniformListScrollHandle` and an optional selected `SpaceId`. It does not need a subscription just to redraw: reading the state during `render()` registers the dependency, and the state's `notify()` triggers a redraw.

- Render `Latest` and `Name` sort buttons, highlighting the active sort. Use `cx.listener` in click handlers to update the state through `set_sort`. Show the state's error above the list and offer a retry action.

- Use `uniform_list` with one entry per cached row plus a trailing placeholder while `has_more` is true. Give the list `.flex_1()` inside a parent with a bounded height, and use `.track_scroll(self.scroll.clone())`. Keep the placeholder the same height as the data rows, for example 32 pixels, and show a loading label while a request is active.

- In the visible-range processor, copy only the visible rows out of state before building elements. When the range ends within 20 rows of the loaded end, defer `load_more` with `cx.defer` rather than changing state during render. Only schedule prefetch when more data exists, no load is running, and there is no outstanding error. The state still checks its guards before starting the request.

- Give rows stable IDs derived from their `SpaceId`. Render the running indicator, name, and selection style. The row click handler updates the view's selection and calls `cx.notify()` when it changes.

Use `self` in `render()` and `this` in update closures instead of reading or updating the same entity through its handle. Retain subscriptions in the owning state, surface errors instead of using `unwrap()` or `expect()`, and follow the `Identity`, `Layout`, `Style`, `Content`, and `Behavior` section markers in [GPUI Best Practices](gpui-overall.md#make-the-render-chain-easy-to-scan).
