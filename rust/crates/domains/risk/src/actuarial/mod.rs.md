# Ownership

This file owns the actuarial module surface contract for Risk `actuarial`. The planned target `src/actuarial/mod.rs` appears in the [pinned master](../../RISK-DESIGN.md) at source line 496.

Exact owning design pin: [rust/crates/domains/risk/RISK-DESIGN.md:496](https://github.com/Benwellonedge28/Vimbai/blob/3ddb6ac2eac1acbdfc8dfb341b224284709b6a76/rust/crates/domains/risk/RISK-DESIGN.md#L496).

# Does not own

This file does not own vulnerability testing, automated interventions, security operations, transactions, Accounting recognition or legal findings.

# Invariants

Distinguish observed exposures, projections and simulated outcomes. Unsupported assumptions or missing coverage cannot yield sourced zero; outputs do not execute transactions or postings. Expose the mapped local interfaces: `actuarial_assumption_reference.rs`, `actuarial_model_reference.rs`, `actuarial_uncertainty.rs`, `assumption_risk.rs`, `demographic_risk.rs`, `disability_risk.rs`, `insurance/`, `lapse_risk.rs`, `longevity_risk.rs`, `morbidity_risk.rs`, `mortality_risk.rs`, `pensions/`. Importing the module commits nothing and changes no authority.

**File-specific invariant:** Inert owner-local facade preserves supplied actuarial observation method/basis edition and independent calculation/coverage descriptors; no actual actuarial advice or decision. Import changes no financial or authority state. Exact direct Rust planned child contracts: actuarial_model_reference.rs, actuarial_assumption_reference.rs, mortality_risk.rs, longevity_risk.rs, morbidity_risk.rs, disability_risk.rs, lapse_risk.rs, demographic_risk.rs, assumption_risk.rs, actuarial_uncertainty.rs, insurance/mod.rs, pensions/mod.rs. Direct owner-local child contracts: `actuarial_assumption_reference.rs.md`, `actuarial_model_reference.rs.md`, `actuarial_uncertainty.rs.md`, `assumption_risk.rs.md`, `demographic_risk.rs.md`, `disability_risk.rs.md`, `insurance/mod.rs.md`, `lapse_risk.rs.md`, `longevity_risk.rs.md`, `morbidity_risk.rs.md`, `mortality_risk.rs.md`, `pensions/mod.rs.md`.

# Integration

```text
qualified input snapshot and reviewed assumptions
   ↓
actuarial module surface
   ↓
risk estimates and financial owner review
```

Preserve original scoped source and exact evidence; proposed, registered, measured, recognized, settled, and independently posted are distinct.

# Scalability

No semantic limit is imposed on eligible actuarial module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `MissingExposure`, `MethodUnsupported`, `CurrencyMismatch`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `scenario_id`, `source_cutoff`, `exposure_ref`, `currency`, `method_ref`, `result_kind`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

Apply [R02](../../RISK-ACCEPTANCE-171.md#r02) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.

**File-specific proposed acceptance (NotRun):** Two toy actuarial estimates have equal nominal output but different source method/period IDs; one incomplete. Reader preserves separate basis metadata and no recommendation.

Original acceptance trace: `rust/crates/domains/risk/RISK-ACCEPTANCE-171.md#r02`. This is design qualification only; execution and owner acceptance remain NotRun.
