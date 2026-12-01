# General Rust Best practices

## When To Use

Always include this file, together with `best-practices-code-structure.md`, whenever writing, reviewing, or updating Rust code. It is the general guide for writing clean, idiomatic Rust code, covering error handling (avoiding unwrap), modern syntax (if-let-chains, match ergonomics), macro usage, async closures, iterator patterns, and standardized file organization using regions.

## Common Rules & Best Practices

### File Paths

Use the `simple-fs` crate for runtime filesystem path handling, including joining paths, resolving relative paths, and checking file or directory metadata. Convert to the path type required by a library at the call boundary. This rule does not apply to documentation links, compile-time paths such as `include_str!` arguments, or text that only looks like a path.

### Implementation Blocks by Category

Organize methods into separate `impl` blocks according to their purpose when doing so keeps related APIs together and makes the public interface easier to scan and maintain. Common categories include constructors, consuming chainable setters such as `with_...`, `append_...`, and `extend_...`, and property setters such as `set_...` methods taking `&mut self`. Treat these as useful examples rather than rigid requirements, and choose groupings that fit the type and its API.

- Give each `impl` block a concise documentation comment (`///`) immediately above it that describes the block's purpose. One word is enough when it is clear. When a type has multiple inherent `impl` blocks, use distinct labels such as `/// Constructors`, `/// Accessors`, and `/// Setters` to make their roles easy to scan.

- Keep trait implementations, such as `From`, `Default`, and iterator implementations, in separate blocks from inherent methods.

- Use meaningful code regions for larger code sections when they improve file organization. Splitting methods into separate `impl` blocks by category does not require a code region.

- Never use `.unwrap()` or `.expect("...")` anywhere across the codebase, including production code, tests, and examples.
  - In tests and examples where standard boxed error types are used, propagate fallible expressions using the `?` operator and convert `Option` values using `.ok_or("reason...")?`.
  - NOTE: Using fallback methods such as `.unwrap_or(...)`, `.unwrap_or_default()`, and `.unwrap_or_else(...)` is completely valid and encouraged when handling defaults.

- For constructors and builders (fluid API), when requested or needed
  - use the `Default` pattern for sync and empty constructors. (do not use `new() -> Self` with empty argument)
  - use `new(...) -> Self` if there is an obvious common-arguments-based constructor.
  - use `from_..(...) -> Self` for secondary constructors.
  - use `with_..(self, ..) -> Self` for fluent builder-like APIs (self-consuming pattern).
  - use `append_...(self, ..)` and `extend_...(self, ...)` when appropriate.
  - for the `new, from_, with_, set_, append, ...` use `impl Into<...>` when appropriate.

- The full builder pattern (separate `Builder` struct) with a `.build()` method should be used when construction is complex, requires validation, or is fallible (returning `Result`).
  - For simple `Options` or `Config` structs, if the construction is infallible, inline fluid APIs (using `with_...`) on the struct itself are simpler and preferred.

- In Rust 2024, explicit ref, ref mut, or mut annotations on a binding are only allowed if the pattern leading up to that binding is fully explicit (i.e. you did not rely on the so-called “match ergonomics”).

- So, Avoid the `ref ..` all together. 

- In enum variants and struct fields, if there is a comment or attribute before the variant or field, add an empty line before it for readability.

 - If no edition is specified, assume Edition 2024 and modern rust.

 - Use the if let chain. 
  For example DO THIS:
  ```rust
  	if let Some(prev_hint) = hints.prev_hint
  		&& !prev_hint.trim().is_empty()
  		...
  ```	

  DO NOT DO THIS:
  ```rust
  	if let Some(prev_hint) = hints.prev_hint {
  		if !prev_hint.trim().is_empty() && candidate_start > 0 {
  		...
  ```		
	
- Avoid manual pattern match when possible
  - For example, Do this `line.trim_start_matches([' ', '\t']).len()`
    - Do not do this: `line.trim_start_matches(|c: char| c == ' ' || c == '\t')`

