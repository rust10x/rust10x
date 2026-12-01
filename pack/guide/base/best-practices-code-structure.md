# Rust Code Structure Best Practices

## When To Use

Always include this guide, together with `best-practices-general.md`, whenever writing, reviewing, or updating Rust code.

Use it to determine how source files, module files, utility modules, trait implementations, private support code, and tests should be organized.

## Source File Organization

Organize a Rust source file in the following general order:

1. Primary public types.
2. Supporting public types.
3. Public functions.
4. Public inherent implementations, grouped by purpose when useful.
5. Trait implementations.
6. Private support functions, implementations, and types.
7. Unit tests.

Keep the main type or types near the top of the file. Supporting types should follow the primary types they support.

When a file contains many types, they can be grouped in a `Types` region:

```rust
// region:    --- Types

// endregion: --- Types
```

Do not create regions merely to label every implementation block. Use regions for meaningful, larger sections of a file.

## Implementation Blocks

Organize inherent implementation blocks by purpose when doing so makes the public API easier to scan. Useful categories can include:

- Constructors and secondary constructors.
- Consuming chainable methods such as `with_...`, `append_...`, and `extend_...`.
- Property setters such as `set_...`.
- Accessors.

Separate trait implementations, such as `From`, `Default`, and iterator implementations, from inherent implementations.

Group `From` implementations in a `Froms` region:

```rust
// region:    --- Froms

impl From<Source> for Target {
	fn from(value: Source) -> Self {
		Target::from_source(value)
	}
}

// endregion: --- Froms
```

## Private Support Code

Place private functions, implementations, and types that are specific to one source file in a `Support` region at the bottom of the file, after all other non-test code. When present, `Support` must be the final non-test region, immediately before the `Tests` region if one exists. If there is no `Tests` region, `Support` must be the final section of the file. Do not place public API, trait implementations, or other non-test sections after it:

```rust
// region:    --- Support

fn normalize_value(value: &str) -> String {
	value.trim().to_lowercase()
}

// endregion: --- Support
```

When utilities are shared by several files in the same module tree, place them in `support.rs` or `support/mod.rs` instead of duplicating them or keeping them in an unrelated source file.

## Tests

Place inline unit tests last, after the `Support` region, and wrap them in a `Tests` region:

```rust
// region:    --- Tests

#[cfg(test)]
mod tests {
	use super::*;
}

// endregion: --- Tests
```

When unit tests become large, move them to a sibling `_tests.rs` file or an appropriate file under `src/_tests`, while retaining the `Tests` region in the source file:

```rust
// region:    --- Tests

#[cfg(test)]
#[path = "applier_tests.rs"]
mod tests;

// endregion: --- Tests
```

Follow `best-practices-test.md` for test naming, setup, execution, checks, result types, and test support utilities.

The inline-test and `Tests` region patterns above apply to ordinary source files. Never put test bodies or inline test modules in `main.rs`, `lib.rs`, or any `mod.rs`. For tests at those levels, use sibling files named `main_tests.rs`, `lib_tests.rs`, or `mod_tests.rs`, respectively. Declare the external test module with `#[cfg(test)]` and `#[path = "..."]` inside the entry file's `Modules` region.

## Module Files

Only `mod.rs`, `lib.rs`, and `main.rs` may contain a `Modules` code region. Use the `// region:    --- Modules` marker after any module-level documentation, and put module declarations and intentional reexports inside the region. Do not add this region to any other Rust source file, even if it declares a module.

Keep `lib.rs` and `mod.rs` limited to module-level documentation and the `Modules` region containing module declarations and imports/reexports that wire the module API. Put types, functions, inherent implementations, trait implementations, and other implementation details in dedicated submodules. Use appropriate domain names, or `_impl` and `_types` submodules when those names fit.

When callers do not need the internal module tree, keep child modules private and explicitly reexport the items callers need from the parent module. This lets callers use a path such as `win::pos_win` without depending on the `bounds` implementation module. Expose a child module only when its namespace is intentionally part of the API.

```rust
//! Module-level documentation.

// region:    --- Modules

mod event_base;
mod support;

pub use event_base::*;

// endregion: --- Modules
```

Keep `main.rs` minimal. Put its `Modules` region first, followed by the `use` declarations needed by `main`, then a small `main` function that delegates the heavy lifting to a submodule. Keep application logic and implementation details out of `main.rs`.

### Visibility in binary crates

Keep items private when no other module needs them. In a binary crate rooted at `main.rs`, plain `pub` is fine for items shared across modules. There is no need to mark each shared item `pub(crate)` because other crates cannot import the binary's modules as a library API.

Apply this rule to the binary target, not the whole package. If the package also has a `lib.rs`, use `pub(crate)` for library items that need crate-wide visibility but must stay out of the library's public API.

Neither `main.rs`, `lib.rs`, nor any `mod.rs` may contain inline tests. Use the external test-file pattern described in the Tests section, with only the conditional test-module declaration inside the `Modules` region.

## Macro Modules

When a crate has declarative macros or macro-related helpers that form a coherent group, place them in a top-level `src/macros/` module rather than mixing them with domain modules. Expose this module with `pub mod macros;` at the crate root so its public macros are accessed through `crate::macros::...`.

Use `src/macros/mod.rs` to declare macro files and reexport its public macro API:

```rust
// region:    --- Modules

mod from_optional;

pub use from_optional::FromOptional;

// endregion: --- Modules
```

Keep `src/macros/` focused on crate-level declarative macro definitions and macro support. Keep crate-wide derive aliases separately in `src/derive_aliases.rs`, reexported from the crate root for use throughout the crate. Use a more specific nested module only when the macros belong exclusively to a narrower module tree.

## Support Modules

Use `support.rs` or `support/mod.rs` for generic utilities that do not fit a clearer module name and are intended only for a particular module tree.

Declare a support module privately:

```rust
mod support;
```

In a binary crate, use `pub` for support items that other modules need and leave the rest private. In a library, choose visibility based on the intended API. A private module hides its path from external callers, but a public reexport can expose an item through another path.

Place a support module at the crate root only when it is needed across the crate. Otherwise, place it at the narrowest module level shared by its consumers.

Call support items through the appropriate Rust module path for the caller. Do not require a fixed path such as `super::super::...`, since the correct path depends on the caller's location and the module's visibility.

## Common Modules

Use `common.rs` or `common/mod.rs` when utility types or functions are intentionally part of a broader API and should be reexported beyond their immediate parent module.

Declare and reexport common items explicitly:

```rust
mod common;

pub use common::*;
```

Choose between `support` and `common` based on intended visibility:

- Use `support` for implementation utilities limited to a module tree.
- Use `common` for shared utilities intentionally exposed through the containing module's API.

Prefer a more specific module name over either `support` or `common` when the utilities form a clear domain concept.

## Related Guides

Use the related guides for their focused requirements:

- `best-practices-general.md` for idiomatic Rust APIs, error handling, language features, and general implementation practices.
- `best-practices-comments.md` for exact region and section-marker formatting.
- `best-practices-test.md` for unit tests, integration tests, and test support.
