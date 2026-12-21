# Ownership

This file owns definition for RBAC.

Exact planned placement: [pinned master](../../../ACCESS-CONTROL-DESIGN.md) at source line 518; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own authentication, tenancy membership, general security policy or protected resource effects.

# Invariants

Planned module; absent at the pin. ACCESS-CONTROL-DESIGN.md line 518 specifies src/assignments/definition.rs.

Required behavior: Bind authoritative subject, role revision, exact scope and eligibility period; no inferred grant from entity relation.

Reconciliation rule: Assignment definition metadata retains explicit role reference, subject reference, scoped record identity and edition separately from current independent permission result.

# Integration

```text
qualified subject, role and resource scope
   ↓
definition for RBAC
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

Historical case `IA74-04` (NotRun), exact verified [cross-Book acceptance catalogue](../../../../books/PROFILE-ACCEPTANCE.md) line 1623; the separately specified module fixture verifies its own responsibility.

File-specific proposed acceptance (NotRun): Mock assignment descriptor A links U1 role R1 in B1 but Book read denied. Show permitted administrative definition only, no B1 record content.

IA74-04 (NotRun): An economic representative is verified but has no Book permission. Expected: The relationship is recorded; protected operations still require current Tenancy, Access Control and Security evidence.


---



### Revision 74: Definition For Rbac

**Planned; NotRun.** `src/assignments/definition.rs` is absent from `2187ba166dcc`; see [ACCESS-CONTROL-DESIGN.md](../../../ACCESS-CONTROL-DESIGN.md), pinned blob `06f06ecde6dd5876c8ed156ad322125b439cf7aa`, line 518.

Bind authoritative subject, role revision, exact scope and eligibility period; no inferred grant from entity relation.

Acceptance: IA74-04 (NotRun): An economic representative is verified but has no Book permission. Expected: The relationship is recorded; protected operations still require current Tenancy, Access Control and Security evidence.
