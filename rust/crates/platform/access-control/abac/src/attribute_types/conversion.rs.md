# Ownership

This file owns conversion for ABAC.

Exact planned placement: [pinned master](../../../ACCESS-CONTROL-DESIGN.md) at source line 801; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own authentication, tenancy membership, independent approval authority or final execution.

# Invariants

Planned module; absent at the pin. ACCESS-CONTROL-DESIGN.md line 801 specifies src/attribute_types/conversion.rs.

Required behavior: Require explicit valid typed conversion and provenance, never silently cast to float or coerce currencies.

Reconciliation rule: Attribute representation conversion records original type, source edition and exact conversion qualification separately, rather than silently accepting changed meaning.

# Integration

```text
typed evidence and qualified request scope
   ↓
conversion for ABAC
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

File-specific proposed acceptance (NotRun): Mock source record count 2 as text and declared integer target with no signed mapping edition. Preserve original text and unresolved conversion; never substitute integer 2 silently.

IA74-11 (NotRun): Two equal-looking amounts use different currencies and no qualified conversion context. Expected: Return incomparable/indeterminate, not an implicit allow via conversion. Exact same-currency boundary can be evaluated.


---



### Revision 74: Conversion For Abac

**Planned; NotRun.** `src/attribute_types/conversion.rs` is absent from `2187ba166dcc`; see [ACCESS-CONTROL-DESIGN.md](../../../ACCESS-CONTROL-DESIGN.md), pinned blob `06f06ecde6dd5876c8ed156ad322125b439cf7aa`, line 801.

Require explicit valid typed conversion and provenance, never silently cast to float or coerce currencies.

Acceptance: IA74-11 (NotRun): Two equal-looking amounts use different currencies and no qualified conversion context. Expected: Return incomparable/indeterminate, not an implicit allow via conversion. Exact same-currency boundary can be evaluated.
