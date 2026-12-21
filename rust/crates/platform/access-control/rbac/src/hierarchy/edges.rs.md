# Ownership

This file owns edges for RBAC.

Exact planned placement: [pinned master](../../../ACCESS-CONTROL-DESIGN.md) at source line 556; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own authentication, tenancy membership, general security policy or protected resource effects.

# Invariants

Planned module; absent at the pin. ACCESS-CONTROL-DESIGN.md line 556 specifies src/hierarchy/edges.rs.

Required behavior: Declare explicit inheritance direction and scope with graph version; no imported cross-tenant edges.

Reconciliation rule: Hierarchy edge metadata preserves exact parent, child and source graph edition independently from current grant outcome; edges are structure, not permission.

# Integration

```text
qualified subject, role and resource scope
   ↓
edges for RBAC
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

File-specific proposed acceptance (NotRun): Mock graph edition 1 edges R1→R2, edition 2 R1→R3. Preserve old edge in history and current edge as distinct records, no access grant.

IA74-08 (NotRun): Two roles are modified concurrently and their combined hierarchy would create an invalid cycle. Expected: Validate and commit affected scoped graph atomically; at most one conflicting mutation succeeds.


---



### Revision 74: Edges For Rbac

**Planned; NotRun.** `src/hierarchy/edges.rs` is absent from `2187ba166dcc`; see [ACCESS-CONTROL-DESIGN.md](../../../ACCESS-CONTROL-DESIGN.md), pinned blob `06f06ecde6dd5876c8ed156ad322125b439cf7aa`, line 556.

Declare explicit inheritance direction and scope with graph version; no imported cross-tenant edges.

Acceptance: IA74-08 (NotRun): Two roles are modified concurrently and their combined hierarchy would create an invalid cycle. Expected: Validate and commit affected scoped graph atomically; at most one conflicting mutation succeeds.
