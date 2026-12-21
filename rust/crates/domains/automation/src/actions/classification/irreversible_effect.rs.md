# Ownership

This file owns irreversible effect for Automation.

Exact planned location: [pinned master](../../../AUTOMATION-DESIGN.md) line 1058; design only, not implementation or execution evidence.

# Does not own

This file does not own general queue infrastructure, unrestricted network execution, authority grants or independent financial effects.

# Invariants

Planned module; absent at the pin. AUTOMATION-DESIGN.md line 1058 specifies src/actions/classification/irreversible_effect.rs.

Required behavior: Verify explicit consent and irreversible boundary before dispatch; preserve residual effects instead of claiming rollback.

Reconciliation rule: An irreversible category descriptor is not confirmation of a changed external record.

# Integration

```text
authorised business trigger and scoped action evidence
   ↓
irreversible effect for Automation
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

Historical named case `WA72-07` (NotRun), verified [catalogue](../../../../../platform/books/PROFILE-ACCEPTANCE.md) line 1582.

File-specific proposed acceptance (NotRun): Record I1 has category irreversible but no proof of completion; keep observed effect unknown.

WA72-07 (NotRun): Three saga participants commit; one reverses, one fails compensation, one is irreversible. Expected: Report only verified compensations, preserve residual effects and route authorised remediation; never erase accounting history.


---



### Revision 72: Irreversible Effect For Automation

**Planned; NotRun.** `src/actions/classification/irreversible_effect.rs` is absent from `2187ba166dcc`; see [AUTOMATION-DESIGN.md](../../../AUTOMATION-DESIGN.md), pinned blob `ddc339d1dfaad15b1b94989e4f9052ed4b577a0f`, line 1058.

Verify explicit consent and irreversible boundary before dispatch; preserve residual effects instead of claiming rollback.

Acceptance: WA72-07 (NotRun): Three saga participants commit; one reverses, one fails compensation, one is irreversible. Expected: Report only verified compensations, preserve residual effects and route authorised remediation; never erase accounting history.
