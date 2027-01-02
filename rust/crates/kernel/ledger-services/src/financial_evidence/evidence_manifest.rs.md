<!-- Evidence Manifest; planned design only, no implementation claimed. -->

# Ownership

This file owns evidence manifest within Ledger Services’ financial evidence boundary. Planned source: `rust/crates/kernel/ledger-services/src/financial_evidence/evidence_manifest.rs`, declared by the [pinned Ledger Services design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/kernel/ledger-services/LEDGER-SERVICES-DESIGN.md). Source is not implemented at this pin. The pinned owner design declares `src/financial_evidence/evidence_manifest.rs` at line 771.

# Does not own

This file does not own Book entitlements, accounting treatment, numeric primitives, authoritative ledger writes, custody or physical storage. Services composes owner outputs; Common supplies exact values, Accounting supplies policy, Core owns ledger predicates and adapters own isolation/durability.

# Invariants

**Revision 95:** Bind membership and schema to one edition; preserve expected-but-unavailable entries separately and never certify from manifest presence alone. Cross-module requirement: authorization, ownership, exact binding and coverage are separate predicates.

# Integration

~~~text
authoritative event, journal and policy readers
   ↓
Evidence Manifest
   ↓
authorized financial evidence consumer
~~~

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

**Proposed; NotRun.** Given: An imported evidence edition contains two valid record IDs, but its required scoped manifest references another pair. One approval references a previous input edition. Expected: Format validation and counts can pass; binding and coverage must fail and the older approval cannot qualify the current edition. Test the original outcome at this module boundary; retain prior source state when local qualification refuses.

## As built, 2027-01-01

Built in `evidence_manifest.rs`. The ledger kernel's own types are reused rather than made again.
