# Ownership

This file owns the controls / deficiencies module surface contract within Audit `controls/deficiencies`. Planned target `src/controls/deficiencies/mod.rs` appears in the [pinned master](../../../AUDIT-DESIGN.md) at source line 981.

# Does not own

This file does not own accounting recognition, source record mutation, ledger posting, financial settlement, access grants, regulatory rules, or reusable statistical or cryptographic primitives.

# Invariants

Separate design, implementation and operating effectiveness; an empty sample, expired control evidence or a rule label cannot prove conformance. Regulatory, Compliance and Security owners retain authoritative rules and permissions. Expose only the mapped child interfaces from this root: `control_deficiency.rs`, `deficiency_aggregation.rs`, `deficiency_communication.rs`, `material_weakness_reference.rs`, `significant_deficiency.rs`. Importing them does not create an engagement or grant authority.

# Integration

```text
qualified control requirements and sampled operating records
   ↓
controls / deficiencies module surface
   ↓
recorded audit assessments
```

Resolve scoped source evidence before claiming readiness or an independently supported decision. Keep owned Audit records separate from references to source-owned records.

# Scalability

No semantic limit is imposed on eligible controls / deficiencies module surface inputs. Apply explicit budgets and snapshot-scoped cursors, report incomplete coverage, and never silently truncate an assurance result.

# Determinism

Pin scope, criteria and source revision; retain authoritative record times separately from asserted effective dates. Use stable scoped ordering and record method edition and seed where selection applies.

# Resource safety

Use safe Rust and cooperative cancellation, bounded collection/export resources, isolated fixtures and protected evidence references. Release local guards before owner lookups; secrets or private evidence must not leak through diagnostics.

# Errors

Return `RequirementUnknown`, `TestNotRun`, `EvidenceExpired`, `AssessmentIncomplete`, `BudgetExceeded` as applicable. Missing owner evidence, rejected authority and unknown state cannot become a pass.

# Serialization

Version `ControlId`, `RequirementRef`, `Scope`, `TestRef`, `EvidenceRefs`, `PolicyEdition`, `Conclusion`. Use lossless exact amount/currency, explicit time basis, original scoped identity and evidence status when applicable. Serialize references instead of confidential source material unless the destination is specifically qualified.

# Testing

Apply [G](../../../AUDIT-ACCEPTANCE-150.md#g) and check the controls / deficiencies module surface invariant independently. Assert exact evidence linkage, status and absence of unauthorized changes. Planned acceptance: **NotRun**.

## Module-specific acceptance gate

The [pinned owning layout](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/audit/AUDIT-DESIGN.md#L981) declares this planned module, not an active implementation. Extend [G](../../../AUDIT-ACCEPTANCE-150.md#g) using isolated synthetic fixtures only.

Approved control design with no observations over three periods indicates an evidence gap, not a proven operating pass or failure; require independent outcome.

**NotRun.** Freeze inputs and capture the exact observable outcome, including unchanged related owner state.
