# Ownership

This file owns pattern for RBAC.

Exact planned placement: [pinned master](../../../ACCESS-CONTROL-DESIGN.md) at source line 476; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own authentication, tenancy membership, general security policy or protected resource effects.

# Invariants

Planned module; absent at the pin. ACCESS-CONTROL-DESIGN.md line 476 specifies src/permissions/pattern.rs.

Required behavior: Define matching syntax and explicit allowed namespace; expressions can't silently gain future protected actions.

Reconciliation rule: Permission pattern descriptor retains its declared syntax edition and original record-scope reference as inert metadata independent of any matched or authorised result.

# Integration

```text
qualified subject, role and resource scope
   ↓
pattern for RBAC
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

File-specific proposed acceptance (NotRun): Mock declared pattern descriptor P1 and exact request scope B1 without owner decision. Display descriptor metadata and current permission unresolved.

IA74-07 (NotRun): A new sensitive action is registered next to a historic wildcard permission. Expected: Existing grants cannot expand to it until an explicit qualified compatibility policy is approved.


---



### Revision 74: Pattern For Rbac

**Planned; NotRun.** `src/permissions/pattern.rs` is absent from `2187ba166dcc`; see [ACCESS-CONTROL-DESIGN.md](../../../ACCESS-CONTROL-DESIGN.md), pinned blob `06f06ecde6dd5876c8ed156ad322125b439cf7aa`, line 476.

Define matching syntax and explicit allowed namespace; expressions can't silently gain future protected actions.

Acceptance: IA74-07 (NotRun): A new sensitive action is registered next to a historic wildcard permission. Expected: Existing grants cannot expand to it until an explicit qualified compatibility policy is approved.
