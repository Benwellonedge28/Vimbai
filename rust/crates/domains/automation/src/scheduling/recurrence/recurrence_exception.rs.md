# Ownership

This file owns recurrence exception for Automation.

Exact planned location: [pinned master](../../../AUTOMATION-DESIGN.md) line 857; design only, not implementation or execution evidence.

# Does not own

This file does not own general queue infrastructure, unrestricted network execution, authority grants or independent financial effects.

# Invariants

Planned module; absent at the pin. AUTOMATION-DESIGN.md line 857 specifies src/scheduling/recurrence/recurrence_exception.rs.

Required behavior: Bind excluded or replacement occurrence to effective schedule revision and preserve historical reason.

Reconciliation rule: A recurrence exception descriptor retains its supplied date, recurrence edition and exception observation separately.

# Integration

```text
authorised business trigger and scoped action evidence
   ↓
recurrence exception for Automation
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

Historical named case `WA72-08` (NotRun), verified [catalogue](../../../../../platform/books/PROFILE-ACCEPTANCE.md) line 1583.

File-specific proposed acceptance (NotRun): Two synthetic recurrence editions list same date, only one has exception metadata; preserve edition-specific observations.

WA72-08 (NotRun): Daylight-saving fall-back produces two same wall-clock times and a later blackout creates missed runs. Expected: Use configured fold and misfire rules under pinned zone/calendar version with stable occurrence IDs and bounded replay.


---



### Revision 72: Recurrence Exception For Automation

**Planned; NotRun.** `src/scheduling/recurrence/recurrence_exception.rs` is absent from `2187ba166dcc`; see [AUTOMATION-DESIGN.md](../../../AUTOMATION-DESIGN.md), pinned blob `ddc339d1dfaad15b1b94989e4f9052ed4b577a0f`, line 857.

Bind excluded or replacement occurrence to effective schedule revision and preserve historical reason.

Acceptance: WA72-08 (NotRun): Daylight-saving fall-back produces two same wall-clock times and a later blackout creates missed runs. Expected: Use configured fold and misfire rules under pinned zone/calendar version with stable occurrence IDs and bounded replay.
