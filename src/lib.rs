// SPDX-License-Identifier: Apache-2.0
//! `pg-wire-core` — PostgreSQL wire-protocol codec, session pool, and socket helpers.
//!
//! Extracted (copied) from the `pg-retest` project's proxy layer (Apache-2.0) to
//! provide a reusable foundation — e.g. the Dory distributed-cache-ring router.
//!
//! Modules:
//! - [`protocol`] — PG wire-protocol read/parse/write: startup/SSL/auth, the Simple
//!   Query message, and the extended protocol (Parse/Bind/Execute), including
//!   **Bind parameter-value extraction** (the routing-key source for a sharding router).
//! - [`pg_binary`] — typed binary/text parameter decoding helpers.
//! - [`pool`] — `SessionPool`: a session-mode TCP connection pool to one target
//!   (instantiate one per node to get a per-shard pool registry).
//! - [`socket`] — TCP socket hardening + connect-with-timeout helpers.
//!
//! NOTE: this is a faithful copy to establish the reuse foundation. Item
//! visibility (`pub(crate)`/`pub(super)`) is carried over unchanged from pg-retest,
//! so some internals are not yet part of this crate's public API — widen to `pub`
//! as the ring router needs them.

pub mod pg_binary;
pub mod pool;
pub mod protocol;
pub mod socket;
