# Ownership

This file owns action attributes for ABAC.

Exact planned placement: [pinned master](../../../ACCESS-CONTROL-DESIGN.md) at source line 759; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own authentication, tenancy membership, independent approval authority or final execution.

# Invariants

Planned module; absent at the pin. ACCESS-CONTROL-DESIGN.md line 759 specifies src/attributes/action_attributes.rs.

Required behavior: Evaluate exact registered action/version with scope, never treat unknown action as unprotected.

Reconciliation rule: Action descriptor attributes retain exact declared action identity, owning component and schema revision separately from independent permission to perform that action.

# Integration

```text
typed evidence and qualified request scope
   ↓
action attributes for ABAC
   ↓
authorised Security rule consumer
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

File-specific proposed acceptance (NotRun): Mock descriptor A1 names read summary, A2 edit summary. Request A1 metadata only; return A1 without deriving authority for A2 or performing either action.

IA74-07 (NotRun): A new sensitive action is registered next to a historic wildcard permission. Expected: Existing grants cannot expand to it until an explicit qualified compatibility policy is approved.


---



### Revision 74: Action Attributes For Abac

**Planned; NotRun.** `src/attributes/action_attributes.rs` is absent from `2187ba166dcc`; see [ACCESS-CONTROL-DESIGN.md](../../../ACCESS-CONTROL-DESIGN.md), pinned blob `06f06ecde6dd5876c8ed156ad322125b439cf7aa`, line 759.

Evaluate exact registered action/version with scope, never treat unknown action as unprotected.

Acceptance: IA74-07 (NotRun): A new sensitive action is registered next to a historic wildcard permission. Expected: Existing grants cannot expand to it until an explicit qualified compatibility policy is approved.
