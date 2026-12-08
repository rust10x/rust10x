# PostgreSQL

For shared conventions, see [Schema Best Practices](data-general.md).

## Driver and Pool

- Configure `tokio-postgres` and a compatible pool (e.g., `deadpool-postgres`) in `model/store/`.
- Check out one client per operation and use it for the entire transaction.

## Storage

- IDs and references: native `uuid`. Bind application-generated UUID v7 values.
- `ctime` and `mtime`: `bigint` for `EpochUs` microseconds.

## Pending Decisions

- Migration conventions and PostgreSQL-specific caveats.
