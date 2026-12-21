# Ownership

This file owns calculation for Automation.

Exact planned location: [pinned master](../../../AUTOMATION-DESIGN.md) line 1054; design only, not implementation or execution evidence.

# Does not own

This file does not own general queue infrastructure, unrestricted network execution, authority grants or independent financial effects.

# Invariants

Planned module; absent at the pin. AUTOMATION-DESIGN.md line 1054 specifies src/actions/classification/calculation.rs.

Required behavior: Compute declared pure inputs/results without network effects or financial posting.

Reconciliation rule: A reported classification describes a record as a calculation request, not actual mutation or proof of a result.

# Integration

```text
authorised business trigger and scoped action evidence
   ↓
calculation for Automation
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

Historical named case `WA72-10` (NotRun), verified [catalogue](../../../../../platform/books/PROFILE-ACCEPTANCE.md) line 1585.

File-specific proposed acceptance (NotRun): Synthetic C1 classified calculation with no result; show classification and unknown result.

WA72-10 (NotRun): A simulated plan includes domain dispatch, an approval and a notification. Expected: Simulation uses fixture ports, no real external effects, and creates no production approval or financial receipt.


---



### Revision 72: Calculation For Automation

**Planned; NotRun.** `src/actions/classification/calculation.rs` is absent from `2187ba166dcc`; see [AUTOMATION-DESIGN.md](../../../AUTOMATION-DESIGN.md), pinned blob `ddc339d1dfaad15b1b94989e4f9052ed4b577a0f`, line 1054.

Compute declared pure inputs/results without network effects or financial posting.

Acceptance: WA72-10 (NotRun): A simulated plan includes domain dispatch, an approval and a notification. Expected: Simulation uses fixture ports, no real external effects, and creates no production approval or financial receipt.
