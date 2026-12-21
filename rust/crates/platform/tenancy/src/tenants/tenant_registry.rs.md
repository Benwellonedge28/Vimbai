# Ownership

This file owns tenant registry for Tenancy.

Exact planned location: [pinned master](../../TENANCY-DESIGN.md) line 364; design only, not implementation or execution evidence.

# Does not own

This file does not own authentication, role definition, Book classification, encryption or financial posting.

# Invariants

Planned module; absent at the pin. TENANCY-DESIGN.md line 364 specifies src/tenants/tenant_registry.rs.

Required behavior: Resolve one authoritative namespace boundary; prevent duplicate active scope for attached Book.

Reconciliation rule: Tenant registry descriptors bind stable original identifiers and observation revision without inferring ownership from label.

# Integration

```text
qualified identity or ownership relationship evidence
   ↓
tenant registry for Tenancy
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

File-specific proposed acceptance (NotRun): Same display title on records T1 and T2; read-only report preserves separate IDs and revisions.

BK73-10 (NotRun): Two tenants race to attach the same previously independent Book to different organisations. Expected: One authorised association at most; losing request does not expose destination data or leave dual ownership.


---



### Revision 73: Tenant Registry For Tenancy

**Planned; NotRun.** `src/tenants/tenant_registry.rs` is absent from `2187ba166dcc`; see [TENANCY-DESIGN.md](../../TENANCY-DESIGN.md), pinned blob `80ecef0492b61ce14f3fa9668461d98a8460a7a3`, line 364.

Resolve one authoritative namespace boundary; prevent duplicate active scope for attached Book.

Acceptance: BK73-10 (NotRun): Two tenants race to attach the same previously independent Book to different organisations. Expected: One authorised association at most; losing request does not expose destination data or leave dual ownership.
