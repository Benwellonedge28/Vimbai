# Ownership

This file owns action authority for Automation.

Exact owning design pin: [rust/crates/domains/automation/AUTOMATION-DESIGN.md:1048](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/automation/AUTOMATION-DESIGN.md#L1048).

# Does not own

This file does not own general queue infrastructure, unrestricted network execution, authority grants or independent financial effects.

# Invariants

Planned module; absent at the pin. AUTOMATION-DESIGN.md line 1048 specifies src/actions/action_authority.rs.

Required behavior: Require current qualified Security permission on exact version, scope and digest; no network fallbacks after denial.

**File-specific invariant:** The authority-evidence binding retains opaque source-owner decision reference and exact operation/definition edition. Absent, denied or stale evidence records cannot be promoted to an affirmative result; it does not issue permissions. Acceptance uses only inert synthetic records, never actual network, authority change, business effects or source migration.

# Integration

```text
authorised business trigger and scoped action evidence
   ↓
action authority for Automation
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

WA72-04 (NotRun): A journal draft changes after a reviewer vote and their authority is later revoked. Expected: Prior approval cannot authorize altered command or new authority revision. Preserve approval evidence and require current authority.


---



### Revision 72: Action Authority For Automation

**Planned; NotRun.** `src/actions/action_authority.rs` is absent from `2187ba166dcc`; see [AUTOMATION-DESIGN.md](../../AUTOMATION-DESIGN.md), pinned blob `ddc339d1dfaad15b1b94989e4f9052ed4b577a0f`, line 1048.

Require current qualified Security permission on exact version, scope and digest; no network fallbacks after denial.

Acceptance: WA72-04 (NotRun): A journal draft changes after a reviewer vote and their authority is later revoked. Expected: Prior approval cannot authorize altered command or new authority revision. Preserve approval evidence and require current authority.

**File-specific proposed acceptance (NotRun):** Mock request O1/v2 references historical decision D1/v1; report stale evidence and no admission, dispatch or financial result.

Original acceptance trace: `WA72-04`. This is design qualification only; execution and owner acceptance remain NotRun.
