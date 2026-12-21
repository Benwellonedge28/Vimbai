# Ownership

This file owns the membership changes contract for Api Server `endpoints/books/membership`. The planned target `src/endpoints/books/membership/membership_changes.rs` appears in the [pinned master](../../../../API-SERVER-DESIGN.md) at source line 1237.

Exact planned placement: [pinned master](../../../../API-SERVER-DESIGN.md) at source line 1237; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own Book rights, business rules, ledger posting, Accounting recognition, payment execution, credentials or arbitrary remote operations. It binds approved typed API inputs and outcomes only.

# Invariants

Each endpoint delegates domain policy and authoritative state to the identified owner. Shape success, a proposal, receipt label or transport acknowledgement cannot establish the outcome. For membership changes, use only current verified scoped evidence. Omit unauthorized content and metadata; a cached decision or response carries no fresh authority. Delegation boundary: Books identity/type edition and separate Tenancy authority.

Reconciliation rule: Membership history identifies old and new descriptor editions independently of current read authorization.

# Integration

```text
registered versioned API request and domain-owned evidence
   ↓
membership changes
   ↓
authorized owning service and typed client response
```

Preserve original scoped source and exact evidence; received, staged, admitted, applied and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible membership changes work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `UnsupportedOperation`, `OwnerUnavailable`, `EffectUnqualified`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `route_id`, `contract_edition`, `book_id`, `original_operation_id`, `owner_effect_ref`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Synthetic history has two membership revisions, with later owner result unresolved; show both eligible historical records without inferring active membership.

Apply [A08](../../../../API-SERVER-ACCEPTANCE-175.md#a08) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
