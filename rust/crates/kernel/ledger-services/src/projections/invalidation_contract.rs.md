<!-- Invalidation Contract; planned design only, no implementation claimed. -->

# Ownership

This file owns invalidation contract within Ledger Services’ projections boundary. Planned source: `rust/crates/kernel/ledger-services/src/projections/invalidation_contract.rs`, declared by the [pinned Ledger Services design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/kernel/ledger-services/LEDGER-SERVICES-DESIGN.md). Source is not implemented at this pin. The pinned owner design declares `src/projections/invalidation_contract.rs` at line 803.

# Does not own

This file does not own Book entitlements, accounting treatment, numeric primitives, authoritative ledger writes, custody or physical storage. Services composes owner outputs; Common supplies exact values, Accounting supplies policy, Core owns ledger predicates and adapters own isolation/durability.

# Invariants

**Revision 95:** Target the affected generation and downstream ranges; retain stale historical editions but do not serve invalidated materialization as current. Cross-module requirement: highest contiguous watermark, not highest seen; pointers change only after qualified rebuild.

# Integration

~~~text
immutable scoped source cuts and projection worker
   ↓
Invalidation Contract
   ↓
authorized derived-view reader
~~~

# Scalability

No semantic limit is imposed on eligible scoped projections records by this module. Use scoped pagination with explicit budgets and continuation; report partial work when exhausted instead of altering results.

# Determinism

Replay under the same authorized selection, immutable input editions and policy revision must yield the same qualification and identifiers. Use stable scoped keys and ordered outputs; no wall-clock defaults or implicit tie-breaking.

# Resource safety

Use Safe Rust; stage generations separately and keep prior serving view until verified atomic activation. Do not hold write locks across owner calls. Clear transient work on cancellation and do not commit a success status for incomplete work.

# Errors

Use typed outcomes for Gap, IncompatibleGeneration, StaleView. Preserve retry against the original operation/cursor where valid; distinguish denial from absent evidence without leaking restricted identity.

# Serialization

Carry schema version and scoped stable IDs with Generation, StreamPosition, RequiredCut, Coverage, QualifiedView. Encode exact Money via Common with currency and basis; distinguish absent, observed zero and withheld. Unknown grades cannot become qualified on decode.

# Testing

**Proposed; NotRun.** Given: Projection generation 3 has accepted applied positions 40, 41 and 43; 42 is missing. A rebuild crashes before the activation pointer swap. Expected: Report highest contiguous position 41, not 43; do not qualify cut 43. Retain the previous active generation until a qualified rebuild swaps the pointer. Test the original outcome at this module boundary; retain prior source state when local qualification refuses.

## As built, 2027-01-01

Built in `invalidation_contract.rs`. The ledger kernel's own types are reused rather than made again.
