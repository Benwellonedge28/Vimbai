# Ownership

This file owns worker eligibility for Automation.

Exact owning design pin: [rust/crates/domains/automation/AUTOMATION-DESIGN.md:1460](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/automation/AUTOMATION-DESIGN.md#L1460).

# Does not own

This file does not own general queue infrastructure, unrestricted network execution, authority grants or independent financial effects.

# Invariants

Planned module; absent at the pin. AUTOMATION-DESIGN.md line 1460 specifies src/workers/worker_eligibility.rs.

Required behavior: Check scoped capabilities, current lease and authority before assigning work.

**File-specific invariant:** Eligibility description retains declared catalogue profile and recorded qualification status separately from permission or assignment. This is inert proposed record metadata, not an actual operation, permission decision or source migration.

# Integration

```text
authorised business trigger and scoped action evidence
   ↓
worker eligibility for Automation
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

WA72-02 (NotRun): Two workers race to execute the same occurrence and one later loses its lease. Expected: One logical owner effect; expired worker cannot update the current checkpoint. A lease alone doesn't qualify outcome.


---



### Revision 72: Worker Eligibility For Automation

**Planned; NotRun.** `src/workers/worker_eligibility.rs` is absent from `2187ba166dcc`; see [AUTOMATION-DESIGN.md](../../AUTOMATION-DESIGN.md), pinned blob `ddc339d1dfaad15b1b94989e4f9052ed4b577a0f`, line 1460.

Check scoped capabilities, current lease and authority before assigning work.

Acceptance: WA72-02 (NotRun): Two workers race to execute the same occurrence and one later loses its lease. Expected: One logical owner effect; expired worker cannot update the current checkpoint. A lease alone doesn't qualify outcome.

**File-specific proposed acceptance (NotRun):** Profile W1/v1 historical qualifier known, W1/v2 qualifier absent; retain unknown without assignment.

Original acceptance trace: `WA72-02`. This is design qualification only; execution and owner acceptance remain NotRun.
