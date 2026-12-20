<!-- Src Registry Snapshots module boundary; planned design only, no implementation claimed. -->

# Ownership

This file owns composition of the named snapshots module interfaces, including `manifest.rs`, `snapshot.rs`, `snapshot_comparison.rs`, `snapshot_reference.rs`, `snapshot_retention.rs`. The pinned owner design declares `src/registry/snapshots/mod.rs` at line 901.

# Does not own

This file does not own another crate’s authority, runtime effects from module import, or implementation of its child modules.

# Invariants

Price symbols are aliases tied to venue, unit and valid time; read or redistribution requires approved rights. Source registration alone says nothing about quote validity. Expose only the mapped local interfaces: `manifest.rs`, `snapshot.rs`, `snapshot_comparison.rs`, `snapshot_reference.rs`, `snapshot_retention.rs`. Importing the module makes no provider call and records no financial effect. Expose each previously verified child interface only in its declared role: `manifest.rs`, `snapshot.rs`, `snapshot_comparison.rs`, `snapshot_reference.rs`, `snapshot_retention.rs`. Importing the group dispatches no work.

# Integration

~~~text
authorized source inventory and canonical instrument references
   ↓
Src Registry Snapshots module boundary
   ↓
observation intake and scoped consumers
~~~

# Scalability

No semantic limit is imposed on eligible registry / snapshots module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `AmbiguousInstrument`, `SourceUnqualified`, `UseNotPermitted`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `instrument_id`, `venue_id`, `source_id`, `mapping_revision`, `rights_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

**Proposed; NotRun.** NotRun. Ticker ABC maps to two issuers across venues; omit venue and the system returns ambiguity rather than supplying a price. In a synthetic composition fixture, import each previously qualified child (`manifest.rs`, `snapshot.rs`, `snapshot_comparison.rs`, `snapshot_reference.rs`, `snapshot_retention.rs`) from the owner module and compare its typed scope with the declared evidence. A child missing or from an incompatible scope must not silently reappear via a sibling export. Observe no service calls or owner writes when importing this module.
