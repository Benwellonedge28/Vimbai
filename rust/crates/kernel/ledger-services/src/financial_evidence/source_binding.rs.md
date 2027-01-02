# Ownership

This file owns source binding within Ledger Services’ financial evidence boundary. Planned source: `rust/crates/kernel/ledger-services/src/financial_evidence/source_binding.rs`, declared by the [pinned Ledger Services design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/kernel/ledger-services/LEDGER-SERVICES-DESIGN.md). Source is not implemented at this pin.

Exact planned placement: [pinned master](../../LEDGER-SERVICES-DESIGN.md) at source line 773; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own Book entitlements, accounting treatment, numeric primitives, authoritative ledger writes, custody or physical storage. Services composes owner outputs; Common supplies exact values, Accounting supplies policy, Core owns ledger predicates and adapters own isolation/durability.

# Invariants

**Revision 95:** Check exact source event identity and revision under the authorized scope before linking evidence to its capture.

Cross-module requirement: authorization, ownership, exact binding and coverage are separate predicates.

Reconciliation rule: A source observation retains event identity and edition independently of import display label.

# Integration

```text
authoritative event, journal and policy readers
   ↓
rust/crates/kernel/ledger-services/src/financial_evidence/source_binding.rs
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

## ls100-financial-evidence-source-binding

New local acceptance (NotRun): Two imported observations share label X but point to different event IDs; retain both source references and distinguish mismatch.

Historical reference LS95-05 below is unresolved in the exact pinned master or missing linked suite; it is retained as historical context, not recovered execution or case evidence.

LS95-05 (NotRun), in the owning [Ledger Services design](../../LEDGER-SERVICES-DESIGN.md). Exercise a qualifying result and then alter the exact input implicated by this rule. Assert the grade, evidence reference and preserved prior edition rather than only checking success.

## As built, 2027-01-01

Built in `source_binding.rs`. The ledger kernel's own types are reused rather than made again.
