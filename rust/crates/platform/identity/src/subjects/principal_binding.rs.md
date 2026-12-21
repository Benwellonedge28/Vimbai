# Ownership

This file owns principal binding for Platform Identity.

Exact planned placement: [pinned master](../../PLATFORM-IDENTITY-DESIGN.md) at source line 405; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own economic subject relationships, tenant membership, security policy enforcement or Book access.

# Invariants

Planned module; absent at the pin. PLATFORM-IDENTITY-DESIGN.md line 405 specifies src/subjects/principal_binding.rs.

Required behavior: Preserve explicit subject mapping and its role limitations; no relationship automatically grants permissions.

Reconciliation rule: Opaque subject mapping descriptor retains separately typed principal and subject links plus scope reference; mapping alone never evidences current permission.

# Integration

```text
qualified authentication or lifecycle evidence
   ↓
principal binding for Platform Identity
   ↓
authorised scope resolution and Security consumer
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

Historical case `IA74-04` (NotRun), exact verified [cross-Book acceptance catalogue](../../../books/PROFILE-ACCEPTANCE.md) line 1623; the separately specified module fixture verifies its own responsibility.

File-specific proposed acceptance (NotRun): Fixture mapping P→E exists with no permission record; catalogue shows mapping and current permission unverified.

IA74-04 (NotRun): An economic representative is verified but has no Book permission. Expected: The relationship is recorded; protected operations still require current Tenancy, Access Control and Security evidence.


---



### Revision 74: Principal Binding For Platform Identity

**Planned; NotRun.** `src/subjects/principal_binding.rs` is absent from `2187ba166dcc`; see [PLATFORM-IDENTITY-DESIGN.md](../../PLATFORM-IDENTITY-DESIGN.md), pinned blob `654aeb960978125dbedeb00ce7b143cac72e8053`, line 405.

Preserve explicit subject mapping and its role limitations; no relationship automatically grants permissions.

Acceptance: IA74-04 (NotRun): An economic representative is verified but has no Book permission. Expected: The relationship is recorded; protected operations still require current Tenancy, Access Control and Security evidence.
