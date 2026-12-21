# Ownership

This file owns economic identity reference for Platform Identity.

Exact planned placement: [pinned master](../../PLATFORM-IDENTITY-DESIGN.md) at source line 1515; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own economic subject relationships, tenant membership, security policy enforcement or Book access.

# Invariants

Planned module; absent at the pin. PLATFORM-IDENTITY-DESIGN.md line 1515 specifies src/account_linking/economic_identity_reference.rs.

Required behavior: Keep optional typed economic association outside authentication proof and Book access.

Reconciliation rule: Typed economic association reference remains distinct from platform principal metadata and does not certify Book membership or authority.

# Integration

```text
qualified authentication or lifecycle evidence
   ↓
economic identity reference for Platform Identity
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

File-specific proposed acceptance (NotRun): Synthetic P references economic E with no Book membership observation; catalogue reports one association and no confirmed membership.

IA74-04 (NotRun): An economic representative is verified but has no Book permission. Expected: The relationship is recorded; protected operations still require current Tenancy, Access Control and Security evidence.


---



### Revision 74: Economic Identity Reference For Platform Identity

**Planned; NotRun.** `src/account_linking/economic_identity_reference.rs` is absent from `2187ba166dcc`; see [PLATFORM-IDENTITY-DESIGN.md](../../PLATFORM-IDENTITY-DESIGN.md), pinned blob `654aeb960978125dbedeb00ce7b143cac72e8053`, line 1515.

Keep optional typed economic association outside authentication proof and Book access.

Acceptance: IA74-04 (NotRun): An economic representative is verified but has no Book permission. Expected: The relationship is recorded; protected operations still require current Tenancy, Access Control and Security evidence.
