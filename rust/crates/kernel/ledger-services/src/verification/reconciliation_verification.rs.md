<!-- Reconciliation Verification; planned design only, no implementation claimed. -->

# Ownership

This file owns reconciliation verification within Ledger Services’ verification boundary. Planned source: `rust/crates/kernel/ledger-services/src/verification/reconciliation_verification.rs`, declared by the [pinned Ledger Services design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/kernel/ledger-services/LEDGER-SERVICES-DESIGN.md). Source is not implemented at this pin. The pinned owner design declares `src/verification/reconciliation_verification.rs` at line 920.

# Does not own

This file does not own Book entitlements, accounting treatment, numeric primitives, authoritative ledger writes, custody or physical storage. Services composes owner outputs; Common supplies exact values, Accounting supplies policy, Core owns ledger predicates and adapters own isolation/durability.

# Invariants

**Revision 95:** Require compatible source sets and adjudication of unresolved discrepancies as specified by requested grade. Cross-module requirement: gate grade on mandatory covered checks, not an optional success or response code.

# Integration

~~~text
plan-bound evidence from owner readers and Core predicates
   ↓
Reconciliation Verification
   ↓
authorized assurance consumer
~~~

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

**Proposed; NotRun.** Given: A verification plan has a passed checksum check and an actual/equal count, but no authoritative journal posting receipt. The receipt check is required to qualify the result. Expected: Receipt check reports unavailable or blocked with reason; no verified posting and no automatic activation. Preserve the successful checks as narrower observations. Test the original outcome at this module boundary; retain prior source state when local qualification refuses.

## As built, 2027-01-01

Built in `reconciliation_verification.rs`. The ledger kernel's own types are reused rather than made again.
