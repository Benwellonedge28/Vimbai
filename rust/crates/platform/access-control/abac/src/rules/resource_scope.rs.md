# Ownership

This file owns resource scope for ABAC.

Exact planned placement: [pinned master](../../../ACCESS-CONTROL-DESIGN.md) at source line 952; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own authentication, tenancy membership, independent approval authority or final execution.

# Invariants

Planned module; absent at the pin. ACCESS-CONTROL-DESIGN.md line 952 specifies src/rules/resource_scope.rs.

Required behavior: Validate exact authorized resource scope without exposing protected attributes from inapplicable targets.

Reconciliation rule: Rule scope descriptor retains exact resource kind and Book reference separately from decision evidence, without establishing a grant from the scope label.

# Integration

```text
typed evidence and qualified request scope
   ↓
resource scope for ABAC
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

File-specific proposed acceptance (NotRun): Mock rule R defines B1 summaries only; request B2 summary returns no matching scope metadata or protected B2 content.

IA74-13 (NotRun): Scoped disclosure includes exactly two permitted fields while confidential linked records exist. Expected: Authorized recipients get only permitted values; errors, explanations and exported metadata disclose no restricted fields.


---



### Revision 74: Resource Scope For Abac

**Planned; NotRun.** `src/rules/resource_scope.rs` is absent from `2187ba166dcc`; see [ACCESS-CONTROL-DESIGN.md](../../../ACCESS-CONTROL-DESIGN.md), pinned blob `06f06ecde6dd5876c8ed156ad322125b439cf7aa`, line 952.

Validate exact authorized resource scope without exposing protected attributes from inapplicable targets.

Acceptance: IA74-13 (NotRun): Scoped disclosure includes exactly two permitted fields while confidential linked records exist. Expected: Authorized recipients get only permitted values; errors, explanations and exported metadata disclose no restricted fields.
