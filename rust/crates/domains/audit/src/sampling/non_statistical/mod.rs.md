# Ownership

This file owns the sampling / non statistical module surface contract within Audit `sampling/non_statistical`. Planned target `src/sampling/non_statistical/mod.rs` appears in the [pinned master](../../../AUDIT-DESIGN.md) at source line 1066.

Exact owning design pin: [rust/crates/domains/audit/AUDIT-DESIGN.md:1066](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/audit/AUDIT-DESIGN.md#L1066).

# Does not own

This file does not own accounting recognition, source record mutation, ledger posting, financial settlement, access grants, regulatory rules, or reusable statistical or cryptographic primitives.

# Invariants

Record completeness, selection eligibility, explicitly approved statistical or nonstatistical method, and seed where used. Delegate mathematics to Statistics and preserve uncertainty. Missing amounts are not zero; a targeted sample cannot claim a statistical bound. Expose only the mapped child interfaces from this root: `haphazard_selection.rs`, `high_value_selection.rs`, `judgemental_selection.rs`, `targeted_selection.rs`, `unusual_item_selection.rs`. Importing them does not create an engagement or grant authority.

**File-specific invariant:** The non statistical facade only exposes the exact owner-master children (judgemental_selection, haphazard_selection, targeted_selection, high_value_selection, unusual_item_selection); supplying a child observation does not confer an authority or substitute independent evidence. Direct owner-local child contracts: `haphazard_selection.rs.md`, `high_value_selection.rs.md`, `judgemental_selection.rs.md`, `targeted_selection.rs.md`, `unusual_item_selection.rs.md`.

# Integration

```text
qualified frozen population and approved method
   ↓
sampling / non statistical module surface
   ↓
sample evaluation and engagement review
```

Resolve scoped source evidence before claiming readiness or an independently supported decision. Keep owned Audit records separate from references to source-owned records.

# Scalability

No semantic limit is imposed on eligible sampling / non statistical module surface inputs. Apply explicit budgets and snapshot-scoped cursors, report incomplete coverage, and never silently truncate an assurance result.

# Determinism

Pin scope, criteria and source revision; retain authoritative record times separately from asserted effective dates. Use stable scoped ordering and record method edition and seed where selection applies.

# Resource safety

Use safe Rust and cooperative cancellation, bounded collection/export resources, isolated fixtures and protected evidence references. Release local guards before owner lookups; secrets or private evidence must not leak through diagnostics.

# Errors

Return `IncompletePopulation`, `UnsupportedMethod`, `ConfidenceInvalid`, `UnevaluableSample`, `BudgetExceeded` as applicable. Missing owner evidence, rejected authority and unknown state cannot become a pass.

# Serialization

Version `PopulationId`, `Snapshot`, `MethodEdition`, `SelectionSeed`, `SelectedIds`, `Currency`, `Confidence`, `EvaluationStatus`. Use lossless exact amount/currency, explicit time basis, original scoped identity and evidence status when applicable. Serialize references instead of confidential source material unless the destination is specifically qualified.

# Testing

Apply [E](../../../AUDIT-ACCEPTANCE-150.md#e) and check the sampling / non statistical module surface invariant independently. Assert exact evidence linkage, status and absence of unauthorized changes. Planned acceptance: **NotRun**.

**File-specific proposed acceptance (NotRun):** In an isolated non statistical contract fixture, enumerate exactly 5 direct child contracts (judgemental_selection, haphazard_selection, targeted_selection, high_value_selection, unusual_item_selection); omit the last declared child and require incomplete facade evidence, preserving the independently qualified first child.

Original acceptance trace: `rust/crates/domains/audit/AUDIT-ACCEPTANCE-150.md#e`. This is design qualification only; execution and owner acceptance remain NotRun.
