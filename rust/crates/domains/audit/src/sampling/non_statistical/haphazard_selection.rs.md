# Ownership

This file owns the haphazard selection contract within Audit `sampling/non_statistical`. Planned target `src/sampling/non_statistical/haphazard_selection.rs` appears in the [pinned master](../../../AUDIT-DESIGN.md) at source line 1068.

Exact owning design pin: [rust/crates/domains/audit/AUDIT-DESIGN.md:1068](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/audit/AUDIT-DESIGN.md#L1068).

# Does not own

This file does not own accounting recognition, source record mutation, ledger posting, financial settlement, access grants, regulatory rules, or reusable statistical or cryptographic primitives.

# Invariants

Record completeness, selection eligibility, explicitly approved statistical or nonstatistical method, and seed where used. Delegate mathematics to Statistics and preserve uncertainty. Missing amounts are not zero; a targeted sample cannot claim a statistical bound. Keep the haphazard selection value attached to the qualified sampling / non statistical work record; presence alone does not cover another scope, assertion, period or status.

**File-specific invariant:** A recorded non-statistical sample does not imply statistical representativeness.

# Integration

```text
qualified frozen population and approved method
   ↓
haphazard selection
   ↓
sample evaluation and engagement review
```

Resolve scoped source evidence before claiming readiness or an independently supported decision. Keep owned Audit records separate from references to source-owned records.

# Scalability

No semantic limit is imposed on eligible haphazard selection inputs. Apply explicit budgets and snapshot-scoped cursors, report incomplete coverage, and never silently truncate an assurance result.

# Determinism

Pin scope, criteria and source revision; retain authoritative record times separately from asserted effective dates. Use stable scoped ordering and record method edition and seed where selection applies.

# Resource safety

Use safe Rust and cooperative cancellation, bounded collection/export resources, isolated fixtures and protected evidence references. Release local guards before owner lookups; secrets or private evidence must not leak through diagnostics.

# Errors

Return `IncompletePopulation`, `UnsupportedMethod`, `ConfidenceInvalid`, `UnevaluableSample`, `BudgetExceeded` as applicable. Missing owner evidence, rejected authority and unknown state cannot become a pass.

# Serialization

Version `PopulationId`, `Snapshot`, `MethodEdition`, `SelectionSeed`, `SelectedIds`, `Currency`, `Confidence`, `EvaluationStatus`. Use lossless exact amount/currency, explicit time basis, original scoped identity and evidence status when applicable. Serialize references instead of confidential source material unless the destination is specifically qualified.

# Testing

Apply [E](../../../AUDIT-ACCEPTANCE-150.md#e) and check the haphazard selection invariant independently. Assert exact evidence linkage, status and absence of unauthorized changes. Planned acceptance: **NotRun**.

**File-specific proposed acceptance (NotRun):** Toy population P1 has 8 rows; selected records 1 and 7 marked non-statistical without extrapolation.

Original acceptance trace: `rust/crates/domains/audit/AUDIT-ACCEPTANCE-150.md#e`. This is design qualification only; execution and owner acceptance remain NotRun.
