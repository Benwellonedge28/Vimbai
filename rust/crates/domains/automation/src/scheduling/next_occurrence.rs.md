# Ownership

This file owns next occurrence for Automation.

Exact owning design pin: [rust/crates/domains/automation/AUTOMATION-DESIGN.md:846](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/automation/AUTOMATION-DESIGN.md#L846).

# Does not own

This file does not own general queue infrastructure, unrestricted network execution, authority grants or independent financial effects.

# Invariants

Planned module; absent at the pin. AUTOMATION-DESIGN.md line 846 specifies src/scheduling/next_occurrence.rs.

Required behavior: Use pinned time zone data/revision and explicit boundary rules, distinguishing not scheduled from suspended.

**File-specific invariant:** Next-occurrence descriptor records candidate occurrence identity and referenced recurrence edition distinct from an admitted occurrence. This contract confines the proposed fixture to inert record metadata, with no actions or source migration.

# Integration

```text
authorised business trigger and scoped action evidence
   ↓
next occurrence for Automation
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



### Revision 72: Next Occurrence For Automation

**Planned; NotRun.** `src/scheduling/next_occurrence.rs` is absent from `2187ba166dcc`; see [AUTOMATION-DESIGN.md](../../AUTOMATION-DESIGN.md), pinned blob `ddc339d1dfaad15b1b94989e4f9052ed4b577a0f`, line 846.

Use pinned time zone data/revision and explicit boundary rules, distinguishing not scheduled from suspended.

Acceptance: WA72-08 (NotRun): Daylight-saving fall-back produces two same wall-clock times and a later blackout creates missed runs. Expected: Use configured fold and misfire rules under pinned zone/calendar version with stable occurrence IDs and bounded replay.

**File-specific proposed acceptance (NotRun):** Candidate O1 generated in test fixture with no admission observation; O2 with historical admission label. Retain distinct stages, nothing dispatched.

Original acceptance trace: `WA72-08`. This is design qualification only; execution and owner acceptance remain NotRun.
