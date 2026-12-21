# Ownership

This file owns ancestors for RBAC.

Exact planned placement: [pinned master](../../../ACCESS-CONTROL-DESIGN.md) at source line 557; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own authentication, tenancy membership, general security policy or protected resource effects.

# Invariants

Planned module; absent at the pin. ACCESS-CONTROL-DESIGN.md line 557 specifies src/hierarchy/ancestors.rs.

Required behavior: Traverse qualified graph deterministically with configured work budget and deduplicated ancestors.

Reconciliation rule: Hierarchy ancestor listing preserves exact graph edition and ancestor identity references, not an independently resolved effective permission.

# Integration

```text
qualified subject, role and resource scope
   ↓
ancestors for RBAC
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

Historical case `IA74-08` (NotRun), exact verified [cross-Book acceptance catalogue](../../../../books/PROFILE-ACCEPTANCE.md) line 1627; the separately specified module fixture verifies its own responsibility.

File-specific proposed acceptance (NotRun): Mock R1 ancestor R2 in graph rev 1 and R3 in graph rev2. Historical view of 1 returns R2 only, no inferred grant.

IA74-08 (NotRun): Two roles are modified concurrently and their combined hierarchy would create an invalid cycle. Expected: Validate and commit affected scoped graph atomically; at most one conflicting mutation succeeds.


---



### Revision 74: Ancestors For Rbac

**Planned; NotRun.** `src/hierarchy/ancestors.rs` is absent from `2187ba166dcc`; see [ACCESS-CONTROL-DESIGN.md](../../../ACCESS-CONTROL-DESIGN.md), pinned blob `06f06ecde6dd5876c8ed156ad322125b439cf7aa`, line 557.

Traverse qualified graph deterministically with configured work budget and deduplicated ancestors.

Acceptance: IA74-08 (NotRun): Two roles are modified concurrently and their combined hierarchy would create an invalid cycle. Expected: Validate and commit affected scoped graph atomically; at most one conflicting mutation succeeds.
