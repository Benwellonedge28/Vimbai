# Ownership

This file owns duplicate link detection for Platform Identity.

Exact planned placement: [pinned master](../../PLATFORM-IDENTITY-DESIGN.md) at source line 1516; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own economic subject relationships, tenant membership, security policy enforcement or Book access.

# Invariants

Planned module; absent at the pin. PLATFORM-IDENTITY-DESIGN.md line 1516 specifies src/account_linking/duplicate_link_detection.rs.

Required behavior: Same identity and exact payload returns prior record; conflicting scoped relationship needs qualified review.

Reconciliation rule: Historical duplicate-link review record distinguishes repeated identical scoped link reference from distinct opaque endpoints; equal labels alone are not duplicate evidence.

# Integration

```text
qualified authentication or lifecycle evidence
   ↓
duplicate link detection for Platform Identity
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

File-specific proposed acceptance (NotRun): Synthetic link observations L1 and L2 share display title but point to distinct opaque endpoints; audit inventory retains two records, while repeated L1 observation is attributed to original L1.

IA74-14 (NotRun): A role grant or external link request is replayed after durable write but the response was lost. Expected: Lookup original scoped operation and immutable digest, return prior result once, and reject materially different replay.


---



### Revision 74: Duplicate Link Detection For Platform Identity

**Planned; NotRun.** `src/account_linking/duplicate_link_detection.rs` is absent from `2187ba166dcc`; see [PLATFORM-IDENTITY-DESIGN.md](../../PLATFORM-IDENTITY-DESIGN.md), pinned blob `654aeb960978125dbedeb00ce7b143cac72e8053`, line 1516.

Same identity and exact payload returns prior record; conflicting scoped relationship needs qualified review.

Acceptance: IA74-14 (NotRun): A role grant or external link request is replayed after durable write but the response was lost. Expected: Lookup original scoped operation and immutable digest, return prior result once, and reject materially different replay.
