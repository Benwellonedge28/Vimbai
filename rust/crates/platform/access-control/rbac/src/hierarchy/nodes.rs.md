# Ownership

This file owns nodes for RBAC.

Exact planned placement: [pinned master](../../../ACCESS-CONTROL-DESIGN.md) at source line 555; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own authentication, tenancy membership, general security policy or protected resource effects.

# Invariants

Planned module; absent at the pin. ACCESS-CONTROL-DESIGN.md line 555 specifies src/hierarchy/nodes.rs.

Required behavior: Bind role IDs and versioned namespace before evaluating or migrating hierarchy.

Reconciliation rule: Role hierarchy node descriptors retain stable role identity and definition edition independently from labels and granted record permissions.

# Integration

```text
qualified subject, role and resource scope
   ↓
nodes for RBAC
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

Historical case `IA74-15` (NotRun), exact verified [cross-Book acceptance catalogue](../../../../books/PROFILE-ACCEPTANCE.md) line 1634; the separately specified module fixture verifies its own responsibility.

File-specific proposed acceptance (NotRun): Mock R1/R2 both titled Reviewer but distinct IDs. Return two separately identified structural nodes with no inferred subject access.

IA74-15 (NotRun): Migration keeps identity/assignment counts but swaps an issuer/subject, Book, or role endpoint. Expected: Block qualification by exact link and authority checks and retain original records readably.


---



### Revision 74: Nodes For Rbac

**Planned; NotRun.** `src/hierarchy/nodes.rs` is absent from `2187ba166dcc`; see [ACCESS-CONTROL-DESIGN.md](../../../ACCESS-CONTROL-DESIGN.md), pinned blob `06f06ecde6dd5876c8ed156ad322125b439cf7aa`, line 555.

Bind role IDs and versioned namespace before evaluating or migrating hierarchy.

Acceptance: IA74-15 (NotRun): Migration keeps identity/assignment counts but swaps an issuer/subject, Book, or role endpoint. Expected: Block qualification by exact link and authority checks and retain original records readably.
