# Ownership

This file owns organisation profile for Tenancy.

Exact planned location: [pinned master](../../TENANCY-DESIGN.md) line 410; design only, not implementation or execution evidence.

# Does not own

This file does not own authentication, role definition, Book classification, encryption or financial posting.

# Invariants

Planned module; absent at the pin. TENANCY-DESIGN.md line 410 specifies src/organisations/organisation_profile.rs.

Required behavior: Store profile attributes without implying share ownership or automatic conversion to Company Book.

Reconciliation rule: Profile record captures editable descriptive attributes without replacing economic subject or Book class.

# Integration

```text
qualified identity or ownership relationship evidence
   ↓
organisation profile for Tenancy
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

Historical named case `BK73-06` (NotRun), verified [catalogue](../../../books/PROFILE-ACCEPTANCE.md) line 1603.

File-specific proposed acceptance (NotRun): Change mock display name Old to New; underlying subject reference and Book profile stay unchanged.

BK73-06 (NotRun): Choose explicit Company while a Business record may be a separate legal entity. Expected: Qualified Company Book requires explicit entity scope. No automatic Business conversion or migration of debts, stock or permissions.


---



### Revision 73: Organisation Profile For Tenancy

**Planned; NotRun.** `src/organisations/organisation_profile.rs` is absent from `2187ba166dcc`; see [TENANCY-DESIGN.md](../../TENANCY-DESIGN.md), pinned blob `80ecef0492b61ce14f3fa9668461d98a8460a7a3`, line 410.

Store profile attributes without implying share ownership or automatic conversion to Company Book.

Acceptance: BK73-06 (NotRun): Choose explicit Company while a Business record may be a separate legal entity. Expected: Qualified Company Book requires explicit entity scope. No automatic Business conversion or migration of debts, stock or permissions.
