# Ownership

This file owns state within the Ledger Services’ lifecycle boundary. Its planned source is named in the [owning master](../../LEDGER-SERVICES-DESIGN.md) at 2187ba166dcc, not implemented at that pin.


Exact planned placement: [pinned master](../../LEDGER-SERVICES-DESIGN.md) at source line 664; design contract only, not a source implementation or execution assertion.

# Does not own

This file does not own Common types, accounting policy, posting integrity, mutation authority or backend storage.

# Invariants

Separate draft, approval, posting pending and posted statuses; cancellation is not reversal.

Reconciliation rule: Approved, pending posting and posted are separate recorded statuses rather than aliases.

# Integration

```text
Authorized document transition and original owner proof
   ↓
Ledger Services lifecycle/state
   ↓
Conditional document metadata and audit trail
```

# Scalability

No semantic limit is imposed on qualified lifecycle records. Use scoped configurable compute, byte and storage budgets. Return explicit incomplete coverage rather than truncating required evidence.

# Determinism

Use pinned versions, deterministic typed semantics and stable ordering. Arrival order, current wall clock, and backend defaults do not change meaning.

# Resource safety

Use Safe Rust with scoped workers, fallible reservations, and one owner per cursor/handle. Release scarce resources exactly once and avoid sensitive diagnostic payloads.

# Errors

Separate unsupported capability, invalid input, refused scope, unverified coverage and budget exhaustion. Preserve the last qualified result on error.

# Serialization

Use versioned fields for scope, stable document revision, actor/approval reference, operation key and owner posting receipt. Keep absent, null, zero, and unsupported distinct where semantically relevant.

# Testing

## LS94-07-local-lifecycle-state-rs

New local acceptance (NotRun): Read three synthetic documents with those statuses and confirm only posted record has independently supplied financial outcome reference.


Historical reference LS94-07 (NotRun) is unresolved at the exact pinned master; no named original case was found. The local case above is newly specified, not a claim the historical case was recovered. Verify the module outcome and prove a refused operation does not advance the cut or mutate the source.

## As built, 2027-01-01

Built in `state.rs`. The ledger kernel's own types are reused rather than made again.
