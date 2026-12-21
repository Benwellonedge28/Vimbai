# Ownership

This file owns uncertain participant for Workflow.

Exact owning design pin: [rust/crates/domains/workflow/WORKFLOW-DESIGN.md:1328](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/workflow/WORKFLOW-DESIGN.md#L1328).

# Does not own

This file does not own native scheduling infrastructure, credential issuance, financial posting or an external owner effect.

# Invariants

Planned module; absent at the pin. WORKFLOW-DESIGN.md line 1328 specifies src/sagas/recovery/uncertain_participant.rs.

Required behavior: Hold later dependent work pending original-participant receipt lookup.

**File-specific invariant:** An uncertain-participant observation names original operation and participant, not a retry decision or completed effect. This contract confines the proposed fixture to inert record metadata, with no actions or source migration.

# Integration

```text
authorised process definition and qualified participant or owner evidence
   ↓
uncertain participant for Workflow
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

WA72-01 (NotRun): A worker loses the reply after a qualified owner committed one action. Expected: Original operation lookup returns one receipt and one completion. Unavailable lookup remains unknown; never redrive under a fresh operation ID.


---



### Revision 72: Uncertain Participant For Workflow

**Planned; NotRun.** `src/sagas/recovery/uncertain_participant.rs` is absent from `2187ba166dcc`; see [WORKFLOW-DESIGN.md](../../../WORKFLOW-DESIGN.md), pinned blob `e7c14bee03a3e730b84b5ff8c4a6ad4d7d3ad7d3`, line 1328.

Hold later dependent work pending original-participant receipt lookup.

Acceptance: WA72-01 (NotRun): A worker loses the reply after a qualified owner committed one action. Expected: Original operation lookup returns one receipt and one completion. Unavailable lookup remains unknown; never redrive under a fresh operation ID.

**File-specific proposed acceptance (NotRun):** P2 operation O1 has unknown result; keep O1 evidence unresolved without replacement record.

Original acceptance trace: `WA72-01`. This is design qualification only; execution and owner acceptance remain NotRun.
