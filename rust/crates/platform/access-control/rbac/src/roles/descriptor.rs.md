# Ownership

This file owns descriptor for RBAC.

Exact planned placement: [pinned master](../../../ACCESS-CONTROL-DESIGN.md) at source line 449; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own authentication, tenancy membership, general security policy or protected resource effects.

# Invariants

Planned module; absent at the pin. ACCESS-CONTROL-DESIGN.md line 449 specifies src/roles/descriptor.rs.

Required behavior: Expose minimal authorized role info, without unrelated policy details or other scope names.

Reconciliation rule: Role descriptor read supplies only permitted identity and display metadata at exact edition and does not expose underlying policy or another scope.

# Integration

```text
qualified subject, role and resource scope
   ↓
descriptor for RBAC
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

Historical case `IA74-13` (NotRun), exact verified [cross-Book acceptance catalogue](../../../../books/PROFILE-ACCEPTANCE.md) line 1632; the separately specified module fixture verifies its own responsibility.

File-specific proposed acceptance (NotRun): Mock R1 descriptor label Reviewer allowed, private linked assignment denied. Return label and R1 reference only, no assignment details.

IA74-13 (NotRun): Scoped disclosure includes exactly two permitted fields while confidential linked records exist. Expected: Authorized recipients get only permitted values; errors, explanations and exported metadata disclose no restricted fields.


---



### Revision 74: Descriptor For Rbac

**Planned; NotRun.** `src/roles/descriptor.rs` is absent from `2187ba166dcc`; see [ACCESS-CONTROL-DESIGN.md](../../../ACCESS-CONTROL-DESIGN.md), pinned blob `06f06ecde6dd5876c8ed156ad322125b439cf7aa`, line 449.

Expose minimal authorized role info, without unrelated policy details or other scope names.

Acceptance: IA74-13 (NotRun): Scoped disclosure includes exactly two permitted fields while confidential linked records exist. Expected: Authorized recipients get only permitted values; errors, explanations and exported metadata disclose no restricted fields.
