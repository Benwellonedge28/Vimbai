# Ownership

This file owns duplicate occurrence for Automation.

Exact planned location: [pinned master](../../AUTOMATION-DESIGN.md) line 1521; design only, not implementation or execution evidence.

# Does not own

This file does not own general queue infrastructure, unrestricted network execution, authority grants or independent financial effects.

# Invariants

Planned module; absent at the pin. AUTOMATION-DESIGN.md line 1521 specifies src/idempotency/duplicate_occurrence.rs.

Required behavior: Same scoped original occurrence and digest returns existing run, not a second scheduled execution.

Reconciliation rule: A supplied duplicate observation preserves original occurrence identity and distinct observation IDs.

# Integration

```text
authorised business trigger and scoped action evidence
   ↓
duplicate occurrence for Automation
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

Historical named case `WA72-13` (NotRun), verified [catalogue](../../../../platform/books/PROFILE-ACCEPTANCE.md) line 1588.

File-specific proposed acceptance (NotRun): O1 is observed twice with D1/D2 record identities; report one occurrence and two historical observations.

WA72-13 (NotRun): Same trigger event replays and later its scoped key is reused with materially changed input. Expected: Return existing occurrence/receipt for same digest; conflicting input cannot reuse prior approval or produce new effect.


---



### Revision 72: Duplicate Occurrence For Automation

**Planned; NotRun.** `src/idempotency/duplicate_occurrence.rs` is absent from `2187ba166dcc`; see [AUTOMATION-DESIGN.md](../../AUTOMATION-DESIGN.md), pinned blob `ddc339d1dfaad15b1b94989e4f9052ed4b577a0f`, line 1521.

Same scoped original occurrence and digest returns existing run, not a second scheduled execution.

Acceptance: WA72-13 (NotRun): Same trigger event replays and later its scoped key is reused with materially changed input. Expected: Return existing occurrence/receipt for same digest; conflicting input cannot reuse prior approval or produce new effect.
