# Ownership

This file owns account link for Platform Identity.

Exact planned placement: [pinned master](../../PLATFORM-IDENTITY-DESIGN.md) at source line 1508; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own economic subject relationships, tenant membership, security policy enforcement or Book access.

# Invariants

Planned module; absent at the pin. PLATFORM-IDENTITY-DESIGN.md line 1508 specifies src/account_linking/account_link.rs.

Required behavior: Record explicit issuer/subject relationship with qualified evidence and scoped history; no auto-link by email.

Reconciliation rule: Historical link record stores opaque issuer and subject pair, evidence reference and effective scope independently of display label.

# Integration

```text
qualified authentication or lifecycle evidence
   ↓
account link for Platform Identity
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

Historical case `IA74-03` (NotRun), exact verified [cross-Book acceptance catalogue](../../../books/PROFILE-ACCEPTANCE.md) line 1622; the separately specified module fixture verifies its own responsibility.

File-specific proposed acceptance (NotRun): Synthetic A and B share display label but no linking observation exists; administrative history shows distinct identities and no recorded link.

IA74-03 (NotRun): Identity source presents two distinct issuer/subject pairs with matching display email. Expected: No automatic account linking. Only qualified scoped evidence can approve a link, and original subjects remain attributable.


---



### Revision 74: Account Link For Platform Identity

**Planned; NotRun.** `src/account_linking/account_link.rs` is absent from `2187ba166dcc`; see [PLATFORM-IDENTITY-DESIGN.md](../../PLATFORM-IDENTITY-DESIGN.md), pinned blob `654aeb960978125dbedeb00ce7b143cac72e8053`, line 1508.

Record explicit issuer/subject relationship with qualified evidence and scoped history; no auto-link by email.

Acceptance: IA74-03 (NotRun): Identity source presents two distinct issuer/subject pairs with matching display email. Expected: No automatic account linking. Only qualified scoped evidence can approve a link, and original subjects remain attributable.
