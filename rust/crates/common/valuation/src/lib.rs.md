# Ownership

This file owns the lib contract for Valuation `src`. The planned target `src/lib.rs` appears in the [pinned master](../VALUATION-DESIGN.md) at source line 396.

Exact planned placement: [pinned master](../VALUATION-DESIGN.md) at source line 396; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own source market observations, general numerical primitives, Accounting recognition, ledger posting, asset custody or execution of transactions.

# Invariants

Match asset, unit of account, rights and time independently from price availability. Request qualification cannot create holdings or certify evidence. For lib, bind the src record to its subject scope, typed units, source edition and business cutoff. Missing or conflicting input remains unqualified.

Reconciliation rule: Valuation facade retains source record identity, observed amount, declared basis and qualification metadata as separate fields. Named direct root contracts: `actuarial_bridge/mod.rs`, `adjustments/mod.rs`, `approaches/mod.rs`, `assumptions/mod.rs`, `biological_assets/mod.rs`, `business/mod.rs`, `calibration/mod.rs`, `commodities/mod.rs`, `compatibility/mod.rs`, `credit_measurement/mod.rs`, `curves/mod.rs`, `custom/mod.rs`, `diagnostics/mod.rs`, `discounting/mod.rs`, `environmental/mod.rs`, `error.rs`, `execution/mod.rs`, `fair_value/mod.rs`, `financial_instruments/mod.rs`, `foundation/mod.rs`, `governance/mod.rs`, `historical/mod.rs`, `identity/mod.rs`, `inputs/mod.rs`, `intangible_assets/mod.rs`, `integrity/mod.rs`, `interoperability/mod.rs`, `measurement/mod.rs`, `models/mod.rs`, `natural_resources/mod.rs`, `numerical/mod.rs`, `obligations/mod.rs`, `offline/mod.rs`, `provenance/mod.rs`, `public_sector/mod.rs`, `recoverability/mod.rs`, `registry/mod.rs`, `repository/mod.rs`, `results/mod.rs`, `scenarios/mod.rs`, `sensitivity/mod.rs`, `tangible_assets/mod.rs`, `temporal/mod.rs`, `uncertainty/mod.rs`, `updates/mod.rs`, `validation/mod.rs`.

# Integration

```text
explicit asset identifier and authorized input set
   ↓
lib
   ↓
valuation request qualification
```

Preserve original scoped source and exact evidence; assumed inputs, sourced observations, computed values and independently verified financial effects are distinct.

# Scalability

No semantic limit is imposed on eligible lib work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `SubjectMismatch`, `MissingEvidence`, `UnqualifiedBasis`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `subject_ref`, `scope_id`, `input_snapshot`, `evidence_ref`, `basis_edition`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Fixture carries observed price 10 but required basis evidence absent; return observed price and unresolved valuation grade, no calculated result.

Apply [V01](../VALUATION-ACCEPTANCE-166.md#v01) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
