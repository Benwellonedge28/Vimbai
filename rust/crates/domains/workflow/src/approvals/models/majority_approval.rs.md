# Ownership

This file owns majority approval for Workflow.

Exact owning design pin: [rust/crates/domains/workflow/WORKFLOW-DESIGN.md:942](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/workflow/WORKFLOW-DESIGN.md#L942).

# Does not own

This file does not own native scheduling infrastructure, credential issuance, financial posting or an external owner effect.

# Invariants

Planned module; absent at the pin. WORKFLOW-DESIGN.md line 942 specifies src/approvals/models/majority_approval.rs.

Required behavior: Compute threshold over pinned eligible population, not number of received messages; prevent repeat voter inflation.

**File-specific invariant:** Model descriptor preserves the declared majority-review methodology and associated baseline revision separately from historical vote/decision evidence; no tally or authority decision made. This is inert proposed record metadata, not an actual operation, permission decision or source migration.

# Integration

```text
authorised process definition and qualified participant or owner evidence
   ↓
majority approval for Workflow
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

WA72-16 (NotRun): A configured approval policy requires two distinct eligible votes but one actor submits twice and a deadline passes. Expected: Repeated vote contributes once, expiry prevents approval finalization, and expired evidence remains in history.


---



### Revision 72: Majority Approval For Workflow

**Planned; NotRun.** `src/approvals/models/majority_approval.rs` is absent from `2187ba166dcc`; see [WORKFLOW-DESIGN.md](../../../WORKFLOW-DESIGN.md), pinned blob `e7c14bee03a3e730b84b5ff8c4a6ad4d7d3ad7d3`, line 942.

Compute threshold over pinned eligible population, not number of received messages; prevent repeat voter inflation.

Acceptance: WA72-16 (NotRun): A configured approval policy requires two distinct eligible votes but one actor submits twice and a deadline passes. Expected: Repeated vote contributes once, expiry prevents approval finalization, and expired evidence remains in history.

**File-specific proposed acceptance (NotRun):** M1/v1 has declared method majority but vote records absent; M1/v2 has observed reply labels but no reviewed final outcome. Both stay unqualified.

Original acceptance trace: `WA72-16`. This is design qualification only; execution and owner acceptance remain NotRun.
