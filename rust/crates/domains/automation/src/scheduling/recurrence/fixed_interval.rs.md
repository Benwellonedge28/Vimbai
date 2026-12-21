# Ownership

This file owns fixed interval for Automation.

Exact owning design pin: [rust/crates/domains/automation/AUTOMATION-DESIGN.md:853](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/automation/AUTOMATION-DESIGN.md#L853).

# Does not own

This file does not own general queue infrastructure, unrestricted network execution, authority grants or independent financial effects.

# Invariants

Planned module; absent at the pin. AUTOMATION-DESIGN.md line 853 specifies src/scheduling/recurrence/fixed_interval.rs.

Required behavior: Use defined anchor instant and checked duration, not local calendar day assumption.

**File-specific invariant:** Fixed interval descriptor records anchor reference, exact duration and declared unit separately from calendar-based recurrences. This contract confines the proposed fixture to inert record metadata, with no actions or source migration.

# Integration

```text
authorised business trigger and scoped action evidence
   ↓
fixed interval for Automation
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

WA72-08 (NotRun): Daylight-saving fall-back produces two same wall-clock times and a later blackout creates missed runs. Expected: Use configured fold and misfire rules under pinned zone/calendar version with stable occurrence IDs and bounded replay.


---



### Revision 72: Fixed Interval For Automation

**Planned; NotRun.** `src/scheduling/recurrence/fixed_interval.rs` is absent from `2187ba166dcc`; see [AUTOMATION-DESIGN.md](../../../AUTOMATION-DESIGN.md), pinned blob `ddc339d1dfaad15b1b94989e4f9052ed4b577a0f`, line 853.

Use defined anchor instant and checked duration, not local calendar day assumption.

Acceptance: WA72-08 (NotRun): Daylight-saving fall-back produces two same wall-clock times and a later blackout creates missed runs. Expected: Use configured fold and misfire rules under pinned zone/calendar version with stable occurrence IDs and bounded replay.

**File-specific proposed acceptance (NotRun):** Synthetic intervals 60 minutes and 1 calendar month preserve their different rule types, no occurrence scheduled.

Original acceptance trace: `WA72-08`. This is design qualification only; execution and owner acceptance remain NotRun.
