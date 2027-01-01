# Ownership

This file owns document reference within the Ledger Services’ lifecycle boundary. Its planned source is named in the [owning master](../../LEDGER-SERVICES-DESIGN.md) at 2187ba166dcc, not implemented at that pin.


Exact planned placement: [pinned master](../../LEDGER-SERVICES-DESIGN.md) at source line 662; design contract only, not a source implementation or execution assertion.

# Does not own

This file does not own Common types, accounting policy, posting integrity, mutation authority or backend storage.

# Invariants

Bind immutable Book and document identity without inferring payment or posting from document type.

Reconciliation rule: Document kind and identity are metadata, not financial effect status.

# Integration

```text
Authorized document transition and original owner proof
   ↓
Ledger Services lifecycle/document_reference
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

## LS94-07-local-lifecycle-document-reference-rs

New local acceptance (NotRun): Two documents labelled Invoice differ stable references; resolving one shows correct ID and no implied posting.


Historical reference LS94-07 (NotRun) is unresolved at the exact pinned master; no named original case was found. The local case above is newly specified, not a claim the historical case was recovered. Verify the module outcome and prove a refused operation does not advance the cut or mutate the source.

## As built, 2027-01-01

Built in `document_reference.rs`. The ledger kernel's own types are reused rather than made again.
