<!-- Reconciliation Snapshot; planned design only, no implementation claimed. -->

# Ownership

This file owns reconciliation snapshot within Ledger Services’ snapshots boundary. Planned source: `rust/crates/kernel/ledger-services/src/snapshots/reconciliation_snapshot.rs`, declared by the [pinned Ledger Services design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/kernel/ledger-services/LEDGER-SERVICES-DESIGN.md). Source is not implemented at this pin. The pinned owner design declares `src/snapshots/reconciliation_snapshot.rs` at line 892.

# Does not own

This file does not own Book entitlements, accounting treatment, numeric primitives, authoritative ledger writes, custody or physical storage. Services composes owner outputs; Common supplies exact values, Accounting supplies policy, Core owns ledger predicates and adapters own isolation/durability.

# Invariants

**Revision 95:** Pair source cuts under a declared compatibility rule and include the exact mapping revision and row ranges. Cross-module requirement: one adapter-issued snapshot per dependent read bundle; never silently splice cuts.

# Integration

~~~text
authorized request and storage adapter snapshot port
   ↓
Reconciliation Snapshot
   ↓
authorized correlated reader
~~~

# Scalability

No semantic limit is imposed on eligible scoped snapshots records by this module. Use scoped pagination with explicit budgets and continuation; report partial work when exhausted instead of altering results.

# Determinism

Replay under the same authorized selection, immutable input editions and policy revision must yield the same qualification and identifiers. Use stable scoped keys and ordered outputs; no wall-clock defaults or implicit tie-breaking.

# Resource safety

Use Safe Rust; bound lease lifetime and release all handles on cancellation. Do not hold write locks across owner calls. Clear transient work on cancellation and do not commit a success status for incomplete work.

# Errors

Use typed outcomes for ExpiredSnapshot, MixedNamespace, InsufficientIsolation. Preserve retry against the original operation/cursor where valid; distinguish denial from absent evidence without leaking restricted identity.

# Serialization

Carry schema version and scoped stable IDs with SnapshotRef, ScopeDigest, Namespace, RecordedCut, EffectiveWindow. Encode exact Money via Common with currency and basis; distinguish absent, observed zero and withheld. Unknown grades cannot become qualified on decode.

# Testing

**Proposed; NotRun.** Given: Opening and movement reads return two snapshots with identical end position 100 but from different adapter generations. The first expires during retry. Expected: Reject the mixed cut; return Stale on expiry and restart both reads under an explicitly obtained snapshot. Do not splice old opening to new movement. Test the original outcome at this module boundary; retain prior source state when local qualification refuses.

## As built, 2027-01-01

Built in `reconciliation_snapshot.rs`. The ledger kernel's own types are reused rather than made again.
