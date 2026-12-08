# Schema Best Practices

## Naming

- Use `snake_case` identifiers and singular table names (`user`, not `users`).
- Name references, including foreign keys, with an `_id` suffix (`run_id` references `run.id`).

## Primary Keys

- Name the primary key `id`. Generate new IDs as UUID v7.
- In Rust, use `Id(Uuid)` for entity IDs and references, including `Option<Id>` for nullable references.

```rust
#[mra::derive(Debug, ScalarStruct!)]
pub struct Id(Uuid);
```

## Timestamps

- Where meaningful, track creation (`ctime`) and last modification (`mtime`) as integer Unix epoch microseconds. Use `EpochUs(i64)` in Rust.
- Set both to the same value on insert. On modification, update only `mtime`.

```rust
#[mra::derive(Debug, ScalarStruct!)]
pub struct EpochUs(i64);
```
