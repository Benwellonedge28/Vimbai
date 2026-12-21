# Ownership

This file owns step instance for Automation.

Exact owning design pin: [rust/crates/domains/automation/AUTOMATION-DESIGN.md:1262](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/automation/AUTOMATION-DESIGN.md#L1262).

# Does not own

This file does not own general queue infrastructure, unrestricted network execution, authority grants or independent financial effects.

# Invariants

Planned module; absent at the pin. AUTOMATION-DESIGN.md line 1262 specifies src/execution/steps/step_instance.rs.

Required behavior: Pin run/step identity plus action/version; repeated step occurrences retain their own stable logical ID.

**File-specific invariant:** Step instance references preserve definition step and edition alongside concrete instance identity. This contract confines the proposed fixture to inert record metadata, with no actions or source migration.

# Integration

```text
authorised business trigger and scoped action evidence
   ↓
step instance for Automation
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

WA72-09 (NotRun): Workflow revision changes while an old instance is waiting on a child run. Expected: Old instance pins old definition and safely resumes; incompatible migration requires explicit owner decision and history proof.


---



### Revision 72: Step Instance For Automation

**Planned; NotRun.** `src/execution/steps/step_instance.rs` is absent from `2187ba166dcc`; see [AUTOMATION-DESIGN.md](../../../AUTOMATION-DESIGN.md), pinned blob `ddc339d1dfaad15b1b94989e4f9052ed4b577a0f`, line 1262.

Pin run/step identity plus action/version; repeated step occurrences retain their own stable logical ID.

Acceptance: WA72-09 (NotRun): Workflow revision changes while an old instance is waiting on a child run. Expected: Old instance pins old definition and safely resumes; incompatible migration requires explicit owner decision and history proof.

**File-specific proposed acceptance (NotRun):** S1/v1 instance I1 and S1/v2 instance I2 remain two versioned records.

Original acceptance trace: `WA72-09`. This is design qualification only; execution and owner acceptance remain NotRun.
