

# Batch 391 continuation checkpoint

Vimbai main remains `0801fdb6807c99f985a6a8ace878cf9de42345c6` after pull. This archive continues the verified Batch 390 ZIP. The owner-confirmed Book membership and detachment decisions are unchanged.

| Source | Design | Readiness |
|---|---|---|
| `rust/apps/api-server/src/pagination.rs` | [Specification](../../rust/apps/api-server/src/pagination.rs.md) | D2 candidate |
| `rust/apps/store-move/src/lib.rs` | [Specification](../../rust/apps/store-move/src/lib.rs.md) | D2 candidate |
| `rust/crates/adapters/database/src/dump.rs` | [Specification](../../rust/crates/adapters/database/src/dump.rs.md) | D2 candidate |

- [Replay outcomes and cursor lease](../../docs/architecture/sync/replay-and-cursor-state.md) specifies durable outcomes, retryable read leases, exact generation continuity and the D4 pure page-shape validator.
- [Schema addition specimen](../../docs/architecture/sync/replay-and-cursor-ddl.md) binds outcomes to entry sequences and leases to generations. [Design vectors](../../docs/architecture/sync/replay-and-cursor-vectors.json) cover valid pages, sentinel, malformed sequences and the signed-64-bit boundary.
- Source review found that generic API pagination interprets cursor before dispatch, and existing store moves compare bounded generic dumps. The v2 design gates cursor dispatch on verified route identity and requires complete, scoped restore evidence before permitting new writes.

Verification checked 13 page shape vectors and seven SQLite constraint refusals, including copying an exact receipt and entry outcome across generations in a disposable database, reopening and observing both after lease expiry deletion. This fixture checks proposed persistence constraints and projection only. No product implementation, middleware routing, actual provider migration, PostgreSQL tests, freeze, source changes or PR. Remaining work includes authority stamp encoding and mutator fencing, qualified cursor admission, exact per-entry receipt serializers and migration/export integration.
