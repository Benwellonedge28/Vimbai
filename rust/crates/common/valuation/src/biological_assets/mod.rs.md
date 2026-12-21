# Ownership

This file owns the biological assets module surface contract for Valuation `biological_assets`. The planned target `src/biological_assets/mod.rs` appears in the [pinned master](../../VALUATION-DESIGN.md) at source line 839.

Exact planned placement: [pinned master](../../VALUATION-DESIGN.md) at source line 839; design contract only, not source implementation or execution assertion.

# Does not own

This file does not own source market observations, general numerical primitives, Accounting recognition, ledger posting, asset custody or execution of transactions.

# Invariants

Apply the basis appropriate to the unit of account. These are financial records only: no biological methods, operational control or extraction guidance. Avoid conflating market quote, carrying amount and recoverability. Expose only the mapped local interfaces: `aquaculture.rs`, `biological_transformation_input.rs`, `biological_valuation.rs`, `costs_to_sell.rs`, `crops.rs`, `expected_yield_input.rs`, `forestry.rs`, `livestock.rs`, `maturity_adjustment.rs`. Importing the module makes no provider call and records no financial effect.

Reconciliation rule: Valuation reference facade aggregates inert administrative record categories and independently supplied observation grades, not calculations of biological processes. Direct child contracts: `aquaculture.rs`, `biological_transformation_input.rs`, `biological_valuation.rs`, `costs_to_sell.rs`, `crops.rs`, `expected_yield_input.rs`, `forestry.rs`, `livestock.rs`, `maturity_adjustment.rs`.

# Integration

```text
qualified business records and financial model assumptions
   ↓
biological assets module surface
   ↓
asset measurement review
```

Preserve original scoped source and exact evidence; assumed inputs, sourced observations, computed values and independently verified financial effects are distinct.

# Scalability

No semantic limit is imposed on eligible biological assets module surface work. Use configured operational budgets, scoped continuation and explicit incomplete status; never silently discard results.

# Determinism

Pin exact amounts, currency, approved method, scope and source snapshot before qualifying an outcome. Stable original IDs and policy editions govern ordered resolution and replay.

# Resource safety

Use safe Rust, checked exact values via Common, bounded I/O and memory, cooperative cancellation and scoped/redacted auditing. Do not repeat an uncertain effect.

# Errors

Return `UnsupportedAssetBasis`, `UnqualifiedCondition`, `AmountIncomparable`, `BudgetExceeded` where applicable; keep confirmed prior results when current operations are unresolved.

# Serialization

Version `asset_class`, `measurement_basis`, `condition_evidence_ref`, `as_of`, `exact_money`. Preserve exact decimals and explicit currencies where relevant, scoped IDs and distinct owner receipt kinds. Absent, invalid and verified zero differ.

# Testing

File-specific proposed acceptance (NotRun): Toy accounting summaries A and B carry distinct category IDs, only A has observed value evidence; readback preserves A observed, B unavailable.

Apply [V04](../../VALUATION-ACCEPTANCE-166.md#v04) plus the named invariant. Check exact amounts and scope, independent receipts and no unintended writes. Planned acceptance is **NotRun**.
