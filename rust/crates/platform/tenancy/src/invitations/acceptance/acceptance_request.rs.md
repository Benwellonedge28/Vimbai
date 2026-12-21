# Ownership

This file owns acceptance request for Tenancy.

Exact planned location: [pinned master](../../../TENANCY-DESIGN.md) line 664; design only, not implementation or execution evidence.

# Does not own

This file does not own authentication, role definition, Book classification, encryption or financial posting.

# Invariants

Revision 75 source evidence: Planned module; absent at the pin. TENANCY-DESIGN.md line 664 specifies src/invitations/acceptance/acceptance_request.rs.

Required behavior: Require explicit authenticated acceptance action for exact active revision, not incidental open or preview.

Planned module; absent at the pin. TENANCY-DESIGN.md line 664 specifies src/invitations/acceptance/acceptance_request.rs.

Required behavior: Use stable invite/recipient operation and immutable digest. Conflicting replay cannot activate a second scope.

Reconciliation rule: An acceptance request is a proposed record with immutable original reference and no implicit membership outcome.

# Integration

```text
qualified identity or ownership relationship evidence
   ↓
acceptance request for Tenancy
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

File-specific proposed acceptance (NotRun): Two inert requests reference the same invitation revision; neither contains recorded acceptance evidence; mark both pending with distinct IDs.

BK73-08 (NotRun): Server commits Book and owner link but create response is lost before local cache commit. Expected: Use original operation and durable receipt; exact readback yields one Book and valid owner. No early ready status or duplicate.

IN75-08 (NotRun): User forwards an invitation or leaves it opened on a different signed-in account. Expected: Protected artifacts remain inaccessible. Only recipient-bound valid owner flow can accept; opening a link proves nothing.


---



### Revision 73: Acceptance Request For Tenancy

**Planned; NotRun.** `src/invitations/acceptance/acceptance_request.rs` is absent from `2187ba166dcc`; see [TENANCY-DESIGN.md](../../../TENANCY-DESIGN.md), pinned blob `80ecef0492b61ce14f3fa9668461d98a8460a7a3`, line 664.

Use stable invite/recipient operation and immutable digest. Conflicting replay cannot activate a second scope.

Acceptance: BK73-08 (NotRun): Server commits Book and owner link but create response is lost before local cache commit. Expected: Use original operation and durable receipt; exact readback yields one Book and valid owner. No early ready status or duplicate.


### Revision 75: Acceptance Request For Tenancy

**Planned; NotRun.** `src/invitations/acceptance/acceptance_request.rs` is absent from `2187ba166dcc`; see [TENANCY-DESIGN.md](../../../TENANCY-DESIGN.md), pinned blob `80ecef0492b61ce14f3fa9668461d98a8460a7a3`, line 664.

Require explicit authenticated acceptance action for exact active revision, not incidental open or preview.

Acceptance: IN75-08 (NotRun): User forwards an invitation or leaves it opened on a different signed-in account. Expected: Protected artifacts remain inaccessible. Only recipient-bound valid owner flow can accept; opening a link proves nothing.
