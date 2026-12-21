# Ownership

This file owns action resolution for Automation.

Exact owning design pin: [rust/crates/domains/automation/AUTOMATION-DESIGN.md:1062](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/automation/AUTOMATION-DESIGN.md#L1062).

# Does not own

This file does not own general queue infrastructure, unrestricted network execution, authority grants or independent financial effects.

# Invariants

Planned module; absent at the pin. AUTOMATION-DESIGN.md line 1062 specifies src/actions/dispatch/action_resolution.rs.

Required behavior: Resolve registered approved business capability at exact version without arbitrary endpoint traversal or unsafe fallback.

**File-specific invariant:** Resolution observation retains requested capability identity, edition and reported catalogue-match evidence independently of effect admission. This is inert proposed record metadata, not an actual operation or source migration.

# Integration

```text
authorised business trigger and scoped action evidence
   ↓
action resolution for Automation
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

WA72-10 (NotRun): A simulated plan includes domain dispatch, an approval and a notification. Expected: Simulation uses fixture ports, no real external effects, and creates no production approval or financial receipt.


---



### Revision 72: Action Resolution For Automation

**Planned; NotRun.** `src/actions/dispatch/action_resolution.rs` is absent from `2187ba166dcc`; see [AUTOMATION-DESIGN.md](../../../AUTOMATION-DESIGN.md), pinned blob `ddc339d1dfaad15b1b94989e4f9052ed4b577a0f`, line 1062.

Resolve registered approved business capability at exact version without arbitrary endpoint traversal or unsafe fallback.

Acceptance: WA72-10 (NotRun): A simulated plan includes domain dispatch, an approval and a notification. Expected: Simulation uses fixture ports, no real external effects, and creates no production approval or financial receipt.

**File-specific proposed acceptance (NotRun):** Q1 references C1/r1 and Q2 C1/r2, only Q1 has a recorded mapping; keep Q2 unresolved without action.

Original acceptance trace: `WA72-10`. This is design qualification only; execution and owner acceptance remain NotRun.
