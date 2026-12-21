# Ownership

This file owns action requirements for Automation.

Exact planned location: [pinned master](../../AUTOMATION-DESIGN.md) line 1047; design only, not implementation or execution evidence.

# Does not own

This file does not own general queue infrastructure, unrestricted network execution, authority grants or independent financial effects.

# Invariants

Planned module; absent at the pin. AUTOMATION-DESIGN.md line 1047 specifies src/actions/action_requirements.rs.

Required behavior: Disclose required provider capability, data scope and resources before eligible admission.

Reconciliation rule: Recorded requirement descriptions retain original action edition and independently observed qualification state.

# Integration

```text
authorised business trigger and scoped action evidence
   ↓
action requirements for Automation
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

Historical named case `WA72-12` (NotRun), verified [catalogue](../../../../platform/books/PROFILE-ACCEPTANCE.md) line 1587.

File-specific proposed acceptance (NotRun): Action A1 lists R1 and R2, only R1 has a supplied qualification observation; list both with R2 unknown.

WA72-12 (NotRun): New work exceeds configured concurrency or retry budget while independent Books continue. Expected: Apply declared queue/reject/catch-up policy within scope without losing intent or forcing unsafe mode.


---



### Revision 72: Action Requirements For Automation

**Planned; NotRun.** `src/actions/action_requirements.rs` is absent from `2187ba166dcc`; see [AUTOMATION-DESIGN.md](../../AUTOMATION-DESIGN.md), pinned blob `ddc339d1dfaad15b1b94989e4f9052ed4b577a0f`, line 1047.

Disclose required provider capability, data scope and resources before eligible admission.

Acceptance: WA72-12 (NotRun): New work exceeds configured concurrency or retry budget while independent Books continue. Expected: Apply declared queue/reject/catch-up policy within scope without losing intent or forcing unsafe mode.
