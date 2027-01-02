# Ownership

This file owns approval binding within Ledger Services’ financial evidence boundary. Planned source: `rust/crates/kernel/ledger-services/src/financial_evidence/approval_binding.rs`, declared by the [pinned Ledger Services design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/kernel/ledger-services/LEDGER-SERVICES-DESIGN.md). Source is not implemented at this pin.

Exact owning design pin: [rust/crates/kernel/ledger-services/LEDGER-SERVICES-DESIGN.md:779](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/kernel/ledger-services/LEDGER-SERVICES-DESIGN.md#L779).

# Does not own

This file does not own Book entitlements, accounting treatment, numeric primitives, authoritative ledger writes, custody or physical storage. Services composes owner outputs; Common supplies exact values, Accounting supplies policy, Core owns ledger predicates and adapters own isolation/durability.

# Invariants

**Revision 95:** Verify approval against exact authorized action and evidence version; it conveys no grant to a later mutation.

Cross-module requirement: authorization, ownership, exact binding and coverage are separate predicates.

**File-specific invariant:** Approval-evidence descriptor retains original action/revision and supplied decision pointer independently from any actual authority or posting.

# Integration

```text
authoritative event, journal and policy readers
   ↓
rust/crates/kernel/ledger-services/src/financial_evidence/approval_binding.rs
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

LS95-05 (NotRun), in the owning [Ledger Services design](../../LEDGER-SERVICES-DESIGN.md). Exercise a qualifying result and then alter the exact input implicated by this rule. Assert the grade, evidence reference and preserved prior edition rather than only checking success.

**File-specific proposed acceptance (NotRun):** Two mock actions share amount but different editions; supplied approval reference links earlier edition only. Reader preserves both and no approval or financial action occurs.

Original acceptance trace: `LS95-05`. This is design qualification only; execution and owner acceptance remain NotRun.

## As built, 2027-01-01

Built in `approval_binding.rs`. The ledger kernel's own types are reused rather than made again.
