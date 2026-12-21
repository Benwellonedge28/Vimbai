# Ownership

This file owns dispatch intent for Automation.

Exact owning design pin: [rust/crates/domains/automation/AUTOMATION-DESIGN.md:1065](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/automation/AUTOMATION-DESIGN.md#L1065).

# Does not own

This file does not own general queue infrastructure, unrestricted network execution, authority grants or independent financial effects.

# Invariants

Planned module; absent at the pin. AUTOMATION-DESIGN.md line 1065 specifies src/actions/dispatch/dispatch_intent.rs.

Required behavior: Commit durable original scoped input before dispatch and preserve Uncertain if acknowledgement lost.

**File-specific invariant:** Intent metadata preserves original logical operation ID and declared action reference, not dispatch acceptance or owner result. This is inert proposed record metadata, not an actual operation or source migration.

# Integration

```text
authorised business trigger and scoped action evidence
   ↓
dispatch intent for Automation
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

WA72-01 (NotRun): A worker loses the reply after a qualified owner committed one action. Expected: Original operation lookup returns one receipt and one completion. Unavailable lookup remains unknown; never redrive under a fresh operation ID.


---



### Revision 72: Dispatch Intent For Automation

**Planned; NotRun.** `src/actions/dispatch/dispatch_intent.rs` is absent from `2187ba166dcc`; see [AUTOMATION-DESIGN.md](../../../AUTOMATION-DESIGN.md), pinned blob `ddc339d1dfaad15b1b94989e4f9052ed4b577a0f`, line 1065.

Commit durable original scoped input before dispatch and preserve Uncertain if acknowledgement lost.

Acceptance: WA72-01 (NotRun): A worker loses the reply after a qualified owner committed one action. Expected: Original operation lookup returns one receipt and one completion. Unavailable lookup remains unknown; never redrive under a fresh operation ID.

**File-specific proposed acceptance (NotRun):** Operation O1 has intent I1 but no observation, O2 has historical acknowledgement. Retain distinct states and perform nothing.

Original acceptance trace: `WA72-01`. This is design qualification only; execution and owner acceptance remain NotRun.
