# Ownership

This file owns sequence boundary within Ledger Services’ snapshots boundary. Planned source: `rust/crates/kernel/ledger-services/src/snapshots/sequence_boundary.rs`, declared by the [pinned Ledger Services design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/kernel/ledger-services/LEDGER-SERVICES-DESIGN.md). Source is not implemented at this pin.

Exact planned placement: [pinned master](../../LEDGER-SERVICES-DESIGN.md) at source line 887; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own Book entitlements, accounting treatment, numeric primitives, authoritative ledger writes, custody or physical storage. Services composes owner outputs; Common supplies exact values, Accounting supplies policy, Core owns ledger predicates and adapters own isolation/durability.

# Invariants

**Revision 95:** Define start-exclusive and end-inclusive recorded positions per namespace and partition and preserve sparse gap evidence separately.

Cross-module requirement: one adapter-issued snapshot per dependent read bundle; never silently splice cuts.

Reconciliation rule: Sequence interval preserves explicitly declared inclusivity and observed gaps.

# Integration

```text
authorized request and storage adapter snapshot port
   ↓
rust/crates/kernel/ledger-services/src/snapshots/sequence_boundary.rs
   ↓
authorized correlated reader
```

Carry typed context and output provenance through existing owner ports: SnapshotRef, ScopeDigest, Namespace, RecordedCut, EffectiveWindow. These names describe logical roles, not available Rust symbols.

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

## ls100-snapshots-sequence-boundary

New local acceptance (NotRun): A synthetic requested interval (2,5] has observed 3 and 5; report gap 4 and boundaries unchanged.

Historical reference LS95-07 below is unresolved in the exact pinned master or missing linked suite; it is retained as historical context, not recovered execution or case evidence.

LS95-07 (NotRun), in the owning [Ledger Services design](../../LEDGER-SERVICES-DESIGN.md). Exercise a qualifying result and then alter the exact input implicated by this rule. Assert the grade, evidence reference and preserved prior edition rather than only checking success.

## As built, 2027-01-01

Built in `sequence_boundary.rs`. The ledger kernel's own types are reused rather than made again.
