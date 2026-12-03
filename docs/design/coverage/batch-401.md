

# Batch 401 continuation checkpoint

Codex prepared this local unclaimed design under AGENTS.md sections 8 and 14. The exact Batch 400 ZIP and manifest were verified before extension. Main remained at `0801fdb6807c99f985a6a8ace878cf9de42345c6` after pull.

| Primary source | Specification | Readiness |
|---|---|---|
| `rust/apps/store-move/src/lib.rs` | [Specification](../components/rust/apps/store-move/src/lib.rs.md) | D2 candidate |
| `rust/crates/adapters/database/src/dump.rs` | [Specification](../components/rust/crates/adapters/database/src/dump.rs.md) | D2 integration candidate |
| `rust/crates/platform/offline-sync/src/sync.rs` | [Specification](../components/rust/crates/platform/offline-sync/src/sync.rs.md) | D2 candidate |

The v1 proof commits original receipts, request digests, Book scope, high water and count in deterministic UTF-8 tuple order. Cutover compares an independently verified view and does not infer authenticity from internal stage equality. Missing receipts on unqualified writers cannot trigger a new push.

Two golden encoding/digest checks, 8 change/omission cases, 5 refusal cases, and an SQLite keyset paging specimen executed. D4 applies to the isolated proof representation only. Capture, signed checkpoints, previously acknowledged receipt coverage, stage seals and runtime conformance remain D2. No product tests, repository changes, PR or freeze.

The next dependency is the authenticated checkpoint envelope and how to preserve its independently trusted recovery evidence across failover.
