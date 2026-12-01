# Rust Support Utilities

`support/` is an app-internal pattern, not a library API. Wrap dependency APIs where the app needs a shared default, conversion, or convention. Name files by domain and keep helpers at the narrowest scope that serves their callers.

## Placement

- **Feature and descendants:** `src/feature/support/time.rs`. Keep `support` private to the feature and expose only what its callers need.

- **One crate:** `src/support/time.rs`. Keep `support` private at the crate root. Call via `crate::support::time`.

- **Multiple app crates:** If several crates in the same app need the helpers, use an unpublished `crates/app-common/src/time.rs`. Expose only what those app crates need; do not reexport it from a public-facing crate.

## Time example

See `aipack-cli/src/support/time.rs` and the [sample app](../../samples/support-utils-design/). The sample wraps the `time` crate behind its private `support::time` module for timestamp and date formatting. Pass timestamps into tick calculations so callers can reuse a clock reading and tests can use fixed values.

```sh
cargo test --manifest-path pack/samples/support-utils-design/Cargo.toml
```
