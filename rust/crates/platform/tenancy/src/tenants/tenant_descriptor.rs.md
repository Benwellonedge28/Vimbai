# Ownership

This file owns tenant descriptor for Tenancy.

Exact planned location: [pinned master](../../TENANCY-DESIGN.md) line 362; design only, not implementation or execution evidence.

# Does not own

This file does not own authentication, role definition, Book classification, encryption or financial posting.

# Invariants

Planned module; absent at the pin. TENANCY-DESIGN.md line 362 specifies src/tenants/tenant_descriptor.rs.

Required behavior: Bind exact boundary kind and relevant canonical IDs/lifecycle version; invalid mixed kind remains blocked.

Reconciliation rule: Boundary kind and canonical IDs are required independent descriptor fields; mixed observations remain unresolved.

# Integration

```text
qualified identity or ownership relationship evidence
   ↓
tenant descriptor for Tenancy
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

Historical named case `BK73-14` (NotRun), verified [catalogue](../../../books/PROFILE-ACCEPTANCE.md) line 1611.

File-specific proposed acceptance (NotRun): T1 organisation O1, T2 independent B2, T3 contradictory kinds; T3 retains unresolved state.

BK73-14 (NotRun): Two Book archives have equal record totals but swap profile revision, legal owner link or record IDs. Expected: Block qualified activation despite valid checksums. Preserve original Book and isolated evidence.


---



### Revision 73: Tenant Descriptor For Tenancy

**Planned; NotRun.** `src/tenants/tenant_descriptor.rs` is absent from `2187ba166dcc`; see [TENANCY-DESIGN.md](../../TENANCY-DESIGN.md), pinned blob `80ecef0492b61ce14f3fa9668461d98a8460a7a3`, line 362.

Bind exact boundary kind and relevant canonical IDs/lifecycle version; invalid mixed kind remains blocked.

Acceptance: BK73-14 (NotRun): Two Book archives have equal record totals but swap profile revision, legal owner link or record IDs. Expected: Block qualified activation despite valid checksums. Preserve original Book and isolated evidence.
