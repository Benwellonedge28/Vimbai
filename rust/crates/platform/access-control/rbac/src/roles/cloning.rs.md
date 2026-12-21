# Ownership

This file owns cloning for RBAC.

Exact planned placement: [pinned master](../../../ACCESS-CONTROL-DESIGN.md) at source line 457; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own authentication, tenancy membership, general security policy or protected resource effects.

# Invariants

Planned module; absent at the pin. ACCESS-CONTROL-DESIGN.md line 457 specifies src/roles/cloning.rs.

Required behavior: Copy qualified role version and declared explicit permission set; no extra authority through latest wildcard.

Reconciliation rule: Role clone proposal metadata retains source role ID/edition and distinct proposed destination role reference without copying observed assignments or grants by itself.

# Integration

```text
qualified subject, role and resource scope
   ↓
cloning for RBAC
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

File-specific proposed acceptance (NotRun): Mock role R1 rev 2 is source of proposed R2; no owner result. Display clone proposal and source reference only, no new assignments or role created.

IA74-07 (NotRun): A new sensitive action is registered next to a historic wildcard permission. Expected: Existing grants cannot expand to it until an explicit qualified compatibility policy is approved.


---



### Revision 74: Cloning For Rbac

**Planned; NotRun.** `src/roles/cloning.rs` is absent from `2187ba166dcc`; see [ACCESS-CONTROL-DESIGN.md](../../../ACCESS-CONTROL-DESIGN.md), pinned blob `06f06ecde6dd5876c8ed156ad322125b439cf7aa`, line 457.

Copy qualified role version and declared explicit permission set; no extra authority through latest wildcard.

Acceptance: IA74-07 (NotRun): A new sensitive action is registered next to a historic wildcard permission. Expected: Existing grants cannot expand to it until an explicit qualified compatibility policy is approved.
