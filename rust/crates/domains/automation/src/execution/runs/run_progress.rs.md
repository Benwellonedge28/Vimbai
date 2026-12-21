# Ownership

This file owns run progress for Automation.

Exact owning design pin: [rust/crates/domains/automation/AUTOMATION-DESIGN.md:1255](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/automation/AUTOMATION-DESIGN.md#L1255).

# Does not own

This file does not own general queue infrastructure, unrestricted network execution, authority grants or independent financial effects.

# Invariants

Planned module; absent at the pin. AUTOMATION-DESIGN.md line 1255 specifies src/execution/runs/run_progress.rs.

Required behavior: Advance only with completed dependency obligations and canonical step receipts.

**File-specific invariant:** Progress observation records exact completed step-instance evidence set and declared expected set independently. This contract confines the proposed fixture to inert record metadata, with no actions or source migration.

# Integration

```text
authorised business trigger and scoped action evidence
   ↓
run progress for Automation
   ↓
authorised runtime and domain-effect consumer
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

WA72-03 (NotRun): Two required parallel branches finish together, including a duplicate receipt. Expected: Both distinct branch obligations count once, the join activates once, and unmatched/late receipts remain attributable.


---



### Revision 72: Run Progress For Automation

**Planned; NotRun.** `src/execution/runs/run_progress.rs` is absent from `2187ba166dcc`; see [AUTOMATION-DESIGN.md](../../../AUTOMATION-DESIGN.md), pinned blob `ddc339d1dfaad15b1b94989e4f9052ed4b577a0f`, line 1255.

Advance only with completed dependency obligations and canonical step receipts.

Acceptance: WA72-03 (NotRun): Two required parallel branches finish together, including a duplicate receipt. Expected: Both distinct branch obligations count once, the join activates once, and unmatched/late receipts remain attributable.

**File-specific proposed acceptance (NotRun):** Expected I1,I2 while observed I1,I3; neither equal count nor I3 label qualifies I2.

Original acceptance trace: `WA72-03`. This is design qualification only; execution and owner acceptance remain NotRun.
