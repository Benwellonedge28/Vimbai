# Ownership

This file owns link request for Platform Identity.

Exact planned placement: [pinned master](../../PLATFORM-IDENTITY-DESIGN.md) at source line 1509; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own economic subject relationships, tenant membership, security policy enforcement or Book access.

# Invariants

Planned module; absent at the pin. PLATFORM-IDENTITY-DESIGN.md line 1509 specifies src/account_linking/link_request.rs.

Required behavior: Bind intended pair, requester, purpose, expected versions and immutable operation digest.

Reconciliation rule: Historical link-request descriptor keeps intended opaque source/target references, purpose category and request revision independently of link result; no identity proof material is retained.

# Integration

```text
qualified authentication or lifecycle evidence
   ↓
link request for Platform Identity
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

Historical case `IA74-14` (NotRun), exact verified [cross-Book acceptance catalogue](../../../books/PROFILE-ACCEPTANCE.md) line 1633; the separately specified module fixture verifies its own responsibility.

File-specific proposed acceptance (NotRun): Synthetic request Q references A and B but no owner-reported link; audit catalogue shows requested pair A/B and link outcome unverified.

IA74-14 (NotRun): A role grant or external link request is replayed after durable write but the response was lost. Expected: Lookup original scoped operation and immutable digest, return prior result once, and reject materially different replay.


---



### Revision 74: Link Request For Platform Identity

**Planned; NotRun.** `src/account_linking/link_request.rs` is absent from `2187ba166dcc`; see [PLATFORM-IDENTITY-DESIGN.md](../../PLATFORM-IDENTITY-DESIGN.md), pinned blob `654aeb960978125dbedeb00ce7b143cac72e8053`, line 1509.

Bind intended pair, requester, purpose, expected versions and immutable operation digest.

Acceptance: IA74-14 (NotRun): A role grant or external link request is replayed after durable write but the response was lost. Expected: Lookup original scoped operation and immutable digest, return prior result once, and reject materially different replay.
