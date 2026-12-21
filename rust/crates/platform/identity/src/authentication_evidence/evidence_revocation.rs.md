# Ownership

This file owns evidence revocation for Platform Identity.

Exact planned placement: [pinned master](../../PLATFORM-IDENTITY-DESIGN.md) at source line 1220; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own economic subject relationships, tenant membership, security policy enforcement or Book access.

# Invariants

Planned module; absent at the pin. PLATFORM-IDENTITY-DESIGN.md line 1220 specifies src/authentication_evidence/evidence_revocation.rs.

Required behavior: Preserve historic authentication facts but prevent them from satisfying future protective policy.

Reconciliation rule: Historical evidence status record distinguishes original observation and a later owner-reported revocation reference, retaining both editions for authorized audit.

# Integration

```text
qualified authentication or lifecycle evidence
   ↓
evidence revocation for Platform Identity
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

Historical case `IA74-02` (NotRun), exact verified [cross-Book acceptance catalogue](../../../books/PROFILE-ACCEPTANCE.md) line 1621; the separately specified module fixture verifies its own responsibility.

File-specific proposed acceptance (NotRun): Synthetic observation E at revision 1 and revocation-status reference V at revision 2 are independently listed; report preserves historical E and current owner status revoked.

IA74-02 (NotRun): An account is suspended while a legacy session is still within expiry. Expected: Qualified authorization rechecks current account/session evidence and blocks protected access; preserve legacy history.


---



### Revision 74: Evidence Revocation For Platform Identity

**Planned; NotRun.** `src/authentication_evidence/evidence_revocation.rs` is absent from `2187ba166dcc`; see [PLATFORM-IDENTITY-DESIGN.md](../../PLATFORM-IDENTITY-DESIGN.md), pinned blob `654aeb960978125dbedeb00ce7b143cac72e8053`, line 1220.

Preserve historic authentication facts but prevent them from satisfying future protective policy.

Acceptance: IA74-02 (NotRun): An account is suspended while a legacy session is still within expiry. Expected: Qualified authorization rechecks current account/session evidence and blocks protected access; preserve legacy history.
