# Ownership

This file owns tenant for Tenancy.

Exact planned location: [pinned master](../../TENANCY-DESIGN.md) line 361; design only, not implementation or execution evidence.

# Does not own

This file does not own authentication, role definition, Book classification, encryption or financial posting.

# Invariants

Planned module; absent at the pin. TENANCY-DESIGN.md line 361 specifies src/tenants/tenant.rs.

Required behavior: Represent authoritative boundary from organization or independent Book without creating a second organization row.

Reconciliation rule: Tenant descriptor records organisation or independent Book scope without constructing duplicated institutions.

# Integration

```text
qualified identity or ownership relationship evidence
   ↓
tenant for Tenancy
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

Historical named case `BK73-10` (NotRun), verified [catalogue](../../../books/PROFILE-ACCEPTANCE.md) line 1607.

File-specific proposed acceptance (NotRun): T1 points O1 and T2 points independent Book B2; catalogue contains two boundary kinds with only one organisation reference.

BK73-10 (NotRun): Two tenants race to attach the same previously independent Book to different organisations. Expected: One authorised association at most; losing request does not expose destination data or leave dual ownership.


---



### Revision 73: Tenant For Tenancy

**Planned; NotRun.** `src/tenants/tenant.rs` is absent from `2187ba166dcc`; see [TENANCY-DESIGN.md](../../TENANCY-DESIGN.md), pinned blob `80ecef0492b61ce14f3fa9668461d98a8460a7a3`, line 361.

Represent authoritative boundary from organization or independent Book without creating a second organization row.

Acceptance: BK73-10 (NotRun): Two tenants race to attach the same previously independent Book to different organisations. Expected: One authorised association at most; losing request does not expose destination data or leave dual ownership.
