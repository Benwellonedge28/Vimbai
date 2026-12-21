# Ownership

This file owns uncertain outcome for Automation.

Exact planned location: [pinned master](../../AUTOMATION-DESIGN.md) line 1691; design only, not implementation or execution evidence.

# Does not own

This file does not own general queue infrastructure, unrestricted network execution, authority grants or independent financial effects.

# Invariants

Planned module; absent at the pin. AUTOMATION-DESIGN.md line 1691 specifies src/reconciliation/uncertain_outcome.rs.

Required behavior: Retain source, next reevaluation policy and blocked actions without new logical key or automatic undo.

Reconciliation rule: Uncertain recorded outcome preserves original identity and never creates a newly confirmed receipt on inference.

# Integration

```text
authorised business trigger and scoped action evidence
   ↓
uncertain outcome for Automation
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

Historical named case `WA72-01` (NotRun), verified [catalogue](../../../../platform/books/PROFILE-ACCEPTANCE.md) line 1576.

File-specific proposed acceptance (NotRun): Missing receipt for O1 leaves O1 unresolved even if a similarly labelled O2 receipt exists.

WA72-01 (NotRun): A worker loses the reply after a qualified owner committed one action. Expected: Original operation lookup returns one receipt and one completion. Unavailable lookup remains unknown; never redrive under a fresh operation ID.


---



### Revision 72: Uncertain Outcome For Automation

**Planned; NotRun.** `src/reconciliation/uncertain_outcome.rs` is absent from `2187ba166dcc`; see [AUTOMATION-DESIGN.md](../../AUTOMATION-DESIGN.md), pinned blob `ddc339d1dfaad15b1b94989e4f9052ed4b577a0f`, line 1691.

Retain source, next reevaluation policy and blocked actions without new logical key or automatic undo.

Acceptance: WA72-01 (NotRun): A worker loses the reply after a qualified owner committed one action. Expected: Original operation lookup returns one receipt and one completion. Unavailable lookup remains unknown; never redrive under a fresh operation ID.
