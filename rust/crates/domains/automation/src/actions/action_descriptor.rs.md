# Ownership

This file owns action descriptor for Automation.

Exact planned location: [pinned master](../../AUTOMATION-DESIGN.md) line 1040; design only, not implementation or execution evidence.

# Does not own

This file does not own general queue infrastructure, unrestricted network execution, authority grants or independent financial effects.

# Invariants

Planned module; absent at the pin. AUTOMATION-DESIGN.md line 1040 specifies src/actions/action_descriptor.rs.

Required behavior: Expose minimum schema and capability metadata needed for authorized selection, not projected secrets or raw records.

Reconciliation rule: Action descriptor exposes declared type and version without exposing payload or implying authorization.

# Integration

```text
authorised business trigger and scoped action evidence
   ↓
action descriptor for Automation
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

Historical named case `WA72-14` (NotRun), verified [catalogue](../../../../platform/books/PROFILE-ACCEPTANCE.md) line 1589.

File-specific proposed acceptance (NotRun): Descriptor A1 and observed receipt R2 point to different actions; report mismatch and no accepted effect.

WA72-14 (NotRun): Report viewer has access to one Book but checkpoint/evidence links contain protected data from another. Expected: Export authorized minimal scope only. No leakage in error reason, receipts, queues or manifest.


---



### Revision 72: Action Descriptor For Automation

**Planned; NotRun.** `src/actions/action_descriptor.rs` is absent from `2187ba166dcc`; see [AUTOMATION-DESIGN.md](../../AUTOMATION-DESIGN.md), pinned blob `ddc339d1dfaad15b1b94989e4f9052ed4b577a0f`, line 1040.

Expose minimum schema and capability metadata needed for authorized selection, not projected secrets or raw records.

Acceptance: WA72-14 (NotRun): Report viewer has access to one Book but checkpoint/evidence links contain protected data from another. Expected: Export authorized minimal scope only. No leakage in error reason, receipts, queues or manifest.
