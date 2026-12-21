# Ownership

This file owns due work for Automation.

Exact owning design pin: [rust/crates/domains/automation/AUTOMATION-DESIGN.md:845](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/automation/AUTOMATION-DESIGN.md#L845).

# Does not own

This file does not own general queue infrastructure, unrestricted network execution, authority grants or independent financial effects.

# Invariants

Planned module; absent at the pin. AUTOMATION-DESIGN.md line 845 specifies src/scheduling/due_work.rs.

Required behavior: Page eligible due occurrences within scope and configured admission budgets; require qualified clock reading.

**File-specific invariant:** Due-work descriptor relates a declared occurrence and schedule edition to historical classification, not a task initiation. This is inert proposed record metadata, not an actual operation or source migration.

# Integration

```text
authorised business trigger and scoped action evidence
   ↓
due work for Automation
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

WA72-12 (NotRun): New work exceeds configured concurrency or retry budget while independent Books continue. Expected: Apply declared queue/reject/catch-up policy within scope without losing intent or forcing unsafe mode.


---



### Revision 72: Due Work For Automation

**Planned; NotRun.** `src/scheduling/due_work.rs` is absent from `2187ba166dcc`; see [AUTOMATION-DESIGN.md](../../AUTOMATION-DESIGN.md), pinned blob `ddc339d1dfaad15b1b94989e4f9052ed4b577a0f`, line 845.

Page eligible due occurrences within scope and configured admission budgets; require qualified clock reading.

Acceptance: WA72-12 (NotRun): New work exceeds configured concurrency or retry budget while independent Books continue. Expected: Apply declared queue/reject/catch-up policy within scope without losing intent or forcing unsafe mode.

**File-specific proposed acceptance (NotRun):** Occurrence O1 due label and O2 unknown retain distinct records; no tasks are scheduled.

Original acceptance trace: `WA72-12`. This is design qualification only; execution and owner acceptance remain NotRun.
