# Ownership

This file owns action output for Automation.

Exact planned location: [pinned master](../../AUTOMATION-DESIGN.md) line 1045; design only, not implementation or execution evidence.

# Does not own

This file does not own general queue infrastructure, unrestricted network execution, authority grants or independent financial effects.

# Invariants

Planned module; absent at the pin. AUTOMATION-DESIGN.md line 1045 specifies src/actions/action_output.rs.

Required behavior: Validate typed response and expected domain receipt; distinguish staging metadata from actual committed output.

Reconciliation rule: An observed output descriptor retains the original input identity and separately supplied output observation.

# Integration

```text
authorised business trigger and scoped action evidence
   ↓
action output for Automation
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

Historical named case `WA72-05` (NotRun), verified [catalogue](../../../../platform/books/PROFILE-ACCEPTANCE.md) line 1580.

File-specific proposed acceptance (NotRun): Input I1 exists, output unavailable; historical view must not invent an empty successful output.

WA72-05 (NotRun): An action returns HTTP 200 receipt of request but domain outcome is unconfirmed. Expected: Record Delivered/Pending, not applied or complete; obtain qualified receipt from owner before progressing.


---



### Revision 72: Action Output For Automation

**Planned; NotRun.** `src/actions/action_output.rs` is absent from `2187ba166dcc`; see [AUTOMATION-DESIGN.md](../../AUTOMATION-DESIGN.md), pinned blob `ddc339d1dfaad15b1b94989e4f9052ed4b577a0f`, line 1045.

Validate typed response and expected domain receipt; distinguish staging metadata from actual committed output.

Acceptance: WA72-05 (NotRun): An action returns HTTP 200 receipt of request but domain outcome is unconfirmed. Expected: Record Delivered/Pending, not applied or complete; obtain qualified receipt from owner before progressing.
