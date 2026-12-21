# Ownership

This file owns concurrency scope for Automation.

Exact planned location: [pinned master](../../AUTOMATION-DESIGN.md) line 1490; design only, not implementation or execution evidence.

# Does not own

This file does not own general queue infrastructure, unrestricted network execution, authority grants or independent financial effects.

# Invariants

Planned module; absent at the pin. AUTOMATION-DESIGN.md line 1490 specifies src/concurrency/concurrency_scope.rs.

Required behavior: Account independently by Book, action family and protected resource scope; avoid unscoped global suppression.

Reconciliation rule: The scope descriptor records distinct resource scope identities and observed revision, not a scheduler decision.

# Integration

```text
authorised business trigger and scoped action evidence
   ↓
concurrency scope for Automation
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

File-specific proposed acceptance (NotRun): Two similarly labelled scopes S1 and S2 reference separate synthetic resources; preserve both IDs.

WA72-12 (NotRun): New work exceeds configured concurrency or retry budget while independent Books continue. Expected: Apply declared queue/reject/catch-up policy within scope without losing intent or forcing unsafe mode.


---



### Revision 72: Concurrency Scope For Automation

**Planned; NotRun.** `src/concurrency/concurrency_scope.rs` is absent from `2187ba166dcc`; see [AUTOMATION-DESIGN.md](../../AUTOMATION-DESIGN.md), pinned blob `ddc339d1dfaad15b1b94989e4f9052ed4b577a0f`, line 1490.

Account independently by Book, action family and protected resource scope; avoid unscoped global suppression.

Acceptance: WA72-12 (NotRun): New work exceeds configured concurrency or retry budget while independent Books continue. Expected: Apply declared queue/reject/catch-up policy within scope without losing intent or forcing unsafe mode.
