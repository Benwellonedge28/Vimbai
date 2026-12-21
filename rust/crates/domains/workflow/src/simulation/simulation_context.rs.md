# Ownership

This file owns simulation context for Workflow.

Exact planned location: [pinned master](../../WORKFLOW-DESIGN.md) line 2321; design only, not implementation or execution evidence.

# Does not own

This file does not own native scheduling infrastructure, credential issuance, financial posting or an external owner effect.

# Invariants

Planned module; absent at the pin. WORKFLOW-DESIGN.md line 2321 specifies src/simulation/simulation_context.rs.

Required behavior: Bind fixture inputs and simulated ports with least scope. Exclude production clients and write credentials.

Reconciliation rule: Simulation context explicitly distinguishes fixture input from separately recorded production evidence.

# Integration

```text
authorised process definition and qualified participant or owner evidence
   ↓
simulation context for Workflow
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

Historical named case `WA72-10` (NotRun), verified [catalogue](../../../../platform/books/PROFILE-ACCEPTANCE.md) line 1585.

File-specific proposed acceptance (NotRun): Synthetic context C1 shares name with actual C2; no substitution or production result creation.

WA72-10 (NotRun): A simulated plan includes domain dispatch, an approval and a notification. Expected: Simulation uses fixture ports, no real external effects, and creates no production approval or financial receipt.


---



### Revision 72: Simulation Context For Workflow

**Planned; NotRun.** `src/simulation/simulation_context.rs` is absent from `2187ba166dcc`; see [WORKFLOW-DESIGN.md](../../WORKFLOW-DESIGN.md), pinned blob `e7c14bee03a3e730b84b5ff8c4a6ad4d7d3ad7d3`, line 2321.

Bind fixture inputs and simulated ports with least scope. Exclude production clients and write credentials.

Acceptance: WA72-10 (NotRun): A simulated plan includes domain dispatch, an approval and a notification. Expected: Simulation uses fixture ports, no real external effects, and creates no production approval or financial receipt.
