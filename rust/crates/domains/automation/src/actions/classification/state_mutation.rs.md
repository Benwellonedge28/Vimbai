# Ownership

This file owns state mutation for Automation.

Exact planned location: [pinned master](../../../AUTOMATION-DESIGN.md) line 1055; design only, not implementation or execution evidence.

# Does not own

This file does not own general queue infrastructure, unrestricted network execution, authority grants or independent financial effects.

# Invariants

Planned module; absent at the pin. AUTOMATION-DESIGN.md line 1055 specifies src/actions/classification/state_mutation.rs.

Required behavior: Treat storage changes separately from external effects and require explicit operation receipt and idempotency.

Reconciliation rule: Mutation classification retains supplied prior and proposed revision separately from an independently observed committed revision.

# Integration

```text
authorised business trigger and scoped action evidence
   ↓
state mutation for Automation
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

Historical named case `WA72-06` (NotRun), verified [catalogue](../../../../../platform/books/PROFILE-ACCEPTANCE.md) line 1581.

File-specific proposed acceptance (NotRun): M1 has prior V1 and proposed V2 but no commit receipt; report V1 prior and V2 proposed.

WA72-06 (NotRun): A cancelled workflow already dispatched an action whose reply was lost. Expected: Mark cancellation requested or partial/unknown as warranted. Do not claim rollback; reconcile committed results first.


---



### Revision 72: State Mutation For Automation

**Planned; NotRun.** `src/actions/classification/state_mutation.rs` is absent from `2187ba166dcc`; see [AUTOMATION-DESIGN.md](../../../AUTOMATION-DESIGN.md), pinned blob `ddc339d1dfaad15b1b94989e4f9052ed4b577a0f`, line 1055.

Treat storage changes separately from external effects and require explicit operation receipt and idempotency.

Acceptance: WA72-06 (NotRun): A cancelled workflow already dispatched an action whose reply was lost. Expected: Mark cancellation requested or partial/unknown as warranted. Do not claim rollback; reconcile committed results first.
