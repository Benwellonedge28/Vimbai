# Ownership

This file owns security evidence binding for Platform Identity.

Exact planned placement: [pinned master](../../PLATFORM-IDENTITY-DESIGN.md) at source line 1221; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own economic subject relationships, tenant membership, security policy enforcement or Book access.

# Invariants

Planned module; absent at the pin. PLATFORM-IDENTITY-DESIGN.md line 1221 specifies src/authentication_evidence/security_evidence_binding.rs.

Required behavior: Pass authentication facts to final decision owner without substituting or duplicating decision authority.

Reconciliation rule: Historical evidence binding catalogue distinguishes opaque Identity observation reference from independent Security decision reference; presence of one does not prove the other.

# Integration

```text
qualified authentication or lifecycle evidence
   ↓
security evidence binding for Platform Identity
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

Historical case `IA74-10` (NotRun), exact verified [cross-Book acceptance catalogue](../../../books/PROFILE-ACCEPTANCE.md) line 1629; the separately specified module fixture verifies its own responsibility.

File-specific proposed acceptance (NotRun): Synthetic Identity observation I is available but no Security decision reference; evidence inventory displays I and decision unavailable.

IA74-10 (NotRun): Conditional rule returns compatibility allowed and an unsatisfied approval obligation. Expected: Keep existing response shape; qualified dispatch stays pending until satisfied current obligation and final Security decision.


---



### Revision 74: Security Evidence Binding For Platform Identity

**Planned; NotRun.** `src/authentication_evidence/security_evidence_binding.rs` is absent from `2187ba166dcc`; see [PLATFORM-IDENTITY-DESIGN.md](../../PLATFORM-IDENTITY-DESIGN.md), pinned blob `654aeb960978125dbedeb00ce7b143cac72e8053`, line 1221.

Pass authentication facts to final decision owner without substituting or duplicating decision authority.

Acceptance: IA74-10 (NotRun): Conditional rule returns compatibility allowed and an unsatisfied approval obligation. Expected: Keep existing response shape; qualified dispatch stays pending until satisfied current obligation and final Security decision.
