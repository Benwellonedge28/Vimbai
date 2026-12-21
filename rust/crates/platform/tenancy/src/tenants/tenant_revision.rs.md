# Ownership

This file owns tenant revision for Tenancy.

Exact planned location: [pinned master](../../TENANCY-DESIGN.md) line 367; design only, not implementation or execution evidence.

# Does not own

This file does not own authentication, role definition, Book classification, encryption or financial posting.

# Invariants

Planned module; absent at the pin. TENANCY-DESIGN.md line 367 specifies src/tenants/tenant_revision.rs.

Required behavior: Track current authoritative revision across refreshes and reject stale qualified mutation.

Reconciliation rule: Revision descriptor separates observed confirmed revision from newer local proposal.

# Integration

```text
qualified identity or ownership relationship evidence
   ↓
tenant revision for Tenancy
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

Historical named case `BK73-15` (NotRun), verified [catalogue](../../../books/PROFILE-ACCEPTANCE.md) line 1612.

File-specific proposed acceptance (NotRun): Remote revision 4 and local proposal rev 5 remain distinct; proposal does not replace confirmed revision.

BK73-15 (NotRun): An authorized offline device stages profile/change data and receives a stale version during reconnect. Expected: Keep draft and exact original identity; revalidate profile, schema and current membership before activation.


---



### Revision 73: Tenant Revision For Tenancy

**Planned; NotRun.** `src/tenants/tenant_revision.rs` is absent from `2187ba166dcc`; see [TENANCY-DESIGN.md](../../TENANCY-DESIGN.md), pinned blob `80ecef0492b61ce14f3fa9668461d98a8460a7a3`, line 367.

Track current authoritative revision across refreshes and reject stale qualified mutation.

Acceptance: BK73-15 (NotRun): An authorized offline device stages profile/change data and receives a stale version during reconnect. Expected: Keep draft and exact original identity; revalidate profile, schema and current membership before activation.
