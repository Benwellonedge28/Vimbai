# Ownership

This file owns monetary for ABAC.

Exact planned placement: [pinned master](../../../ACCESS-CONTROL-DESIGN.md) at source line 792; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own authentication, tenancy membership, independent approval authority or final execution.

# Invariants

Planned module; absent at the pin. ACCESS-CONTROL-DESIGN.md line 792 specifies src/attribute_types/monetary.rs.

Required behavior: Reuse Common exact Money plus currency and approved conversion evidence where applicable.

Reconciliation rule: Monetary attribute metadata retains exact Common money value, currency and original evidence reference without treating a numeric amount as permission or performing conversion.

# Integration

```text
typed evidence and qualified request scope
   ↓
monetary for ABAC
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

Historical case `IA74-11` (NotRun), exact verified [cross-Book acceptance catalogue](../../../../books/PROFILE-ACCEPTANCE.md) line 1630; the separately specified module fixture verifies its own responsibility.

File-specific proposed acceptance (NotRun): Mock office records USD 10.00 and ZWL 10.00 plus missing value. Keep exact different currency identities and missing distinct rather than merging counts or inferring access.

IA74-11 (NotRun): Two equal-looking amounts use different currencies and no qualified conversion context. Expected: Return incomparable/indeterminate, not an implicit allow via conversion. Exact same-currency boundary can be evaluated.


---



### Revision 74: Monetary For Abac

**Planned; NotRun.** `src/attribute_types/monetary.rs` is absent from `2187ba166dcc`; see [ACCESS-CONTROL-DESIGN.md](../../../ACCESS-CONTROL-DESIGN.md), pinned blob `06f06ecde6dd5876c8ed156ad322125b439cf7aa`, line 792.

Reuse Common exact Money plus currency and approved conversion evidence where applicable.

Acceptance: IA74-11 (NotRun): Two equal-looking amounts use different currencies and no qualified conversion context. Expected: Return incomparable/indeterminate, not an implicit allow via conversion. Exact same-currency boundary can be evaluated.
