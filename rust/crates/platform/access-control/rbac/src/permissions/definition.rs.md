# Ownership

This file owns definition for RBAC.

Exact planned placement: [pinned master](../../../ACCESS-CONTROL-DESIGN.md) at source line 473; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own authentication, tenancy membership, general security policy or protected resource effects.

# Invariants

Planned module; absent at the pin. ACCESS-CONTROL-DESIGN.md line 473 specifies src/permissions/definition.rs.

Required behavior: Bind resource/action registry identities, applicability scope, risk class reference and supported version.

Reconciliation rule: Permission definition metadata records exact permission ID, purpose and declared record scope separately from a subject grant or denial.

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

Historical case `IA74-07` (NotRun), exact verified [cross-Book acceptance catalogue](../../../../books/PROFILE-ACCEPTANCE.md) line 1626; the separately specified module fixture verifies its own responsibility.

File-specific proposed acceptance (NotRun): Mock permission P1 describes inventory summary read, subject decision deny. Display public definition only without inventory data.

IA74-07 (NotRun): A new sensitive action is registered next to a historic wildcard permission. Expected: Existing grants cannot expand to it until an explicit qualified compatibility policy is approved.


---



### Revision 74: Definition For Rbac

**Planned; NotRun.** `src/permissions/definition.rs` is absent from `2187ba166dcc`; see [ACCESS-CONTROL-DESIGN.md](../../../ACCESS-CONTROL-DESIGN.md), pinned blob `06f06ecde6dd5876c8ed156ad322125b439cf7aa`, line 473.

Bind resource/action registry identities, applicability scope, risk class reference and supported version.

Acceptance: IA74-07 (NotRun): A new sensitive action is registered next to a historic wildcard permission. Expected: Existing grants cannot expand to it until an explicit qualified compatibility policy is approved.
