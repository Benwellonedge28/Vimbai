# Ownership

This file owns registration request for Tenancy.

Exact planned location: [pinned master](../../../TENANCY-DESIGN.md) line 419; design only, not implementation or execution evidence.

# Does not own

This file does not own authentication, role definition, Book classification, encryption or financial posting.

# Invariants

Planned module; absent at the pin. TENANCY-DESIGN.md line 419 specifies src/organisations/registration/registration_request.rs.

Required behavior: Bind actor scope and stable creation key before writes; retry after unknown response uses original identity.

Reconciliation rule: Request record preserves original opaque operation identity and immutable intended descriptive fields.

# Integration

```text
qualified identity or ownership relationship evidence
   ↓
registration request for Tenancy
   ↓
authorised Book service, Access Control or Security policy consumer
```

# Scalability

No semantic limit is imposed on qualified Books, memberships or retained history. Page by stable scope and enforce explicit memory and work budgets.

# Determinism

Freeze scope, generation cut, versions, owner evidence and stable ordering. Use exact amounts and versioned rounding or conversion policy.

# Resource safety

Safe Rust only. Use checked resources and bounded pages. Cancellation must preserve prior authoritative effects and their receipts.

# Errors

Distinguish validation, unauthorized scope, conflict, insufficient capacity, unsupported and unknown outcome. Do not expose protected details or infer success from missing evidence.

# Serialization

Version persisted or exchanged evidence. Bind scope, Book/organisation identity, evidence type, revision and original operation reference. Do not serialize credentials; transient state has no independent wire format.

# Testing

Historical named case `BK73-08` (NotRun), verified [catalogue](../../../../books/PROFILE-ACCEPTANCE.md) line 1605.

File-specific proposed acceptance (NotRun): Two request observations share ID O1 but differing profile references; mark conflict instead of conflation.

BK73-08 (NotRun): Server commits Book and owner link but create response is lost before local cache commit. Expected: Use original operation and durable receipt; exact readback yields one Book and valid owner. No early ready status or duplicate.


---



### Revision 73: Registration Request For Tenancy

**Planned; NotRun.** `src/organisations/registration/registration_request.rs` is absent from `2187ba166dcc`; see [TENANCY-DESIGN.md](../../../TENANCY-DESIGN.md), pinned blob `80ecef0492b61ce14f3fa9668461d98a8460a7a3`, line 419.

Bind actor scope and stable creation key before writes; retry after unknown response uses original identity.

Acceptance: BK73-08 (NotRun): Server commits Book and owner link but create response is lost before local cache commit. Expected: Use original operation and durable receipt; exact readback yields one Book and valid owner. No early ready status or duplicate.
