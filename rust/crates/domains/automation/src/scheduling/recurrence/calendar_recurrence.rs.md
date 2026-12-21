# Ownership

This file owns calendar recurrence for Automation.

Exact owning design pin: [rust/crates/domains/automation/AUTOMATION-DESIGN.md:854](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/automation/AUTOMATION-DESIGN.md#L854).

# Does not own

This file does not own general queue infrastructure, unrestricted network execution, authority grants or independent financial effects.

# Invariants

Planned module; absent at the pin. AUTOMATION-DESIGN.md line 854 specifies src/scheduling/recurrence/calendar_recurrence.rs.

Required behavior: Resolve calendar dates under explicit named zone and fold/gap policies; preserve version across replay.

**File-specific invariant:** Calendar recurrence metadata preserves declared interval/calendar rule kind and configuration edition, not execution occurrence status. This contract confines the proposed fixture to inert record metadata, with no actions or source migration.

# Integration

```text
authorised business trigger and scoped action evidence
   ↓
calendar recurrence for Automation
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



### Revision 72: Calendar Recurrence For Automation

**Planned; NotRun.** `src/scheduling/recurrence/calendar_recurrence.rs` is absent from `2187ba166dcc`; see [AUTOMATION-DESIGN.md](../../../AUTOMATION-DESIGN.md), pinned blob `ddc339d1dfaad15b1b94989e4f9052ed4b577a0f`, line 854.

Resolve calendar dates under explicit named zone and fold/gap policies; preserve version across replay.

Acceptance: WA72-08 (NotRun): Daylight-saving fall-back produces two same wall-clock times and a later blackout creates missed runs. Expected: Use configured fold and misfire rules under pinned zone/calendar version with stable occurrence IDs and bounded replay.

**File-specific proposed acceptance (NotRun):** A monthly descriptor and a yearly descriptor both have same source label; retain distinct rule kinds and no generated occurrence.

Original acceptance trace: `WA72-08`. This is design qualification only; execution and owner acceptance remain NotRun.
