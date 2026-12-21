# Ownership

This file owns membership scope for Tenancy.

Exact planned location: [pinned master](../../TENANCY-DESIGN.md) line 575; design only, not implementation or execution evidence.

# Does not own

This file does not own authentication, role definition, Book classification, encryption or financial posting.

# Invariants

Planned module; absent at the pin. TENANCY-DESIGN.md line 575 specifies src/membership/membership_scope.rs.

Required behavior: Bind recipient/principal, institution and eligible Book access route without cross-tenant inheritance.

Reconciliation rule: Scope descriptor explicitly records associated Book or organisation references, independent from titles.

# Integration

```text
qualified identity or ownership relationship evidence
   ↓
membership scope for Tenancy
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

Historical named case `BK73-02` (NotRun), verified [catalogue](../../../books/PROFILE-ACCEPTANCE.md) line 1599.

File-specific proposed acceptance (NotRun): Two administrative descriptors share title Family but link B1 vs B2; retain exact scope IDs.

BK73-02 (NotRun): Choose explicit Household, accept scoped invitation, reopen and restore. Expected: Household identity persists; nonmembers see no records and a restored archive does not regrant access.


---



### Revision 73: Membership Scope For Tenancy

**Planned; NotRun.** `src/membership/membership_scope.rs` is absent from `2187ba166dcc`; see [TENANCY-DESIGN.md](../../TENANCY-DESIGN.md), pinned blob `80ecef0492b61ce14f3fa9668461d98a8460a7a3`, line 575.

Bind recipient/principal, institution and eligible Book access route without cross-tenant inheritance.

Acceptance: BK73-02 (NotRun): Choose explicit Household, accept scoped invitation, reopen and restore. Expected: Household identity persists; nonmembers see no records and a restored archive does not regrant access.
