# Ownership

This file owns range for ABAC.

Exact planned placement: [pinned master](../../../../ACCESS-CONTROL-DESIGN.md) at source line 846; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own authentication, tenancy membership, independent approval authority or final execution.

# Invariants

Planned module; absent at the pin. ACCESS-CONTROL-DESIGN.md line 846 specifies src/operators/comparison/range.rs.

Required behavior: Enforce mutually compatible exact bounds and declared inclusive/exclusive endpoints.

Reconciliation rule: Range-comparison metadata retains declared endpoint types and explicit inclusion basis separate from independently observed qualification of a source value.

# Integration

```text
typed evidence and qualified request scope
   ↓
range for ABAC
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

Historical case `IA74-11` (NotRun), exact verified [cross-Book acceptance catalogue](../../../../../books/PROFILE-ACCEPTANCE.md) line 1630; the separately specified module fixture verifies its own responsibility.

File-specific proposed acceptance (NotRun): Mock range descriptor 2–5 with documented inclusion unknown. Report both endpoints and unresolved boundary observation rather than inventing membership.

IA74-11 (NotRun): Two equal-looking amounts use different currencies and no qualified conversion context. Expected: Return incomparable/indeterminate, not an implicit allow via conversion. Exact same-currency boundary can be evaluated.


---



### Revision 74: Range For Abac

**Planned; NotRun.** `src/operators/comparison/range.rs` is absent from `2187ba166dcc`; see [ACCESS-CONTROL-DESIGN.md](../../../../ACCESS-CONTROL-DESIGN.md), pinned blob `06f06ecde6dd5876c8ed156ad322125b439cf7aa`, line 846.

Enforce mutually compatible exact bounds and declared inclusive/exclusive endpoints.

Acceptance: IA74-11 (NotRun): Two equal-looking amounts use different currencies and no qualified conversion context. Expected: Return incomparable/indeterminate, not an implicit allow via conversion. Exact same-currency boundary can be evaluated.
