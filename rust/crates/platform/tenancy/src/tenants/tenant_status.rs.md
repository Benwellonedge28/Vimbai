# Ownership

This file owns tenant status for Tenancy.

Exact planned location: [pinned master](../../TENANCY-DESIGN.md) line 366; design only, not implementation or execution evidence.

# Does not own

This file does not own authentication, role definition, Book classification, encryption or financial posting.

# Invariants

Planned module; absent at the pin. TENANCY-DESIGN.md line 366 specifies src/tenants/tenant_status.rs.

Required behavior: Distinguish institutional Active, Suspended and Archived from Book or fiscal state; no implied access on cache.

Reconciliation rule: Observed institutional state is independent of associated Book classification, readiness and period state.

# Integration

```text
qualified identity or ownership relationship evidence
   ↓
tenant status for Tenancy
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

Historical named case `BK73-12` (NotRun), verified [catalogue](../../../books/PROFILE-ACCEPTANCE.md) line 1609.

File-specific proposed acceptance (NotRun): Archived tenant with Company Book and open historical fiscal period displays distinct status fields.

BK73-12 (NotRun): Revoked organisation member retains a direct Book membership and tries protected and ordinary operations. Expected: Protected operations deny without current org membership; migration preserves legacy route compatibility only where safe and tracks retirement explicitly.


---



### Revision 73: Tenant Status For Tenancy

**Planned; NotRun.** `src/tenants/tenant_status.rs` is absent from `2187ba166dcc`; see [TENANCY-DESIGN.md](../../TENANCY-DESIGN.md), pinned blob `80ecef0492b61ce14f3fa9668461d98a8460a7a3`, line 366.

Distinguish institutional Active, Suspended and Archived from Book or fiscal state; no implied access on cache.

Acceptance: BK73-12 (NotRun): Revoked organisation member retains a direct Book membership and tries protected and ordinary operations. Expected: Protected operations deny without current org membership; migration preserves legacy route compatibility only where safe and tracks retirement explicitly.
