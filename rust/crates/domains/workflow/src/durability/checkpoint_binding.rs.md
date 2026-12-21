# Ownership

This file owns checkpoint binding for Workflow.

Exact owning design pin: [rust/crates/domains/workflow/WORKFLOW-DESIGN.md:2124](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/workflow/WORKFLOW-DESIGN.md#L2124).

# Does not own

This file does not own native scheduling infrastructure, credential issuance, financial posting or an external owner effect.

# Invariants

Planned module; absent at the pin. WORKFLOW-DESIGN.md line 2124 specifies src/durability/checkpoint_binding.rs.

Required behavior: Freeze source/branch/vote associations and version cut. Compare exact references during restore.

**File-specific invariant:** Checkpoint evidence descriptor preserves exact source process edition and marker, not actual durable write proof without associated receipt. This is inert proposed record metadata, not an actual operation or source migration.

# Integration

```text
authorised process definition and qualified participant or owner evidence
   ↓
checkpoint binding for Workflow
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

WA72-15 (NotRun): A recovery snapshot preserves row counts but swaps token, branch or approval linkage. Expected: Block activation and prove exact owner references, active revisions and custody of the original records.


---



### Revision 72: Checkpoint Binding For Workflow

**Planned; NotRun.** `src/durability/checkpoint_binding.rs` is absent from `2187ba166dcc`; see [WORKFLOW-DESIGN.md](../../WORKFLOW-DESIGN.md), pinned blob `e7c14bee03a3e730b84b5ff8c4a6ad4d7d3ad7d3`, line 2124.

Freeze source/branch/vote associations and version cut. Compare exact references during restore.

Acceptance: WA72-15 (NotRun): A recovery snapshot preserves row counts but swaps token, branch or approval linkage. Expected: Block activation and prove exact owner references, active revisions and custody of the original records.

**File-specific proposed acceptance (NotRun):** C1 marker M1 with independent receipt absent, C2 M2 with recorded receipt ref. Preserve distinct evidence states.

Original acceptance trace: `WA72-15`. This is design qualification only; execution and owner acceptance remain NotRun.
