# Ownership

This file owns membership for ABAC.

Exact planned placement: [pinned master](../../../../ACCESS-CONTROL-DESIGN.md) at source line 856; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own authentication, tenancy membership, independent approval authority or final execution.

# Invariants

Planned module; absent at the pin. ACCESS-CONTROL-DESIGN.md line 856 specifies src/operators/collections/membership.rs.

Required behavior: Require fully authoritative collection and compatible typed identities, not empty default when unavailable.

Reconciliation rule: Collection membership comparison metadata retains exact collection reference, member identity and source edition, independent of final record access decision.

# Integration

```text
typed evidence and qualified request scope
   ↓
membership for ABAC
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

File-specific proposed acceptance (NotRun): Mock public fixtures collection C contains catalogue ID A and not B; return independent reported comparisons with each exact ID and no inferred Book rights.

IA74-09 (NotRun): Evaluation includes supported false, absent, stale, wrong-type and non-authoritative attributes. Expected: Keep states distinct; unresolved mandatory conditions cannot result in executable permission.


---



### Revision 74: Membership For Abac

**Planned; NotRun.** `src/operators/collections/membership.rs` is absent from `2187ba166dcc`; see [ACCESS-CONTROL-DESIGN.md](../../../../ACCESS-CONTROL-DESIGN.md), pinned blob `06f06ecde6dd5876c8ed156ad322125b439cf7aa`, line 856.

Require fully authoritative collection and compatible typed identities, not empty default when unavailable.

Acceptance: IA74-09 (NotRun): Evaluation includes supported false, absent, stale, wrong-type and non-authoritative attributes. Expected: Keep states distinct; unresolved mandatory conditions cannot result in executable permission.
