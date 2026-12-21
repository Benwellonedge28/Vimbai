# Ownership

This file owns modification for RBAC.

Exact planned placement: [pinned master](../../../ACCESS-CONTROL-DESIGN.md) at source line 520; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own authentication, tenancy membership, general security policy or protected resource effects.

# Invariants

Planned module; absent at the pin. ACCESS-CONTROL-DESIGN.md line 520 specifies src/assignments/modification.rs.

Required behavior: Compare expected assignment and current authority revision; changes are new states with original evidence immutable.

Reconciliation rule: Assignment modification record retains original assignment identity and prior/proposed revisions separately from recorded owner acceptance.

# Integration

```text
qualified subject, role and resource scope
   ↓
modification for RBAC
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

Historical case `IA74-12` (NotRun), exact verified [cross-Book acceptance catalogue](../../../../books/PROFILE-ACCEPTANCE.md) line 1631; the separately specified module fixture verifies its own responsibility.

File-specific proposed acceptance (NotRun): Mock A revision 2 active observed, proposal rev3 changes role reference, result absent. Show 2 current and 3 proposed only.

IA74-12 (NotRun): Policy or assignment changes after an effective permission projection was cached. Expected: Current protected request revalidates authoritative revisions and does not reuse old permit or assume no risk.


---



### Revision 74: Modification For Rbac

**Planned; NotRun.** `src/assignments/modification.rs` is absent from `2187ba166dcc`; see [ACCESS-CONTROL-DESIGN.md](../../../ACCESS-CONTROL-DESIGN.md), pinned blob `06f06ecde6dd5876c8ed156ad322125b439cf7aa`, line 520.

Compare expected assignment and current authority revision; changes are new states with original evidence immutable.

Acceptance: IA74-12 (NotRun): Policy or assignment changes after an effective permission projection was cached. Expected: Current protected request revalidates authoritative revisions and does not reuse old permit or assume no risk.
