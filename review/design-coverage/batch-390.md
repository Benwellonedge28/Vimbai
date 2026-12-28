

# Batch 390 continuation checkpoint

Vimbai main remained at `0801fdb6807c99f985a6a8ace878cf9de42345c6` after a fast-forward pull. The archive continues the exact verified Batch 389 ZIP. The owner-confirmed membership and detachment decisions remain in force for the design.

| Source | Design | Readiness |
|---|---|---|
| `rust/crates/adapters/database/src/migrations.rs` | [Specification](../../rust/crates/adapters/database/src/migrations.rs.md) | D4 implementation-ready, isolated strict planner |
| `rust/crates/adapters/database/src/postgres.rs` | [Specification](../../rust/crates/adapters/database/src/postgres.rs.md) | D2 candidate |
| `rust/crates/adapters/database/src/sqlite.rs` | [Specification](../../rust/crates/adapters/database/src/sqlite.rs.md) | D2 candidate |

- [Membership snapshot](../../docs/architecture/sync/membership-snapshot.md) specifies the qualified Book, member and device read contract beneath tenancy and offline sync, preserving dependency direction.
- [Legacy backfill](../../docs/architecture/sync/migration-v2.md) specifies history classification, staging, atomic activation and rollback limits. [Target schema specimen](../../docs/architecture/sync/migration-v2-ddl.md) sets scoped keys, generation pointers and receipt constraints. [Design vectors](../../docs/architecture/sync/migration-v2-vectors.json) cover gaps, duplicates, format and high-water handling.
- Existing schema verify paths initialize metadata before the planner can refuse mutation. SQLite rollback changes metadata after its DDL commit. The strict pure planner is independently implementation-ready. Provider integration remains open.

Static verification checked seven history intake vectors and seven isolated SQLite constraint refusals plus accepted rows. This is verification of the DDL specimen, with no Vimbai runtime tests, PostgreSQL qualification or registered migration. Keep the proposed schema at D2 until the missing per-entry outcome evidence, authority and cursor storage, epoch continuity, data compatibility and real-engine migration gates are complete. No code changes, freeze or PR.
