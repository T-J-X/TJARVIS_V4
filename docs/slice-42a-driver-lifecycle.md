# Slice 42a · PostgreSQL driver ownership

The original `wait_connection` awaited its driver while still holding the
client that kept the driver alive. The in-memory regression test timed out
with a healthy, idle peer. The helper now drops its client before joining
the task. Its signature and the public `DbConnection.client` field are
unchanged.

## Owning repositories

For a session returned by `connect`, call `connection.into_repositories()`
once. It moves the client into the six repositories from slice 42 and
returns a separate `DbConnectionDriver` for the existing task. The driver
owns only a join handle. Constructing repositories starts no queries,
connections or additional tasks.

1. Keep the driver in the code that owns the session. Pass the repositories
   to their consumer, such as `ApiRepositories::from_postgres`.
2. Stop accepting work and finish outstanding requests. Drop every repository
   owner, including provider and application state clones. On initialization
   failure, release partially built state and retain the same driver.
3. Await `driver.wait()` and handle its result. A healthy driver stays alive
   while even one repository owns the client. A lost connection can finish
   earlier, including while repositories are in use.

Dropping the handle or a pending wait future detaches the Tokio task and
loses its result. To keep supervising across a timeout or another branch of
`select!`, pin the wait future and poll it by mutable reference. The tests
bound their own waits. This slice sets no runtime timeout or retry policy.

Driver errors map to `DbConnectionError::ConnectFailed`. A failed task join
maps to the existing `BackgroundTaskPanicked` variant, including cancellation.
Neither error carries the PostgreSQL error or panic payload. This mapping
does not change the process panic hook.

## Acceptance checks

Run `cargo test --locked --offline -p tjarvis-db --lib connection::tests`.

- [x] The unsplit connection shuts down with one Terminate frame and EOF.
- [x] Each of the six repositories independently keeps the session alive as
  its final owner. The same wait future completes after that owner drops.
- [x] Peer loss, task cancellation and a synthetic task panic return the
  existing generic errors.
- [x] No persistence, SQL, schema, credentials, API behavior, startup, pool,
  permission checks, Discord calls or dashboard behavior changed.

The tests use `tokio_postgres::Config::connect_raw` over a Tokio duplex byte
stream and a separate synthetic panicking task. They exercise the driver
and shutdown protocol only. Network setup, server behavior and execution
of SQL remain unverified.
