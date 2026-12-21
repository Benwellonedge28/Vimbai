# Ownership

This file owns saga definition for Workflow.

Exact planned location: [pinned master](../../WORKFLOW-DESIGN.md) line 1305; design only, not implementation or execution evidence.

# Does not own

This file does not own native scheduling infrastructure, credential issuance, financial posting or an external owner effect.

# Invariants

Planned module; absent at the pin. WORKFLOW-DESIGN.md line 1305 specifies src/sagas/saga_definition.rs.

Required behavior: Declare participants, commitment boundaries, reversible effects and accountabilities without promising global ACID.

Reconciliation rule: Saga definition descriptor versions are independent of historical result identities.

# Integration

```text
authorised process definition and qualified participant or owner evidence
   ↓
saga definition for Workflow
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

Historical named case `WA72-07` (NotRun), verified [catalogue](../../../../platform/books/PROFILE-ACCEPTANCE.md) line 1582.

File-specific proposed acceptance (NotRun): Definition version S2 supersedes S1; historical R1 continues to reference S1.

WA72-07 (NotRun): Three saga participants commit; one reverses, one fails compensation, one is irreversible. Expected: Report only verified compensations, preserve residual effects and route authorised remediation; never erase accounting history.


---



### Revision 72: Saga Definition For Workflow

**Planned; NotRun.** `src/sagas/saga_definition.rs` is absent from `2187ba166dcc`; see [WORKFLOW-DESIGN.md](../../WORKFLOW-DESIGN.md), pinned blob `e7c14bee03a3e730b84b5ff8c4a6ad4d7d3ad7d3`, line 1305.

Declare participants, commitment boundaries, reversible effects and accountabilities without promising global ACID.

Acceptance: WA72-07 (NotRun): Three saga participants commit; one reverses, one fails compensation, one is irreversible. Expected: Report only verified compensations, preserve residual effects and route authorised remediation; never erase accounting history.
