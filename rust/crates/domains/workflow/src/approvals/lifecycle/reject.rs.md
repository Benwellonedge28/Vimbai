# Ownership

This file owns reject for Workflow.

Exact owning design pin: [rust/crates/domains/workflow/WORKFLOW-DESIGN.md:963](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/workflow/WORKFLOW-DESIGN.md#L963).

# Does not own

This file does not own native scheduling infrastructure, credential issuance, financial posting or an external owner effect.

# Invariants

Planned module; absent at the pin. WORKFLOW-DESIGN.md line 963 specifies src/approvals/lifecycle/reject.rs.

Required behavior: Record rejected decision with approved disclosure scope; no new dispatch using old override.

**File-specific invariant:** Historical rejection observation preserves original review identity and source revision separately from actual business result. This is inert proposed record metadata, not an actual operation, permission decision or source migration.

# Integration

```text
authorised process definition and qualified participant or owner evidence
   ↓
reject for Workflow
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

WA72-04 (NotRun): A journal draft changes after a reviewer vote and their authority is later revoked. Expected: Prior approval cannot authorize altered command or new authority revision. Preserve approval evidence and require current authority.


---



### Revision 72: Reject For Workflow

**Planned; NotRun.** `src/approvals/lifecycle/reject.rs` is absent from `2187ba166dcc`; see [WORKFLOW-DESIGN.md](../../../WORKFLOW-DESIGN.md), pinned blob `e7c14bee03a3e730b84b5ff8c4a6ad4d7d3ad7d3`, line 963.

Record rejected decision with approved disclosure scope; no new dispatch using old override.

Acceptance: WA72-04 (NotRun): A journal draft changes after a reviewer vote and their authority is later revoked. Expected: Prior approval cannot authorize altered command or new authority revision. Preserve approval evidence and require current authority.

**File-specific proposed acceptance (NotRun):** Q1 rejected at v1, Q1/v2 has no decision. Retain earlier label and latest unresolved.

Original acceptance trace: `WA72-04`. This is design qualification only; execution and owner acceptance remain NotRun.
