# Ownership

This file owns action version for Automation.

Exact planned location: [pinned master](../../AUTOMATION-DESIGN.md) line 1042; design only, not implementation or execution evidence.

# Does not own

This file does not own general queue infrastructure, unrestricted network execution, authority grants or independent financial effects.

# Invariants

Planned module; absent at the pin. AUTOMATION-DESIGN.md line 1042 specifies src/actions/action_version.rs.

Required behavior: Pin current action logic/schema for instance and retain compatible replay across explicit version changes.

Reconciliation rule: Historical action result remains attached to exact prior definition edition after later definition is recorded.

# Integration

```text
authorised business trigger and scoped action evidence
   ↓
action version for Automation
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

Historical named case `WA72-09` (NotRun), verified [catalogue](../../../../platform/books/PROFILE-ACCEPTANCE.md) line 1584.

File-specific proposed acceptance (NotRun): Result X references v1, latest descriptor is v2; preserve v1 and label the observation historical.

WA72-09 (NotRun): Workflow revision changes while an old instance is waiting on a child run. Expected: Old instance pins old definition and safely resumes; incompatible migration requires explicit owner decision and history proof.


---



### Revision 72: Action Version For Automation

**Planned; NotRun.** `src/actions/action_version.rs` is absent from `2187ba166dcc`; see [AUTOMATION-DESIGN.md](../../AUTOMATION-DESIGN.md), pinned blob `ddc339d1dfaad15b1b94989e4f9052ed4b577a0f`, line 1042.

Pin current action logic/schema for instance and retain compatible replay across explicit version changes.

Acceptance: WA72-09 (NotRun): Workflow revision changes while an old instance is waiting on a child run. Expected: Old instance pins old definition and safely resumes; incompatible migration requires explicit owner decision and history proof.
