# Ownership

This file owns lookup for ABAC.

Exact planned placement: [pinned master](../../../ACCESS-CONTROL-DESIGN.md) at source line 756; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own authentication, tenancy membership, independent approval authority or final execution.

# Invariants

Planned module; absent at the pin. ACCESS-CONTROL-DESIGN.md line 756 specifies src/attributes/lookup.rs.

Required behavior: Resolve authorized requested reference only, never scan protected attributes for all subjects.

Reconciliation rule: Attribute lookup records exact identity and source revision rather than matching labels across different owners; absent value remains explicit.

# Integration

```text
typed evidence and qualified request scope
   ↓
lookup for ABAC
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

Historical case `IA74-13` (NotRun), exact verified [cross-Book acceptance catalogue](../../../../books/PROFILE-ACCEPTANCE.md) line 1632; the separately specified module fixture verifies its own responsibility.

File-specific proposed acceptance (NotRun): Two definitions named Category from O1 and O2. Exact O1 reference returns O1 rev 2, not O2 or a fabricated value.

IA74-13 (NotRun): Scoped disclosure includes exactly two permitted fields while confidential linked records exist. Expected: Authorized recipients get only permitted values; errors, explanations and exported metadata disclose no restricted fields.


---



### Revision 74: Lookup For Abac

**Planned; NotRun.** `src/attributes/lookup.rs` is absent from `2187ba166dcc`; see [ACCESS-CONTROL-DESIGN.md](../../../ACCESS-CONTROL-DESIGN.md), pinned blob `06f06ecde6dd5876c8ed156ad322125b439cf7aa`, line 756.

Resolve authorized requested reference only, never scan protected attributes for all subjects.

Acceptance: IA74-13 (NotRun): Scoped disclosure includes exactly two permitted fields while confidential linked records exist. Expected: Authorized recipients get only permitted values; errors, explanations and exported metadata disclose no restricted fields.
