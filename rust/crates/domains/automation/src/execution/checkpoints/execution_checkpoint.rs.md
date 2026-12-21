# Ownership

This file owns execution checkpoint for Automation.

Exact owning design pin: [rust/crates/domains/automation/AUTOMATION-DESIGN.md:1278](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/automation/AUTOMATION-DESIGN.md#L1278).

# Does not own

This file does not own general queue infrastructure, unrestricted network execution, authority grants or independent financial effects.

# Invariants

Planned module; absent at the pin. AUTOMATION-DESIGN.md line 1278 specifies src/execution/checkpoints/execution_checkpoint.rs.

Required behavior: Persist run identity, compatible state revisions, receipt links and outstanding unknowns in one durable cut.

**File-specific invariant:** Checkpoint observation preserves exact run identity and source definition edition with explicit evidence marker, not a later effect or automatic resumption. This is inert proposed record metadata, not an actual operation or source migration.

# Integration

```text
authorised business trigger and scoped action evidence
   ↓
execution checkpoint for Automation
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

WA72-15 (NotRun): A recovery snapshot preserves row counts but swaps token, branch or approval linkage. Expected: Block activation and prove exact owner references, active revisions and custody of the original records.


---



### Revision 72: Execution Checkpoint For Automation

**Planned; NotRun.** `src/execution/checkpoints/execution_checkpoint.rs` is absent from `2187ba166dcc`; see [AUTOMATION-DESIGN.md](../../../AUTOMATION-DESIGN.md), pinned blob `ddc339d1dfaad15b1b94989e4f9052ed4b577a0f`, line 1278.

Persist run identity, compatible state revisions, receipt links and outstanding unknowns in one durable cut.

Acceptance: WA72-15 (NotRun): A recovery snapshot preserves row counts but swaps token, branch or approval linkage. Expected: Block activation and prove exact owner references, active revisions and custody of the original records.

**File-specific proposed acceptance (NotRun):** Checkpoints C1/R1/v1 and C2/R1/v2 preserve separate edition references; do not classify C1 as new edition checkpoint.

Original acceptance trace: `WA72-15`. This is design qualification only; execution and owner acceptance remain NotRun.
