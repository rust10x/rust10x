# PostgreSQL

For shared conventions, see [Schema Best Practices](data-general.md).

Note fully speced out yet. 

## Driver and Pool

- Use `tokio-postgres` with a compatible pool such as `deadpool-postgres`. Configure it in `model/store/`.
- Check out one client per operation. Reuse that client for the entire transaction.

## Storage

- IDs and references: native `uuid`. Bind application-generated UUID v7 values through the driver.
- `ctime` and `mtime`: `bigint` for `EpochUs` microseconds.

## Pending Decisions

- TODO: Document PostgreSQL migration conventions and engine-specific caveats.
