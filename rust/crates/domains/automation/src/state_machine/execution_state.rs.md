# Ownership

This file owns execution state for Automation.

Exact owning design pin: [rust/crates/domains/automation/AUTOMATION-DESIGN.md:1293](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/automation/AUTOMATION-DESIGN.md#L1293).

# Does not own

This file does not own general queue infrastructure, unrestricted network execution, authority grants or independent financial effects.

# Invariants

Planned module; absent at the pin. AUTOMATION-DESIGN.md line 1293 specifies src/state_machine/execution_state.rs.

Required behavior: Represent draft, pending, running, cancelled, partial, unknown and completed based on independently sourced evidence.

**File-specific invariant:** Execution state observation names exact run identity and current source record revision without creating a transition. This is inert proposed record metadata, not an actual operation or source migration.

# Integration

```text
authorised business trigger and scoped action evidence
   ↓
execution state for Automation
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

WA72-05 (NotRun): An action returns HTTP 200 receipt of request but domain outcome is unconfirmed. Expected: Record Delivered/Pending, not applied or complete; obtain qualified receipt from owner before progressing.


---



### Revision 72: Execution State For Automation

**Planned; NotRun.** `src/state_machine/execution_state.rs` is absent from `2187ba166dcc`; see [AUTOMATION-DESIGN.md](../../AUTOMATION-DESIGN.md), pinned blob `ddc339d1dfaad15b1b94989e4f9052ed4b577a0f`, line 1293.

Represent draft, pending, running, cancelled, partial, unknown and completed based on independently sourced evidence.

Acceptance: WA72-05 (NotRun): An action returns HTTP 200 receipt of request but domain outcome is unconfirmed. Expected: Record Delivered/Pending, not applied or complete; obtain qualified receipt from owner before progressing.

**File-specific proposed acceptance (NotRun):** R1/v1 Pending and R1/v2 Running preserve historical states; no new transition record.

Original acceptance trace: `WA72-05`. This is design qualification only; execution and owner acceptance remain NotRun.
