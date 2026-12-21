# Ownership

This file owns wildcard for RBAC.

Exact planned placement: [pinned master](../../../ACCESS-CONTROL-DESIGN.md) at source line 477; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own authentication, tenancy membership, general security policy or protected resource effects.

# Invariants

Planned module; absent at the pin. ACCESS-CONTROL-DESIGN.md line 477 specifies src/permissions/wildcard.rs.

Required behavior: Resolve wildcard coverage against approved registry/version. New sensitive operation stays excluded without explicit approval.

Reconciliation rule: Wildcard descriptor metadata identifies the recorded declared pattern and scope edition without expanding it into grants or reporting protected scope members.

# Integration

```text
qualified subject, role and resource scope
   ↓
wildcard for RBAC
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

Historical case `IA74-07` (NotRun), exact verified [cross-Book acceptance catalogue](../../../../books/PROFILE-ACCEPTANCE.md) line 1626; the separately specified module fixture verifies its own responsibility.

File-specific proposed acceptance (NotRun): Mock pattern W recorded for scope S1, no owner decision for S2. Display W public descriptor only, no S2 record names, counts or permissions.

IA74-07 (NotRun): A new sensitive action is registered next to a historic wildcard permission. Expected: Existing grants cannot expand to it until an explicit qualified compatibility policy is approved.


---



### Revision 74: Wildcard For Rbac

**Planned; NotRun.** `src/permissions/wildcard.rs` is absent from `2187ba166dcc`; see [ACCESS-CONTROL-DESIGN.md](../../../ACCESS-CONTROL-DESIGN.md), pinned blob `06f06ecde6dd5876c8ed156ad322125b439cf7aa`, line 477.

Resolve wildcard coverage against approved registry/version. New sensitive operation stays excluded without explicit approval.

Acceptance: IA74-07 (NotRun): A new sensitive action is registered next to a historic wildcard permission. Expected: Existing grants cannot expand to it until an explicit qualified compatibility policy is approved.
