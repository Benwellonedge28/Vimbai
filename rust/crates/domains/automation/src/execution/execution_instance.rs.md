# Ownership

This file owns execution instance for Automation.

Exact owning design pin: [rust/crates/domains/automation/AUTOMATION-DESIGN.md:1243](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/automation/AUTOMATION-DESIGN.md#L1243).

# Does not own

This file does not own general queue infrastructure, unrestricted network execution, authority grants or independent financial effects.

# Invariants

Planned module; absent at the pin. AUTOMATION-DESIGN.md line 1243 specifies src/execution/execution_instance.rs.

Required behavior: Pin definition/version and authorized trigger facts. Active execution is never silently upgraded.

**File-specific invariant:** Execution-instance descriptor records source definition edition and run references, while preserving old edition during historical view. This contract confines the proposed fixture to inert record metadata, with no actions or source migration.

# Integration

```text
authorised business trigger and scoped action evidence
   ↓
execution instance for Automation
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



### Revision 72: Execution Instance For Automation

**Planned; NotRun.** `src/execution/execution_instance.rs` is absent from `2187ba166dcc`; see [AUTOMATION-DESIGN.md](../../AUTOMATION-DESIGN.md), pinned blob `ddc339d1dfaad15b1b94989e4f9052ed4b577a0f`, line 1243.

Pin definition/version and authorized trigger facts. Active execution is never silently upgraded.

Acceptance: WA72-09 (NotRun): Workflow revision changes while an old instance is waiting on a child run. Expected: Old instance pins old definition and safely resumes; incompatible migration requires explicit owner decision and history proof.

**File-specific proposed acceptance (NotRun):** I1 cites D1/v1, I2 cites D1/v2. Report both without silently rewriting the earlier edition.

Original acceptance trace: `WA72-09`. This is design qualification only; execution and owner acceptance remain NotRun.
