# Ownership

This file owns scope validation for RBAC.

Exact planned placement: [pinned master](../../../ACCESS-CONTROL-DESIGN.md) at source line 561; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own authentication, tenancy membership, general security policy or protected resource effects.

# Invariants

Planned module; absent at the pin. ACCESS-CONTROL-DESIGN.md line 561 specifies src/hierarchy/scope_validation.rs.

Required behavior: Do not inherit across unauthorized namespace, institution or distinct operational boundary.

Reconciliation rule: Hierarchy scope reporting retains exact tenant and graph edition; an unrelated tenant relation cannot qualify a scoped role hierarchy view.

# Integration

```text
qualified subject, role and resource scope
   ↓
scope validation for RBAC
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

File-specific proposed acceptance (NotRun): Mock graph G1 belongs T1, requested relation refers T2. Show scope mismatch without T2 role names, counts or permission.

IA74-08 (NotRun): Two roles are modified concurrently and their combined hierarchy would create an invalid cycle. Expected: Validate and commit affected scoped graph atomically; at most one conflicting mutation succeeds.


---



### Revision 74: Scope Validation For Rbac

**Planned; NotRun.** `src/hierarchy/scope_validation.rs` is absent from `2187ba166dcc`; see [ACCESS-CONTROL-DESIGN.md](../../../ACCESS-CONTROL-DESIGN.md), pinned blob `06f06ecde6dd5876c8ed156ad322125b439cf7aa`, line 561.

Do not inherit across unauthorized namespace, institution or distinct operational boundary.

Acceptance: IA74-08 (NotRun): Two roles are modified concurrently and their combined hierarchy would create an invalid cycle. Expected: Validate and commit affected scoped graph atomically; at most one conflicting mutation succeeds.
