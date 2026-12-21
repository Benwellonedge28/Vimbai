# Ownership

This file owns conflict resolution for RBAC.

Exact planned placement: [pinned master](../../../ACCESS-CONTROL-DESIGN.md) at source line 583; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own authentication, tenancy membership, general security policy or protected resource effects.

# Invariants

Planned module; absent at the pin. ACCESS-CONTROL-DESIGN.md line 583 specifies src/inheritance/conflict_resolution.rs.

Required behavior: Report applicable deny over grant; unknown required inputs remain unresolved, not permit.

Reconciliation rule: Inheritance conflict history retains both competing provenance references and independently observed disposition separately, not selecting a final grant from order.

# Integration

```text
qualified subject, role and resource scope
   ↓
conflict resolution for RBAC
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

Historical case `IA74-06` (NotRun), exact verified [cross-Book acceptance catalogue](../../../../books/PROFILE-ACCEPTANCE.md) line 1625; the separately specified module fixture verifies its own responsibility.

File-specific proposed acceptance (NotRun): Mock P1 provenance from R1 and R2 has conflicting observations, decision absent. Return conflict and unresolved authority without protected data.

IA74-06 (NotRun): One user has an inherited grant and an explicit applicable scoped deny. Expected: Deny wins with scoped explanation. A separate policy or scope not applicable to this action must not be repurposed.


---



### Revision 74: Conflict Resolution For Rbac

**Planned; NotRun.** `src/inheritance/conflict_resolution.rs` is absent from `2187ba166dcc`; see [ACCESS-CONTROL-DESIGN.md](../../../ACCESS-CONTROL-DESIGN.md), pinned blob `06f06ecde6dd5876c8ed156ad322125b439cf7aa`, line 583.

Report applicable deny over grant; unknown required inputs remain unresolved, not permit.

Acceptance: IA74-06 (NotRun): One user has an inherited grant and an explicit applicable scoped deny. Expected: Deny wins with scoped explanation. A separate policy or scope not applicable to this action must not be repurposed.
