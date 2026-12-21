# Ownership

This file owns fencing binding for Workflow.

Exact owning design pin: [rust/crates/domains/workflow/WORKFLOW-DESIGN.md:2092](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/workflow/WORKFLOW-DESIGN.md#L2092).

# Does not own

This file does not own native scheduling infrastructure, credential issuance, financial posting or an external owner effect.

# Invariants

Planned module; absent at the pin. WORKFLOW-DESIGN.md line 2092 specifies src/concurrency/fencing_binding.rs.

Required behavior: Use Runtime/shared store fencing and owner validation before applying result, especially after takeover.

**File-specific invariant:** Fencing evidence observation retains opaque claim reference and expected/observed edition separately from ownership, control or token generation. Acceptance uses only inert synthetic records, never actual network, authority change, business effects or source migration.

# Integration

```text
authorised process definition and qualified participant or owner evidence
   ↓
fencing binding for Workflow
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

WA72-02 (NotRun): Two workers race to execute the same occurrence and one later loses its lease. Expected: One logical owner effect; expired worker cannot update the current checkpoint. A lease alone doesn't qualify outcome.


---



### Revision 72: Fencing Binding For Workflow

**Planned; NotRun.** `src/concurrency/fencing_binding.rs` is absent from `2187ba166dcc`; see [WORKFLOW-DESIGN.md](../../WORKFLOW-DESIGN.md), pinned blob `e7c14bee03a3e730b84b5ff8c4a6ad4d7d3ad7d3`, line 2092.

Use Runtime/shared store fencing and owner validation before applying result, especially after takeover.

Acceptance: WA72-02 (NotRun): Two workers race to execute the same occurrence and one later loses its lease. Expected: One logical owner effect; expired worker cannot update the current checkpoint. A lease alone doesn't qualify outcome.

**File-specific proposed acceptance (NotRun):** Claim C1 observed v1 against expected v2; report mismatch, no state transition or worker action.

Original acceptance trace: `WA72-02`. This is design qualification only; execution and owner acceptance remain NotRun.
