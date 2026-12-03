# file.rs — implementation contract

Status: D2 candidate; unclaimed local draft; not frozen.
Source: `rust/crates/adapters/database/src/file.rs`; commit `0801fdb6807c99f985a6a8ace878cf9de42345c6`; blob `6cccbcb29fb65ca6618f3f593292dcea10a26df6`. Full source inspected. Proposed interfaces require consumer reconciliation.

Own legacy snapshot adapter and migration interoperability, not production ledger authority. FileGraph uses MemoryGraph, process-local Mutex only in write_out, mutates memory before writing, uses predictable .writing temporary path, sync_all then rename without directory sync, treats existing empty file as new, exposes snapshot; capabilities transactions=false. Mutation detection is substring matching on Cypher. Preserve SQLite as local runtime authority; do not promote this adapter to authentication or ledger transaction backend without conformance.

Proposed open_legacy(path: &ValidatedPath, mode: LegacyMode, budget: &SnapshotBudget) -> Result<LegacySnapshot, FileFault>; export_snapshot(snapshot: &VerifiedSnapshot, target: &ExclusiveTarget) -> Result<SnapshotReceipt, FileFault>. Default read-only import/export. Require explicit create for absent file; empty existing file is corruption. Validate version, digest, node/edge identities, scope and referential integrity before publishing. Bound input size and decode work; stream or migrate oversized snapshots. Refuse unsafe path aliases and unsupported filesystem semantics. Acquire OS-backed exclusive ownership for any writable compatibility mode; stage mutation on isolated state under lock, validate, write unique exclusively created temporary file with restrictive permissions, flush file, atomically replace on same filesystem, flush parent where supported, then publish memory. If outcome uncertain, fence writer and reopen verified generation; never continue with divergent state. No mutation detection by query substring: typed operation declares read/write. Keep old generation or independent backup until verified; protect encryption keys separately; never claim encryption where absent. Use checked generation and receipt digest. If platform cannot prove durability, refuse authoritative writes. No silent fallback to empty state or another database.

Migration: freeze source writes, capture consistent verified snapshot, import into SQLite/PostgreSQL staging, compare record/edge counts and canonical digests, reconcile balances and replay watermarks, atomically activate target with explicit operator approval. Retain source read-only. Dependencies MemoryGraph, Graph capability contract, dump, migration and filesystem adapter; full consumers pending. Errors CorruptSnapshot, OwnershipConflict, UnsupportedDurability, Io, CommitUnknown, BudgetExceeded; redact paths in public errors. Test disk-full, crash and concurrent processes on supported platforms.

Acceptance criteria:
1. Existing empty file is refused.
2. Invalid snapshot cannot publish state.
3. Failed write leaves prior committed memory visible.
4. Concurrent process cannot acquire writable ownership.
5. Temporary file collision cannot overwrite unrelated data.
6. Crash before replace retains prior generation.
7. Uncertain post-replace outcome fences writes.
8. Unsupported durability cannot advertise transactions.
9. Migration preserves edges and exact financial values.
10. Oversized snapshot fails or streams within budget.

Freeze gate: resolve canonical types, nested instructions and actual consumers; verify acceptance criteria and approve exact digest before freeze.
