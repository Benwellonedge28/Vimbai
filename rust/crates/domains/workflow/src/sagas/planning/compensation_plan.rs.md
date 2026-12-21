# Ownership

This file owns compensation plan for Workflow.

Exact owning design pin: [rust/crates/domains/workflow/WORKFLOW-DESIGN.md:1314](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/workflow/WORKFLOW-DESIGN.md#L1314).

# Does not own

This file does not own native scheduling infrastructure, credential issuance, financial posting or an external owner effect.

# Invariants

Planned module; absent at the pin. WORKFLOW-DESIGN.md line 1314 specifies src/sagas/planning/compensation_plan.rs.

Required behavior: Describe reversal prerequisites per performed effect and expose unrecoverable branches.

**File-specific invariant:** Compensation plan descriptor retains original effect references and declared remedy catalogue references separately; plan does not execute compensation. This contract confines the proposed fixture to inert record metadata, with no actions or source migration.

# Integration

```text
authorised process definition and qualified participant or owner evidence
   ↓
compensation plan for Workflow
   ↓
authorised process coordinator or independent domain owner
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

WA72-07 (NotRun): Three saga participants commit; one reverses, one fails compensation, one is irreversible. Expected: Report only verified compensations, preserve residual effects and route authorised remediation; never erase accounting history.


---



### Revision 72: Compensation Plan For Workflow

**Planned; NotRun.** `src/sagas/planning/compensation_plan.rs` is absent from `2187ba166dcc`; see [WORKFLOW-DESIGN.md](../../../WORKFLOW-DESIGN.md), pinned blob `e7c14bee03a3e730b84b5ff8c4a6ad4d7d3ad7d3`, line 1314.

Describe reversal prerequisites per performed effect and expose unrecoverable branches.

Acceptance: WA72-07 (NotRun): Three saga participants commit; one reverses, one fails compensation, one is irreversible. Expected: Report only verified compensations, preserve residual effects and route authorised remediation; never erase accounting history.

**File-specific proposed acceptance (NotRun):** Plan C1 lists remedy label R1 for E1, no outcome; original E1 status retained, not reversed.

Original acceptance trace: `WA72-07`. This is design qualification only; execution and owner acceptance remain NotRun.
