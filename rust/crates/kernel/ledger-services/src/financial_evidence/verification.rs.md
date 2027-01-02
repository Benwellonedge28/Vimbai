# Ownership

This file owns verification within Ledger Services’ financial evidence boundary. Planned source: `rust/crates/kernel/ledger-services/src/financial_evidence/verification.rs`, declared by the [pinned Ledger Services design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/kernel/ledger-services/LEDGER-SERVICES-DESIGN.md). Source is not implemented at this pin.

Exact planned placement: [pinned master](../../LEDGER-SERVICES-DESIGN.md) at source line 784; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own Book entitlements, accounting treatment, numeric primitives, authoritative ledger writes, custody or physical storage. Services composes owner outputs; Common supplies exact values, Accounting supplies policy, Core owns ledger predicates and adapters own isolation/durability.

# Invariants

**Revision 95:** Return grade, passed mandatory checks and all safe-to-share limitations; a withheld required item cannot be treated as a pass.

Cross-module requirement: authorization, ownership, exact binding and coverage are separate predicates.

Reconciliation rule: Evidence summary preserves independently examined parts and missing required parts without inferring pass.

# Integration

```text
authoritative event, journal and policy readers
   ↓
rust/crates/kernel/ledger-services/src/financial_evidence/verification.rs
   ↓
authorized financial evidence consumer
```

Carry typed context and output provenance through existing owner ports: EvidenceRef, Scope, Edition, TypedBinding, Coverage. These names describe logical roles, not available Rust symbols.

# Scalability

No semantic limit is imposed on eligible scoped financial evidence records by this module. Use scoped pagination with explicit budgets and continuation; report partial work when exhausted instead of altering results.

# Determinism

Replay under the same authorized selection, immutable input editions and policy revision must yield the same qualification and identifiers. Use stable scoped keys and ordered outputs; no wall-clock defaults or implicit tie-breaking.

# Resource safety

Use Safe Rust; read typed references incrementally and release snapshot handles on cancellation. Do not hold write locks across owner calls. Clear transient work on cancellation and do not commit a success status for incomplete work.

# Errors

Use typed outcomes for WrongOwner, WrongBinding, IncompleteCoverage. Preserve retry against the original operation/cursor where valid; distinguish denial from absent evidence without leaking restricted identity.

# Serialization

Carry schema version and scoped stable IDs with EvidenceRef, Scope, Edition, TypedBinding, Coverage. Encode exact Money via Common with currency and basis; distinguish absent, observed zero and withheld. Unknown grades cannot become qualified on decode.

# Testing

## ls100-financial-evidence-verification

New local acceptance (NotRun): Three checks declared, two observed pass and one unavailable; result identifies unavailable check and incomplete grade.

Historical reference LS95-05 below is unresolved in the exact pinned master or missing linked suite; it is retained as historical context, not recovered execution or case evidence.

LS95-05 (NotRun), in the owning [Ledger Services design](../../LEDGER-SERVICES-DESIGN.md). Exercise a qualifying result and then alter the exact input implicated by this rule. Assert the grade, evidence reference and preserved prior edition rather than only checking success.

## As built, 2027-01-01

Built in `verification.rs`. Tested by `a_receipt_verifies_and_an_observation_alone_only_completes`. The ledger kernel's own types are reused rather than made again.
