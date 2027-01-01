# Ownership

This file owns verification within Ledger Services’ projections boundary. Planned source: `rust/crates/kernel/ledger-services/src/projections/verification.rs`, declared by the [pinned Ledger Services design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/kernel/ledger-services/LEDGER-SERVICES-DESIGN.md). Source is not implemented at this pin.

Exact planned placement: [pinned master](../../LEDGER-SERVICES-DESIGN.md) at source line 809; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own Book entitlements, accounting treatment, numeric primitives, authoritative ledger writes, custody or physical storage. Services composes owner outputs; Common supplies exact values, Accounting supplies policy, Core owns ledger predicates and adapters own isolation/durability.

# Invariants

**Revision 95:** Validate source continuity, selected totals and endpoint before qualifying; local build success alone is not authorization to activate.

Cross-module requirement: highest contiguous watermark, not highest seen; pointers change only after qualified rebuild.

Reconciliation rule: A derived-view observation retains intended cut and observed continuity separately from aggregate agreement.

# Integration

```text
immutable scoped source cuts and projection worker
   ↓
rust/crates/kernel/ledger-services/src/projections/verification.rs
   ↓
authorized derived-view reader
```

Carry typed context and output provenance through existing owner ports: Generation, StreamPosition, RequiredCut, Coverage, QualifiedView. These names describe logical roles, not available Rust symbols.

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

Historical named case `LS95-06` (NotRun), exact verified owner master line 12393; [owner master](../../LEDGER-SERVICES-DESIGN.md).

File-specific proposed acceptance (NotRun): A projection totals 10 matching expected total, but position 9 missing; report numeric agreement and incomplete source coverage.

LS95-06 (NotRun), in the owning [Ledger Services design](../../LEDGER-SERVICES-DESIGN.md). Exercise a qualifying result and then alter the exact input implicated by this rule. Assert the grade, evidence reference and preserved prior edition rather than only checking success.

## As built, 2027-01-01

Built in `verification.rs`. Tested by `a_kept_balance_that_drifted_is_named`. The ledger kernel's own types are reused rather than made again.
