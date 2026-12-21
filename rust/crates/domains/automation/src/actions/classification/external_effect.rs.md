# Ownership

This file owns external effect for Automation.

Exact planned location: [pinned master](../../../AUTOMATION-DESIGN.md) line 1057; design only, not implementation or execution evidence.

# Does not own

This file does not own general queue infrastructure, unrestricted network execution, authority grants or independent financial effects.

# Invariants

Planned module; absent at the pin. AUTOMATION-DESIGN.md line 1057 specifies src/actions/classification/external_effect.rs.

Required behavior: Require approved destination and typed transport outcome, maintaining pending until independently qualified.

Reconciliation rule: An external-effect classification is descriptive and not independent evidence that an outside action occurred.

# Integration

```text
authorised business trigger and scoped action evidence
   ↓
external effect for Automation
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

Historical named case `WA72-05` (NotRun), verified [catalogue](../../../../../platform/books/PROFILE-ACCEPTANCE.md) line 1580.

File-specific proposed acceptance (NotRun): E1 labelled external effect but no observation; display category only, no dispatch.

WA72-05 (NotRun): An action returns HTTP 200 receipt of request but domain outcome is unconfirmed. Expected: Record Delivered/Pending, not applied or complete; obtain qualified receipt from owner before progressing.


---



### Revision 72: External Effect For Automation

**Planned; NotRun.** `src/actions/classification/external_effect.rs` is absent from `2187ba166dcc`; see [AUTOMATION-DESIGN.md](../../../AUTOMATION-DESIGN.md), pinned blob `ddc339d1dfaad15b1b94989e4f9052ed4b577a0f`, line 1057.

Require approved destination and typed transport outcome, maintaining pending until independently qualified.

Acceptance: WA72-05 (NotRun): An action returns HTTP 200 receipt of request but domain outcome is unconfirmed. Expected: Record Delivered/Pending, not applied or complete; obtain qualified receipt from owner before progressing.
