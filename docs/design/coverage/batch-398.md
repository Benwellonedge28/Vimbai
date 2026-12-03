

# Batch 398 continuation checkpoint

Codex prepared this local design under AGENTS.md sections 8 and 14. Main was current after a fast-forward pull at `0801fdb6807c99f985a6a8ace878cf9de42345c6`. The exact Batch 397 archive, including every entry, was verified before extension.

| Source | Specification | Readiness |
|---|---|---|
| `rust/crates/adapters/database/src/lib.rs` | [Specification](../components/rust/crates/adapters/database/src/lib.rs.md) | D2 candidate |
| `rust/crates/adapters/database/src/postgres.rs` | [Specification](../components/rust/crates/adapters/database/src/postgres.rs.md) | D2 candidate |
| `rust/crates/adapters/database/src/sqlite.rs` | [Specification](../components/rust/crates/adapters/database/src/sqlite.rs.md) | D2 candidate |

The shared contract adds scoped exact key identity and current eligibility to the existing authority order. SQLite uses the same authoritative-file immediate transaction for key publication, protected writes and protected receipt disclosure. The PostgreSQL design qualifies current locked authority on the primary writer under READ COMMITTED and requires ordinary share locks to conflict with key status changes.

The isolated D4 live-key selector passed 12 reference vectors. Five disposition/ordering scripts tested the SQLite DDL specimen, including restart within the WAL case. The PostgreSQL port and real adapter behavior remain D2. No server or isolated test endpoint was available. No Vimbai runtime tests, preflight, source edits, freeze or PR.

Next dependency work covers storage-provider qualification with its issuer and publication interfaces, then protected API route and local runtime conformance.
