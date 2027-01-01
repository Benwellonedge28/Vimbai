# Ownership

This file owns classifications / error type within Ledger Services’ control accounts boundary. Planned source: `rust/crates/kernel/ledger-services/src/control_accounts/classifications/error_type.rs`, declared by the [pinned Ledger Services design](https://github.com/Benwellonedge28/Vimbai/blob/2187ba166dcc30a77bdfd54f24547caff9a3f0cb/rust/crates/kernel/ledger-services/LEDGER-SERVICES-DESIGN.md). Source is not implemented at this pin.

Exact planned placement: [pinned master](../../../LEDGER-SERVICES-DESIGN.md) at source line 478; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own Book entitlements, accounting treatment, numeric primitives, authoritative ledger writes, custody or physical storage. Services composes owner outputs; Common supplies exact values, Accounting supplies policy, Core owns ledger predicates and adapters own isolation/durability.

# Invariants

**Revision 95:** Carry the registered reason and original legacy reason separately when adapting historical records.

Cross-module requirement: use cut-qualified membership and per-currency variance; a zero difference does not resolve a break.

Reconciliation rule: Original discrepancy reason and normalized catalogue reason remain separate data fields.

# Integration

```text
Accounting-approved member mappings and Core balance evidence
   ↓
rust/crates/kernel/ledger-services/src/control_accounts/classifications/error_type.rs
   ↓
authorized control reconciler
```

Carry typed context and output provenance through existing owner ports: ScopedRelationship, ControlCut, SubsidiaryCut, ExactVariance, Coverage. These names describe logical roles, not available Rust symbols.

# Scalability

No semantic limit is imposed on eligible scoped control accounts records by this module. Use scoped pagination with explicit budgets and continuation; report partial work when exhausted instead of altering results.

# Determinism

Replay under the same authorized selection, immutable input editions and policy revision must yield the same qualification and identifiers. Use stable scoped keys and ordered outputs; no wall-clock defaults or implicit tie-breaking.

# Resource safety

Use Safe Rust; partition member and discrepancy reads by cut and currency. Do not hold write locks across owner calls. Clear transient work on cancellation and do not commit a success status for incomplete work.

# Errors

Use typed outcomes for IncomparableCut, UnverifiedMembership, OpenDiscrepancy. Preserve retry against the original operation/cursor where valid; distinguish denial from absent evidence without leaking restricted identity.

# Serialization

Carry schema version and scoped stable IDs with ScopedRelationship, ControlCut, SubsidiaryCut, ExactVariance, Coverage. Encode exact Money via Common with currency and basis; distinguish absent, observed zero and withheld. Unknown grades cannot become qualified on decode.

# Testing

## ls100-control-accounts-classifications-error-type

New local acceptance (NotRun): A record stores legacy reason L and mapped reason M; later lookup finds different M2, historical view retains L and original M.

Historical reference LS95-01 below is unresolved in the exact pinned master or missing linked suite; it is retained as historical context, not recovered execution or case evidence.

LS95-01 (NotRun), in the owning [Ledger Services design](../../../LEDGER-SERVICES-DESIGN.md). Exercise a qualifying result and then alter the exact input implicated by this rule. Assert the grade, evidence reference and preserved prior edition rather than only checking success.

## As built, 2027-01-01

Built in `error_type.rs`. Tested by `an_old_word_keeps_its_own_spelling_and_is_not_guessed`. The ledger kernel's own types are reused rather than made again.
