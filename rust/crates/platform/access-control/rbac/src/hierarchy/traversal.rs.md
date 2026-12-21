# Ownership

This file owns traversal for RBAC.

Exact planned placement: [pinned master](../../../ACCESS-CONTROL-DESIGN.md) at source line 559; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own authentication, tenancy membership, general security policy or protected resource effects.

# Invariants

Planned module; absent at the pin. ACCESS-CONTROL-DESIGN.md line 559 specifies src/hierarchy/traversal.rs.

Required behavior: Bound traversal, distinguish unresolved graph from known no grant, and fail closed for protected decisions.

Reconciliation rule: Hierarchy traversal report retains graph edition, observed coverage and exact visited role references independently from final access result.

# Integration

```text
qualified subject, role and resource scope
   ↓
traversal for RBAC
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

Historical case `IA74-16` (NotRun), exact verified [cross-Book acceptance catalogue](../../../../books/PROFILE-ACCEPTANCE.md) line 1635; the separately specified module fixture verifies its own responsibility.

File-specific proposed acceptance (NotRun): Mock graph rev2 expected R1/R2/R3, report observed R1/R2 and R3 unavailable. Return partial coverage rather than complete lineage or inferred permissions.

IA74-16 (NotRun): An authorization evaluator loses a required provider or runs out of configured evaluation budget. Expected: Report typed unknown or blocked; authoritative final policy must not infer permit. Preserve diagnosable scoped reason.


---



### Revision 74: Traversal For Rbac

**Planned; NotRun.** `src/hierarchy/traversal.rs` is absent from `2187ba166dcc`; see [ACCESS-CONTROL-DESIGN.md](../../../ACCESS-CONTROL-DESIGN.md), pinned blob `06f06ecde6dd5876c8ed156ad322125b439cf7aa`, line 559.

Bound traversal, distinguish unresolved graph from known no grant, and fail closed for protected decisions.

Acceptance: IA74-16 (NotRun): An authorization evaluator loses a required provider or runs out of configured evaluation budget. Expected: Report typed unknown or blocked; authoritative final policy must not infer permit. Preserve diagnosable scoped reason.
