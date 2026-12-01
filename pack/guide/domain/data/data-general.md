# Schema Best Practices

Schema conventions for all database engines.

## Naming

- Use `snake_case` for schema identifiers and singular table names (`user`, not `users`).
- Suffix all reference columns, including foreign keys, with `_id` (`run_id` references `run.id`).

## Primary Keys

- Name the primary key `id`. Generate new IDs as UUID v7.
- In Rust, use `Id(Uuid)` for entity IDs and references, including `Option<Id>` for nullable references.

```rust
#[mra::derive(Debug, ScalarStruct!)]
pub struct Id(Uuid);
```

## Timestamps

- Use `ctime` (created) and `mtime` (last modified) unless those times are meaningless for the table.
- Store integer Unix epoch microseconds. Use `EpochUs(i64)` in Rust.
- Set both to the same value on insert. Update only `mtime` on modification.

```rust
#[mra::derive(Debug, ScalarStruct!)]
pub struct EpochUs(i64);
```
