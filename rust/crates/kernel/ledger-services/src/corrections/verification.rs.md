# Ownership

This file owns verification within Ledger Services’ corrections boundary. Planned source: `rust/crates/kernel/ledger-services/src/corrections/verification.rs`, declared by the [pinned Ledger Services design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/kernel/ledger-services/LEDGER-SERVICES-DESIGN.md). Source is not implemented at this pin.

Exact planned placement: [pinned master](../../LEDGER-SERVICES-DESIGN.md) at source line 744; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own Book entitlements, accounting treatment, numeric primitives, authoritative ledger writes, custody or physical storage. Services composes owner outputs; Common supplies exact values, Accounting supplies policy, Core owns ledger predicates and adapters own isolation/durability.

# Invariants

**Revision 95:** Delegate line and financial predicates to Core and fail qualification when independent posting evidence is missing or conflicts.

Cross-module requirement: do not overwrite original entries or treat pending proposals as posted deltas.

Reconciliation rule: Correction-read comparison preserves independent original and successor references even when numeric totals happen to equal.

# Integration

```text
Accounting correction policy and independently committed Core receipts
   ↓
rust/crates/kernel/ledger-services/src/corrections/verification.rs
   ↓
authorized historical or accounting reader
```

Carry typed context and output provenance through existing owner ports: OriginalEffect, CorrectionEffect, AppliedAmount, PolicyRef, RecordingCut. These names describe logical roles, not available Rust symbols.

# Scalability

No semantic limit is imposed on eligible scoped corrections records by this module. Use scoped pagination with explicit budgets and continuation; report partial work when exhausted instead of altering results.

# Determinism

Replay under the same authorized selection, immutable input editions and policy revision must yield the same qualification and identifiers. Use stable scoped keys and ordered outputs; no wall-clock defaults or implicit tie-breaking.

# Resource safety

Use Safe Rust; stream ordered lineage and finish only with pinned completeness. Do not hold write locks across owner calls. Clear transient work on cancellation and do not commit a success status for incomplete work.

# Errors

Use typed outcomes for MissingOriginal, InvalidLineage, UnconfirmedEffect. Preserve retry against the original operation/cursor where valid; distinguish denial from absent evidence without leaking restricted identity.

# Serialization

Carry schema version and scoped stable IDs with OriginalEffect, CorrectionEffect, AppliedAmount, PolicyRef, RecordingCut. Encode exact Money via Common with currency and basis; distinguish absent, observed zero and withheld. Unknown grades cannot become qualified on decode.

# Testing

Historical named case `LS95-04` (NotRun), exact verified owner master line 12389; [owner master](../../LEDGER-SERVICES-DESIGN.md).

File-specific proposed acceptance (NotRun): Two source observations reference expected correction C1 versus observed C2; report reference mismatch regardless same amount.

LS95-04 (NotRun), in the owning [Ledger Services design](../../LEDGER-SERVICES-DESIGN.md). Exercise a qualifying result and then alter the exact input implicated by this rule. Assert the grade, evidence reference and preserved prior edition rather than only checking success.

## As built, 2027-01-01

Built in `verification.rs`. The ledger kernel's own types are reused rather than made again.
