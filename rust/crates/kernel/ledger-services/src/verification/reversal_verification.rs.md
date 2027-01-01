# Ownership

This file owns reversal verification within Ledger Services’ verification boundary. Planned source: `rust/crates/kernel/ledger-services/src/verification/reversal_verification.rs`, declared by the [pinned Ledger Services design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/kernel/ledger-services/LEDGER-SERVICES-DESIGN.md). Source is not implemented at this pin.

Exact planned placement: [pinned master](../../LEDGER-SERVICES-DESIGN.md) at source line 916; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own Book entitlements, accounting treatment, numeric primitives, authoritative ledger writes, custody or physical storage. Services composes owner outputs; Common supplies exact values, Accounting supplies policy, Core owns ledger predicates and adapters own isolation/durability.

# Invariants

**Revision 95:** Check original and reversal links, durable receipts and exact amount scope under stated partial or full rule.

Cross-module requirement: gate grade on mandatory covered checks, not an optional success or response code.

Reconciliation rule: A read-only comparison preserves original and observed reversal member identities rather than relying on total equality.

# Integration

```text
plan-bound evidence from owner readers and Core predicates
   ↓
rust/crates/kernel/ledger-services/src/verification/reversal_verification.rs
   ↓
authorized assurance consumer
```

Carry typed context and output provenance through existing owner ports: VerificationPlan, CheckOutcome, Coverage, AssuranceGrade, Limitation. These names describe logical roles, not available Rust symbols.

# Scalability

No semantic limit is imposed on eligible scoped verification records by this module. Use scoped pagination with explicit budgets and continuation; report partial work when exhausted instead of altering results.

# Determinism

Replay under the same authorized selection, immutable input editions and policy revision must yield the same qualification and identifiers. Use stable scoped keys and ordered outputs; no wall-clock defaults or implicit tie-breaking.

# Resource safety

Use Safe Rust; schedule bounded independent checks; cancel dependent work without fabricating results. Do not hold write locks across owner calls. Clear transient work on cancellation and do not commit a success status for incomplete work.

# Errors

Use typed outcomes for MissingPrerequisite, VerificationMismatch, Indeterminate. Preserve retry against the original operation/cursor where valid; distinguish denial from absent evidence without leaking restricted identity.

# Serialization

Carry schema version and scoped stable IDs with VerificationPlan, CheckOutcome, Coverage, AssuranceGrade, Limitation. Encode exact Money via Common with currency and basis; distinguish absent, observed zero and withheld. Unknown grades cannot become qualified on decode.

# Testing

Historical named case `LS95-08` (NotRun), exact verified owner master line 12397; [owner master](../../LEDGER-SERVICES-DESIGN.md).

File-specific proposed acceptance (NotRun): Synthetic original has two distinct member IDs and reversal observation references one different ID despite equal total; report member mismatch.

LS95-08 (NotRun), in the owning [Ledger Services design](../../LEDGER-SERVICES-DESIGN.md). Exercise a qualifying result and then alter the exact input implicated by this rule. Assert the grade, evidence reference and preserved prior edition rather than only checking success.

## As built, 2027-01-01

Built in `reversal_verification.rs`. The ledger kernel's own types are reused rather than made again.
