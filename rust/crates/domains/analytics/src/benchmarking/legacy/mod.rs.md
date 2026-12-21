<!-- Src Benchmarking Legacy module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named legacy module interfaces, including `compatibility_adapter.rs`, `legacy_metric.rs`, `legacy_peer.rs`, `legacy_placement.rs`. The pinned owner design declares `src/benchmarking/legacy/mod.rs` at line 1132.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Legacy readers preserve published responses and records until explicit cutover. Label bounded or unqualified values without upgrading them. Verifying counts or totals cannot replace qualified identity reconciliation. Expose these mapped children: `compatibility_adapter.rs`, `legacy_metric.rs`, `legacy_peer.rs`, `legacy_placement.rs`. Module import does not execute work. Expose each previously verified child interface only in its declared role: `compatibility_adapter.rs`, `legacy_metric.rs`, `legacy_peer.rs`, `legacy_placement.rs`. Importing the group dispatches no work.

# Integration

~~~text
current API snapshots and qualified source records
   ↓
Src Benchmarking Legacy module boundary
   ↓
migration reviewers and compatibility clients
~~~

# Scalability

No semantic limit is imposed on eligible benchmarking / legacy module surface inputs. Use explicit operational budgets, bounded reductions and scope-pinned continuation rather than silently truncating rows or results.

# Determinism

Pin authorized scope, exact input snapshots, method, source time basis and declared ordering. Fix ties by stable IDs; changes after the cutoff cannot change a previously qualified result.

# Resource safety

Use safe Rust, bounded memory/CPU/I/O, cooperative cancellation and checked exact amounts through owners. Keep protected evidence outside diagnostics and never turn a query into a source write.

# Errors

Return `MigrationBlocked`, `LegacyAmbiguous`, `MeaningChanged`, `BudgetExceeded` where applicable. Never treat missing, partial, skipped, empty and verified zero as interchangeable.

# Serialization

Version `LegacyId`, `Scope`, `LegacyPayload`, `MappingVersion`, `QualifiedStatus`, `ReviewRef`. Preserve explicit units, currency, exact amount and original evidence where applicable. Use separately typed observed, assumed, predicted and derived values.

# Testing

**Proposed; NotRun.** NotRun. Preserve the old 150-style benchmark number for replay, but map it to a performance index only when basis evidence supports that interpretation. Mismatched source links block migration even with equal totals. In a synthetic composition fixture, import each previously qualified child (`compatibility_adapter.rs`, `legacy_metric.rs`, `legacy_peer.rs`, `legacy_placement.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
