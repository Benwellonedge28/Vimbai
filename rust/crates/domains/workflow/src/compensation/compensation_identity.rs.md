# Ownership

This file owns compensation identity for Workflow.

Exact planned location: [pinned master](../../WORKFLOW-DESIGN.md) line 1349; design only, not implementation or execution evidence.

# Does not own

This file does not own native scheduling infrastructure, credential issuance, financial posting or an external owner effect.

# Invariants

Planned module; absent at the pin. WORKFLOW-DESIGN.md line 1349 specifies src/compensation/compensation_identity.rs.

Required behavior: Use a stable separate compensation key linked to original effect. Retries cannot create a second reversal.

Reconciliation rule: An opaque compensation record has its own identity distinct from the original historical effect reference.

# Integration

```text
authorised process definition and qualified participant or owner evidence
   ↓
compensation identity for Workflow
   ↓
authorised process coordinator or independent domain owner
```

# Scalability

No semantic limit is imposed on qualified workflow instances, occurrences or retained receipts. Page by stable scope and enforce explicit memory and work budgets.

# Determinism

Freeze scope, workflow cut, versions, owner evidence and stable ordering. Use exact amounts and versioned rounding or conversion policy.

# Resource safety

Safe Rust only. Use checked resources and bounded pages. Cancellation must preserve prior authoritative effects and their receipts.

# Errors

Distinguish validation, unauthorized scope, conflict, insufficient capacity, unsupported and unknown outcome. Do not expose protected details or infer success from missing evidence.

# Serialization

Version persisted or exchanged evidence. Bind scope, definition and step identity, receipt type, revision and original operation reference. Do not serialize credentials; transient state has no independent wire format.

# Testing

Historical named case `WA72-13` (NotRun), verified [catalogue](../../../../platform/books/PROFILE-ACCEPTANCE.md) line 1588.

File-specific proposed acceptance (NotRun): Original effect E1 and compensation record C1 exist without outcome evidence; report both and compensation unknown.

WA72-13 (NotRun): Same trigger event replays and later its scoped key is reused with materially changed input. Expected: Return existing occurrence/receipt for same digest; conflicting input cannot reuse prior approval or produce new effect.


---



### Revision 72: Compensation Identity For Workflow

**Planned; NotRun.** `src/compensation/compensation_identity.rs` is absent from `2187ba166dcc`; see [WORKFLOW-DESIGN.md](../../WORKFLOW-DESIGN.md), pinned blob `e7c14bee03a3e730b84b5ff8c4a6ad4d7d3ad7d3`, line 1349.

Use a stable separate compensation key linked to original effect. Retries cannot create a second reversal.

Acceptance: WA72-13 (NotRun): Same trigger event replays and later its scoped key is reused with materially changed input. Expected: Return existing occurrence/receipt for same digest; conflicting input cannot reuse prior approval or produce new effect.
