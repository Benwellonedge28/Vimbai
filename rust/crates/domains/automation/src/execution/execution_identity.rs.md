# Ownership

This file owns execution identity for Automation.

Exact owning design pin: [rust/crates/domains/automation/AUTOMATION-DESIGN.md:1244](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/automation/AUTOMATION-DESIGN.md#L1244).

# Does not own

This file does not own general queue infrastructure, unrestricted network execution, authority grants or independent financial effects.

# Invariants

Planned module; absent at the pin. AUTOMATION-DESIGN.md line 1244 specifies src/execution/execution_identity.rs.

Required behavior: Stable run and action identities survive retry; attempt identifiers are distinct and never replacements.

**File-specific invariant:** Execution record identity keeps immutable logical operation and separately identified attempts regardless of reported repeat labels. This contract confines the proposed fixture to inert record metadata, with no actions or source migration.

# Integration

```text
authorised business trigger and scoped action evidence
   ↓
execution identity for Automation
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



### Revision 72: Execution Identity For Automation

**Planned; NotRun.** `src/execution/execution_identity.rs` is absent from `2187ba166dcc`; see [AUTOMATION-DESIGN.md](../../AUTOMATION-DESIGN.md), pinned blob `ddc339d1dfaad15b1b94989e4f9052ed4b577a0f`, line 1244.

Stable run and action identities survive retry; attempt identifiers are distinct and never replacements.

Acceptance: WA72-01 (NotRun): A worker loses the reply after a qualified owner committed one action. Expected: Original operation lookup returns one receipt and one completion. Unavailable lookup remains unknown; never redrive under a fresh operation ID.

**File-specific proposed acceptance (NotRun):** Two recorded attempts for O2 have A1 and A2; neither becomes a different logical operation.

Original acceptance trace: `WA72-01`. This is design qualification only; execution and owner acceptance remain NotRun.
