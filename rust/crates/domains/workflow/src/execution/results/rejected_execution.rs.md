# Ownership

This file owns rejected execution for Workflow.

Exact planned location: [pinned master](../../../WORKFLOW-DESIGN.md) line 1218; design only, not implementation or execution evidence.

# Does not own

This file does not own native scheduling infrastructure, credential issuance, financial posting or an external owner effect.

# Invariants

Planned module; absent at the pin. WORKFLOW-DESIGN.md line 1218 specifies src/execution/results/rejected_execution.rs.

Required behavior: Bind action rejection to request and permission decision version, without using other provider as unauthorized fallback.

Reconciliation rule: Rejected outcome is linked to exact submitted request edition and observed rejection, not later proposals.

# Integration

```text
authorised process definition and qualified participant or owner evidence
   ↓
rejected execution for Workflow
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

Historical named case `WA72-04` (NotRun), verified [catalogue](../../../../../platform/books/PROFILE-ACCEPTANCE.md) line 1579.

File-specific proposed acceptance (NotRun): Request revision 3 bears observed rejection; proposed revision 4 does not inherit that rejected outcome.

WA72-04 (NotRun): A journal draft changes after a reviewer vote and their authority is later revoked. Expected: Prior approval cannot authorize altered command or new authority revision. Preserve approval evidence and require current authority.


---



### Revision 72: Rejected Execution For Workflow

**Planned; NotRun.** `src/execution/results/rejected_execution.rs` is absent from `2187ba166dcc`; see [WORKFLOW-DESIGN.md](../../../WORKFLOW-DESIGN.md), pinned blob `e7c14bee03a3e730b84b5ff8c4a6ad4d7d3ad7d3`, line 1218.

Bind action rejection to request and permission decision version, without using other provider as unauthorized fallback.

Acceptance: WA72-04 (NotRun): A journal draft changes after a reviewer vote and their authority is later revoked. Expected: Prior approval cannot authorize altered command or new authority revision. Preserve approval evidence and require current authority.
