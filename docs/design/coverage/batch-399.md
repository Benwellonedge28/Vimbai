

# Batch 399 continuation checkpoint

Codex prepared this local design under AGENTS.md sections 8 and 14. The exact Batch 398 ZIP and file manifest were verified before extension. Main remained at `0801fdb6807c99f985a6a8ace878cf9de42345c6` after a fast-forward pull.

| Source | Specification | Readiness |
|---|---|---|
| `rust/apps/api-server/src/lib.rs` | [Specification](../components/rust/apps/api-server/src/lib.rs.md) | D2 candidate |
| `rust/crates/adapters/database/src/choose.rs` | [Specification](../components/rust/crates/adapters/database/src/choose.rs.md) | D2 candidate |
| `rust/crates/adapters/database/src/dump.rs` | [Specification](../components/rust/crates/adapters/database/src/dump.rs.md) | D2 candidate |

The provider decision distinguishes configured, qualified and activated runtime state. The existing standalone sync server points the engine at a JSON store, which cannot qualify as the proposed protected writer under ADR-007. The recovery contract requires scope and ancestry through an independently verified acknowledged frontier, preserves immutable receipts, and excludes the old writer before switching. The authority publication and resolution interface remains a candidate pending exact authenticated proof format and approval.

Executed 17 synthetic classification cases and a SQLite two-image backup specimen. Only the isolated provider qualification decision reached D4. Real provider qualification, restoration and runtime wiring remain D2. No runtime or PostgreSQL tests, source changes, freeze, preflight or PR.

The next dependency group is the exact scoped publication command/receipt and replay checkpoint contract, followed by qualified route conformance.
