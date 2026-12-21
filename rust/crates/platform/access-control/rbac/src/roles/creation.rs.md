# Ownership

This file owns creation for RBAC.

Exact planned placement: [pinned master](../../../ACCESS-CONTROL-DESIGN.md) at source line 451; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own authentication, tenancy membership, general security policy or protected resource effects.

# Invariants

Planned module; absent at the pin. ACCESS-CONTROL-DESIGN.md line 451 specifies src/roles/creation.rs.

Required behavior: Require qualified change authority and stable scoped operation to create role exactly once.

Reconciliation rule: Role creation request descriptor identifies proposed role ID and declared permission references separately from independently observed registry acceptance.

# Integration

```text
qualified subject, role and resource scope
   ↓
creation for RBAC
   ↓
authorised Security permission composer
```

# Scalability

No semantic limit is imposed on qualified identities, grants, assertions or retained revisions. Page by stable scope and enforce explicit memory and work budgets.

# Determinism

Freeze scope, evidence cut, versions, owner evidence and stable ordering. Use exact amounts and versioned rounding or conversion policy.

# Resource safety

Safe Rust only. Use checked resources and bounded pages. Cancellation must preserve prior authoritative effects and their receipts.

# Errors

Distinguish validation, unauthorized scope, conflict, insufficient capacity, unsupported and unknown outcome. Do not expose protected details or infer success from missing evidence.

# Serialization

Version persisted or exchanged evidence. Bind scope, principal/subject identity, evidence type, revision and original operation reference. Do not serialize credentials; transient state has no independent wire format.

# Testing

Historical case `IA74-14` (NotRun), exact verified [cross-Book acceptance catalogue](../../../../books/PROFILE-ACCEPTANCE.md) line 1633; the separately specified module fixture verifies its own responsibility.

File-specific proposed acceptance (NotRun): Mock proposed R1 with descriptor P1, registry response absent. Display proposed R1 pending, no granted permission or created role.

IA74-14 (NotRun): A role grant or external link request is replayed after durable write but the response was lost. Expected: Lookup original scoped operation and immutable digest, return prior result once, and reject materially different replay.


---



### Revision 74: Creation For Rbac

**Planned; NotRun.** `src/roles/creation.rs` is absent from `2187ba166dcc`; see [ACCESS-CONTROL-DESIGN.md](../../../ACCESS-CONTROL-DESIGN.md), pinned blob `06f06ecde6dd5876c8ed156ad322125b439cf7aa`, line 451.

Require qualified change authority and stable scoped operation to create role exactly once.

Acceptance: IA74-14 (NotRun): A role grant or external link request is replayed after durable write but the response was lost. Expected: Lookup original scoped operation and immutable digest, return prior result once, and reject materially different replay.
