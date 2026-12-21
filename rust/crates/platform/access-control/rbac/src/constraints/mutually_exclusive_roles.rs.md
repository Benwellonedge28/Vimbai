# Ownership

This file owns mutually exclusive roles for RBAC.

Exact planned placement: [pinned master](../../../ACCESS-CONTROL-DESIGN.md) at source line 639; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own authentication, tenancy membership, general security policy or protected resource effects.

# Invariants

Planned module; absent at the pin. ACCESS-CONTROL-DESIGN.md line 639 specifies src/constraints/mutually_exclusive_roles.rs.

Required behavior: Enforce supported structural constraints atomically and leave Security segregation-of-duties authority separate.

Reconciliation rule: Constraint metadata records declared incompatible role references and independently observed conflict status, without granting either role or selecting authority.

# Integration

```text
qualified subject, role and resource scope
   ↓
mutually exclusive roles for RBAC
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

File-specific proposed acceptance (NotRun): Mock R1/R2 listed as mutually exclusive in edition 2, current assignment proposal references both. Show conflict observation unresolved until owner review, no role change.

IA74-08 (NotRun): Two roles are modified concurrently and their combined hierarchy would create an invalid cycle. Expected: Validate and commit affected scoped graph atomically; at most one conflicting mutation succeeds.


---



### Revision 74: Mutually Exclusive Roles For Rbac

**Planned; NotRun.** `src/constraints/mutually_exclusive_roles.rs` is absent from `2187ba166dcc`; see [ACCESS-CONTROL-DESIGN.md](../../../ACCESS-CONTROL-DESIGN.md), pinned blob `06f06ecde6dd5876c8ed156ad322125b439cf7aa`, line 639.

Enforce supported structural constraints atomically and leave Security segregation-of-duties authority separate.

Acceptance: IA74-08 (NotRun): Two roles are modified concurrently and their combined hierarchy would create an invalid cycle. Expected: Validate and commit affected scoped graph atomically; at most one conflicting mutation succeeds.
