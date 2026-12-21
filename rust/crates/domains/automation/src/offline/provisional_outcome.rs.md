# Ownership

This file owns provisional outcome for Automation.

Exact planned location: [pinned master](../../AUTOMATION-DESIGN.md) line 2425; design only, not implementation or execution evidence.

# Does not own

This file does not own general queue infrastructure, unrestricted network execution, authority grants or independent financial effects.

# Invariants

Planned module; absent at the pin. AUTOMATION-DESIGN.md line 2425 specifies src/offline/provisional_outcome.rs.

Required behavior: Attach exact local evidence and status independently of owner-validated effects.

Reconciliation rule: Offline provisional record remains labelled provisional independently of later authoritative observation.

# Integration

```text
authorised business trigger and scoped action evidence
   ↓
provisional outcome for Automation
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

Historical named case `WA72-11` (NotRun), verified [catalogue](../../../../platform/books/PROFILE-ACCEPTANCE.md) line 1586.

File-specific proposed acceptance (NotRun): An offline draft D1 and unrelated confirmed outcome R2 share amount; D1 remains provisional.

WA72-11 (NotRun): An offline participant completes a draft under authority later revoked while disconnected. Expected: Preserve local work yet block protected dispatch until current authority and version are qualified.


---



### Revision 72: Provisional Outcome For Automation

**Planned; NotRun.** `src/offline/provisional_outcome.rs` is absent from `2187ba166dcc`; see [AUTOMATION-DESIGN.md](../../AUTOMATION-DESIGN.md), pinned blob `ddc339d1dfaad15b1b94989e4f9052ed4b577a0f`, line 2425.

Attach exact local evidence and status independently of owner-validated effects.

Acceptance: WA72-11 (NotRun): An offline participant completes a draft under authority later revoked while disconnected. Expected: Preserve local work yet block protected dispatch until current authority and version are qualified.
