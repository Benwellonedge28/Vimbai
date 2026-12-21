# Ownership

This file owns action registry for Automation.

Exact planned location: [pinned master](../../AUTOMATION-DESIGN.md) line 1041; design only, not implementation or execution evidence.

# Does not own

This file does not own general queue infrastructure, unrestricted network execution, authority grants or independent financial effects.

# Invariants

Planned module; absent at the pin. AUTOMATION-DESIGN.md line 1041 specifies src/actions/action_registry.rs.

Required behavior: Resolve allowlisted approved business capability by version. Unsupported or unapproved action cannot dispatch.

Reconciliation rule: Registry descriptor retains distinct action identities even when display labels match.

# Integration

```text
authorised business trigger and scoped action evidence
   ↓
action registry for Automation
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

Historical named case `WA72-10` (NotRun), verified [catalogue](../../../../platform/books/PROFILE-ACCEPTANCE.md) line 1585.

File-specific proposed acceptance (NotRun): Registry entries X1 and X2 both labelled Report; return separate references and no execution claim.

WA72-10 (NotRun): A simulated plan includes domain dispatch, an approval and a notification. Expected: Simulation uses fixture ports, no real external effects, and creates no production approval or financial receipt.


---



### Revision 72: Action Registry For Automation

**Planned; NotRun.** `src/actions/action_registry.rs` is absent from `2187ba166dcc`; see [AUTOMATION-DESIGN.md](../../AUTOMATION-DESIGN.md), pinned blob `ddc339d1dfaad15b1b94989e4f9052ed4b577a0f`, line 1041.

Resolve allowlisted approved business capability by version. Unsupported or unapproved action cannot dispatch.

Acceptance: WA72-10 (NotRun): A simulated plan includes domain dispatch, an approval and a notification. Expected: Simulation uses fixture ports, no real external effects, and creates no production approval or financial receipt.
