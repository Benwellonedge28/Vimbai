# Ownership

This file owns link history for Platform Identity.

Exact planned placement: [pinned master](../../PLATFORM-IDENTITY-DESIGN.md) at source line 1519; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own economic subject relationships, tenant membership, security policy enforcement or Book access.

# Invariants

Planned module; absent at the pin. PLATFORM-IDENTITY-DESIGN.md line 1519 specifies src/account_linking/link_history.rs.

Required behavior: Retain canonical source and target identities and immutable receipts across link corrections.

Reconciliation rule: Link history preserves predecessor and corrected endpoint references with immutable evidence association; later correction cannot rewrite former observations.

# Integration

```text
qualified authentication or lifecycle evidence
   ↓
link history for Platform Identity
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

Historical case `IA74-15` (NotRun), exact verified [cross-Book acceptance catalogue](../../../books/PROFILE-ACCEPTANCE.md) line 1634; the separately specified module fixture verifies its own responsibility.

File-specific proposed acceptance (NotRun): Synthetic correction changes link target B to C at revision 2; history displays old A→B revision 1 and corrected A→C revision 2 independently.

IA74-15 (NotRun): Migration keeps identity/assignment counts but swaps an issuer/subject, Book, or role endpoint. Expected: Block qualification by exact link and authority checks and retain original records readably.


---



### Revision 74: Link History For Platform Identity

**Planned; NotRun.** `src/account_linking/link_history.rs` is absent from `2187ba166dcc`; see [PLATFORM-IDENTITY-DESIGN.md](../../PLATFORM-IDENTITY-DESIGN.md), pinned blob `654aeb960978125dbedeb00ce7b143cac72e8053`, line 1519.

Retain canonical source and target identities and immutable receipts across link corrections.

Acceptance: IA74-15 (NotRun): Migration keeps identity/assignment counts but swaps an issuer/subject, Book, or role endpoint. Expected: Block qualification by exact link and authority checks and retain original records readably.
