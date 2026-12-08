# Rust10X test conventions

Use this guide with `best-practices-general.md` and `best-practices-code-structure.md` when writing or updating Rust tests.

## Unit tests

Inline test example for `crate::support::replace_markers`:

```rust
// region:    --- Tests

#[cfg(test)]
mod tests {
	type Result<T> = core::result::Result<T, Box<dyn std::error::Error>>; // For tests.

  use super::*;

  #[test]
	fn test_support_text_replace_markers_simple() -> Result<()>{
        // -- Setup & Fixtures
        // ... here the code that preps/sets the context for the tests

        // -- Exec
        // ... here the code that executes the function to be tested

        // -- Check
        // ... here all of the checks/asserts
        // ... can be commented like `// check the blocks` and multiple lines below
    }

  #[test]
	fn test_support_text_replace_markers_with_filter() -> Result<()>{
        // ... same structure as above.
    }

    // -- Test Support
    // ... support functions that might be used in above code. 
}

// endregion: --- Tests

```

- Wrap inline `#[cfg(test)] mod tests` in a `Tests` region and use `use super::*;`. Dedicated test files do not need an outer `Tests` region.

- Define `type Result<T> = core::result::Result<T, Box<dyn std::error::Error>>;` at the top of each test module or file. Use `?` for fallible operations and `.ok_or("Should be ...")?` for expected `Option` values. Do not use `unwrap()`.

- Mark each test with `// -- Setup & Fixtures`, `// -- Exec`, and `// -- Check`. Use `// -- Exec & Check` above a loop that does both.

- Put helpers at the end. Use `// -- Test Support` in an inline module and a `Test Support` region in a dedicated test file.

- Name tests `test_<module_path>_<function>_<variant>`, without the crate name. Use the module path after re-exports. For example, use `test_support_text_replace_markers_simple` whether the implementation lives in `text.rs` or `text/text_common.rs` re-exported by `text/mod.rs`.

- Use `simple-fs` to construct and inspect fixture and output paths. Put temporary data under `tests-data/.tmp/<full_test_function_name>/`. Leave cleanup code commented out so removal requires manual opt-in.

### Split unit tests

Move six or more unit tests to a sibling `*_tests.rs` file. Split at four or five if the tests make the implementation hard to scan.

Prefer a sibling such as `applier_tests.rs`. When the module layout calls for it, use a file such as `src/_tests/tests_module_flatten_to_leaf_file.rs`. Keep the external test module declaration in the source file's `Tests` region.

For `main.rs`, `lib.rs`, and `mod.rs`, always use external sibling files (`main_tests.rs`, `lib_tests.rs`, or `mod_tests.rs`) and declare them in the `Modules` region.

```rust
// region:    --- Tests

#[cfg(test)]
#[path = "applier_tests.rs"]
mod tests;

// endregion: --- Tests
```


## Integration tests

Use `tests/tests_<topic>.rs`. Follow the same naming, test structure, and `Result<T>` alias conventions. Do not wrap the file in a `Tests` region.

## Shared test support

Use `src/_test_support/mod.rs` for unit tests (exported as `test_support`) and `tests/_test_support/mod.rs` for integration tests. Import the support module in each test file that uses it.

Example `mod.rs`:

```rust
//! Some support utilities for the tests
//! Note: Must be imported in each test file

#![allow(unused)] // For test support

// region:    --- Modules

mod asserts;
mod helpers;
mod seeders;

pub use asserts::*; // could be assert utilities
pub use helpers::*; // could be some test dir/file create/delete utilities 
pub use seeders::*; // could be some data creation data. 

type TestResult<T> = core::result::Result<T, Box<dyn std::error::Error>>; // For tests.

// endregion: --- Modules
```

Use `TestResult<T>` as the shared alias for the same result type.

`test_support::new_out_dir_path(prefix)?` returns a path such as `tests/.out/prefix_unixtime_ms` for test output. Before removal, `test_support::delete_out_dir(test_dir)` must verify that the directory is below the current directory and that its path contains `tests/.out`. Leave calls to the cleanup helper commented out by default.