- When using proc or declarative macros, make sure to import them with `use ...` rather than using the qualified name like `lib_name::macro_name!(...)` (this is a bad pattern).
    - So the good pattern for macros is:
    - First, import them like `use lib_name::macro_name;`, then use `macro_name!(...)`
    - For example, 
      ```rs
      use lopdf::{Document, dictionary};
      // ...
      let dict = dictionary! { "Title" => "My PDF", "Author" => "User" };
      ```

- If a struct property has a comment or attribute and is not the first property in the struct, add an empty line before it to improve clarity.

- When a file contains multiple types, place the main type at the top, with supporting types or functions below.

## Inline macro values

For `println!` `assert...!` and all of those macro that take string literal, now when simple variables they should be inline. 

So, do this `println!("Hello {name}")` rather than `println!("Hello {}", name)`

When composed variable name, then, keep it separate (for example `println!("Hello {}", person.name)` is still ok


## `async` closures

Rust now supports asynchronous closures like `async || {}`.  
New traits: `AsyncFn`, `AsyncFnMut`, `AsyncFnOnce`.

```rust
let mut vec: Vec<String> = vec![];

let closure = async || {
    vec.push(ready(String::from("")).await);
};
```

## Iterator Implementation

When a user asks you to implement iterators for a type, implement:

```rust
impl IntoIterator for T  
impl IntoIterator for &T
```

Put them in a code comment region named `// region:    --- Iterator Implementations`, following the comment convention.

Before the `impl IntoIterator`, also add an `impl T { pub iter(&self) ... }` implementation block.

This way, all iterator-related implementations are inside the `Iterator Implementations` region (this section should be only for iterator implementations).


## `FromIterator` and `Extend` for tuples

Now supported for tuples of length 1 through 12. You can collect into multiple containers at once:

```rust
    let (squares, cubes, tesseracts): (Vec<_>, VecDeque<_>, LinkedList<_>) =
        (0i32..10).map(|i| (i * i, i.pow(3), i.pow(4))).collect();
```        


## Single-File Code Structure

See `best-practices-code-structure.md` for the complete source-file and module organization guidance.

In particular, follow its Module Files and Tests sections for `main.rs`, `lib.rs`, and every `mod.rs`: use a `Modules` region in each, keep `main.rs` minimal with its function imports below that region, keep `lib.rs` and `mod.rs` focused on module wiring and reexports, and place tests in external `main_tests.rs`, `lib_tests.rs`, or `mod_tests.rs` files. Use dedicated implementation/type submodules and intentional reexports to flatten APIs when appropriate. See `best-practices-comments.md` for the exact region formatting and placement.

When writing or adding code to a file, follow this structure.

- Types in that file, if any, should be at the top, from the "container" type(s) to leaf ones.

- If there are many types, put them in a code comment region called "Types" (see comments-best-practices.md for code comment regions).

- Group distinct sections of the file with a code region when each is self-contained, such as a group of factory functions or one type together with its `impl` blocks. A file that is not divided into distinct sections, or that holds a single main type, does not need a region; the main type simply starts at the top.

- Then add the public functions for this module.

- Then add public `impl` blocks, grouping related methods by category when that improves readability.

- Then, if there are any `From` implementations, put them together in one `Froms` code region:

  ```rust
  // region:    --- Froms

  // endregion: --- Froms
  ```

- Then, if there are any private functions, implementations, or types specific to this file, put them in a "Support" code region.

- Finally, if appropriate, add the unit tests under a "Tests" code region.

`Froms`, `Support`, and `Tests` are code regions like one another. Use the corresponding region whenever that section is present.

Good candidates for code regions include `From` implementations, private support code for the current module, and tests. When these sections are present, enclose them in dedicated `Froms`, `Support`, and `Tests` code regions, respectively. Use regions for meaningful sections of code, not merely to label every `impl` block.

