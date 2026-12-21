# Ownership

This file owns graph for RBAC.

Exact planned placement: [pinned master](../../../ACCESS-CONTROL-DESIGN.md) at source line 554; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own authentication, tenancy membership, general security policy or protected resource effects.

# Invariants

Planned module; absent at the pin. ACCESS-CONTROL-DESIGN.md line 554 specifies src/hierarchy/graph.rs.

Required behavior: Use canonical same-scope graph and expected revision to ensure authoritative acyclic hierarchy.

Reconciliation rule: Graph descriptor carries stable node and edge references under an immutable graph edition; a retrieved graph is metadata, not final access decision.

# Integration

```text
qualified subject, role and resource scope
   ↓
graph for RBAC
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

File-specific proposed acceptance (NotRun): Mock G1 rev 2 contains R1/R2; G1 rev 3 adds R3. Return exact requested rev2 node IDs and no access inference from graph contents.

IA74-08 (NotRun): Two roles are modified concurrently and their combined hierarchy would create an invalid cycle. Expected: Validate and commit affected scoped graph atomically; at most one conflicting mutation succeeds.


---



### Revision 74: Graph For Rbac

**Planned; NotRun.** `src/hierarchy/graph.rs` is absent from `2187ba166dcc`; see [ACCESS-CONTROL-DESIGN.md](../../../ACCESS-CONTROL-DESIGN.md), pinned blob `06f06ecde6dd5876c8ed156ad322125b439cf7aa`, line 554.

Use canonical same-scope graph and expected revision to ensure authoritative acyclic hierarchy.

Acceptance: IA74-08 (NotRun): Two roles are modified concurrently and their combined hierarchy would create an invalid cycle. Expected: Validate and commit affected scoped graph atomically; at most one conflicting mutation succeeds.
