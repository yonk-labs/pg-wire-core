# pg-wire-core

PostgreSQL **wire-protocol codec**, **session pool**, and **socket** helpers, as a reusable Rust crate.

**Status:** v0.1.0 — foundation crate. Extracted (copied) from the [`pg-retest`](../pg-retest) proxy layer (Apache-2.0). **97/97 inherited unit tests pass; zero-warning build.**

## Why
The reuse base for a **Rust PostgreSQL router/proxy** — specifically the Dory distributed-cache-ring router (a `key → node` sharding proxy over `pg_memtable` nodes; see `dory-pg-memtable/docs/superpowers/specs/2026-06-15-distributed-cache-ring-design.md`). The expensive, hard-to-get-right pieces (the PG wire protocol, incl. extended-protocol **Bind parameter extraction** — the routing-key source) are **reused, not rewritten**. Rust (no GC) also matches Dory's predictable-tail-latency thesis.

## Modules
- `protocol` — wire read/parse/write: startup/SSL/auth, Simple Query, the extended protocol (Parse/Bind/Execute), and Bind parameter-value extraction.
- `pg_binary` — typed binary/text value decoding.
- `pool` — `SessionPool`: a session-mode TCP pool to one target (instantiate one per node → a per-shard pool registry).
- `socket` — TCP socket hardening + connect-with-timeout.

## Build / test
```bash
cargo build
cargo test    # 97 passing
```

## Provenance & license
Apache-2.0. The four module sources are **copied verbatim** from
`pg-retest/src/proxy/{protocol,pg_binary,pool,socket}.rs` (Apache-2.0) — no logic
changes; only crate scaffolding (`Cargo.toml`, `src/lib.rs`). Item visibility
(`pub(crate)`/`pub(super)`) is carried over unchanged, so some internals aren't yet
part of the public API — widen to `pub` as the router needs them.

**De-duplication** (having `pg-retest` depend on this crate instead of keeping its
own copy) is intentionally deferred to a separate `pg-retest` change, to avoid
touching that mature repo here.
