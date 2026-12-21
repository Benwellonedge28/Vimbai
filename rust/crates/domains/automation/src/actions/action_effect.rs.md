# Ownership

This file owns action effect for Automation.

Exact planned location: [pinned master](../../AUTOMATION-DESIGN.md) line 1046; design only, not implementation or execution evidence.

# Does not own

This file does not own general queue infrastructure, unrestricted network execution, authority grants or independent financial effects.

# Invariants

Planned module; absent at the pin. AUTOMATION-DESIGN.md line 1046 specifies src/actions/action_effect.rs.

Required behavior: Classify expected, observed and independently confirmed effects. Cancellation request doesn't undo confirmed effect.

Reconciliation rule: An independently supplied observed effect remains distinct from a requested effect label.

# Integration

```text
authorised business trigger and scoped action evidence
   ↓
action effect for Automation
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

Historical named case `WA72-06` (NotRun), verified [catalogue](../../../../platform/books/PROFILE-ACCEPTANCE.md) line 1581.

File-specific proposed acceptance (NotRun): Historical record A1 has intended effect label and no independent receipt; display intent only and observed effect unknown.

WA72-06 (NotRun): A cancelled workflow already dispatched an action whose reply was lost. Expected: Mark cancellation requested or partial/unknown as warranted. Do not claim rollback; reconcile committed results first.


---



### Revision 72: Action Effect For Automation

**Planned; NotRun.** `src/actions/action_effect.rs` is absent from `2187ba166dcc`; see [AUTOMATION-DESIGN.md](../../AUTOMATION-DESIGN.md), pinned blob `ddc339d1dfaad15b1b94989e4f9052ed4b577a0f`, line 1046.

Classify expected, observed and independently confirmed effects. Cancellation request doesn't undo confirmed effect.

Acceptance: WA72-06 (NotRun): A cancelled workflow already dispatched an action whose reply was lost. Expected: Mark cancellation requested or partial/unknown as warranted. Do not claim rollback; reconcile committed results first.
