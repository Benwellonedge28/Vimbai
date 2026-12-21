# Ownership

This file owns missing for ABAC.

Exact planned placement: [pinned master](../../../../ACCESS-CONTROL-DESIGN.md) at source line 870; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own authentication, tenancy membership, independent approval authority or final execution.

# Invariants

Planned module; absent at the pin. ACCESS-CONTROL-DESIGN.md line 870 specifies src/operators/existence/missing.rs.

Required behavior: Match true absence under schema only. Retrieval failure or denied disclosure is not proven missing.

Reconciliation rule: Missing-attribute observation distinguishes explicit absence within a qualified descriptor from unavailable evidence or denied access.

# Integration

```text
typed evidence and qualified request scope
   ↓
missing for ABAC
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

Historical case `IA74-09` (NotRun), exact verified [cross-Book acceptance catalogue](../../../../../books/PROFILE-ACCEPTANCE.md) line 1628; the separately specified module fixture verifies its own responsibility.

File-specific proposed acceptance (NotRun): Mock public A explicitly absent, B data source unavailable, C denied. Return absent, unresolved and denied separately, with no C existence hint.

IA74-09 (NotRun): Evaluation includes supported false, absent, stale, wrong-type and non-authoritative attributes. Expected: Keep states distinct; unresolved mandatory conditions cannot result in executable permission.


---



### Revision 74: Missing For Abac

**Planned; NotRun.** `src/operators/existence/missing.rs` is absent from `2187ba166dcc`; see [ACCESS-CONTROL-DESIGN.md](../../../../ACCESS-CONTROL-DESIGN.md), pinned blob `06f06ecde6dd5876c8ed156ad322125b439cf7aa`, line 870.

Match true absence under schema only. Retrieval failure or denied disclosure is not proven missing.

Acceptance: IA74-09 (NotRun): Evaluation includes supported false, absent, stale, wrong-type and non-authoritative attributes. Expected: Keep states distinct; unresolved mandatory conditions cannot result in executable permission.
