# Revision 93 — Target directory architecture

Conditional target, not an implementation or deletion instruction. Existing trees remain authoritative migration inventories until every consumer and numerical contract is verified. No new shared primitives crate. All Rust paths below are proposed, not claims of existing files.

## Retained package file responsibilities

| Target path | Responsibility |
|---|---|
| `cost_accounting/Cargo.toml` | Existing package identity and canonical dependencies |
| `cost_accounting/src/lib.rs` | Public exports; forbid unsafe code |
| `cost_accounting/src/error.rs` | Package-specific typed errors wrapping Common errors |
| `cost_accounting/src/types.rs` | Operation-specific inputs and outputs; reuse Common primitives |
| `cost_accounting/tests/vectors.rs` | Reference numerical vectors |
| `cost_accounting/tests/properties.rs` | Conservation, determinism and invalid inputs |
| `cost_accounting/tests/compatibility.rs` | Legacy API differential tests |
| `cost_accounting/src/process/mod.rs` | Module exports; no independent algorithms |
| `cost_accounting/src/process/equivalent_units.rs` | equivalent units; pure composition only |
| `cost_accounting/src/process/weighted_average.rs` | weighted average; pure composition only |
| `cost_accounting/src/process/fifo.rs` | fifo; pure composition only |
| `cost_accounting/src/allocation/mod.rs` | Module exports; no independent algorithms |
| `cost_accounting/src/allocation/activity_allocation.rs` | activity allocation; pure composition only |
| `cost_accounting/src/allocation/joint_cost_allocation.rs` | joint cost allocation; pure composition only |
| `cost_accounting/src/settlement/mod.rs` | Module exports; no independent algorithms |
| `cost_accounting/src/settlement/job_settlement.rs` | job settlement; pure composition only |
| `cost_accounting/src/capacity/mod.rs` | Module exports; no independent algorithms |
| `cost_accounting/src/capacity/overhead_absorption.rs` | overhead absorption; pure composition only |
| `cost_accounting/src/compat/mod.rs` | Temporary forwarding adapters; no new formulas |
| `variance/Cargo.toml` | Existing package identity and canonical dependencies |
| `variance/src/lib.rs` | Public exports; forbid unsafe code |
| `variance/src/error.rs` | Package-specific typed errors wrapping Common errors |
| `variance/src/types.rs` | Operation-specific inputs and outputs; reuse Common primitives |
| `variance/tests/vectors.rs` | Reference numerical vectors |
| `variance/tests/properties.rs` | Conservation, determinism and invalid inputs |
| `variance/tests/compatibility.rs` | Legacy API differential tests |
| `variance/src/production/mod.rs` | Module exports; no independent algorithms |
| `variance/src/production/material_decomposition.rs` | material decomposition; pure composition only |
| `variance/src/production/labour_decomposition.rs` | labour decomposition; pure composition only |
| `variance/src/production/overhead_decomposition.rs` | overhead decomposition; pure composition only |
| `variance/src/production/mix_yield_decomposition.rs` | mix yield decomposition; pure composition only |
| `variance/src/commercial/mod.rs` | Module exports; no independent algorithms |
| `variance/src/commercial/sales_decomposition.rs` | sales decomposition; pure composition only |
| `variance/src/attribution/mod.rs` | Module exports; no independent algorithms |
| `variance/src/attribution/interaction_effect.rs` | interaction effect; pure composition only |
| `variance/src/attribution/conservation.rs` | conservation; pure composition only |
| `variance/src/compat/mod.rs` | Temporary forwarding adapters; no new formulas |
| `market_risk/Cargo.toml` | Existing package identity and canonical dependencies |
| `market_risk/src/lib.rs` | Public exports; forbid unsafe code |
| `market_risk/src/error.rs` | Package-specific typed errors wrapping Common errors |
| `market_risk/src/types.rs` | Operation-specific inputs and outputs; reuse Common primitives |
| `market_risk/tests/vectors.rs` | Reference numerical vectors |
| `market_risk/tests/properties.rs` | Conservation, determinism and invalid inputs |
| `market_risk/tests/compatibility.rs` | Legacy API differential tests |
| `market_risk/src/market/mod.rs` | Module exports; no independent algorithms |
| `market_risk/src/market/loss_tail_composition.rs` | loss tail composition; pure composition only |
| `market_risk/src/credit/mod.rs` | Module exports; no independent algorithms |
| `market_risk/src/credit/credit_loss_composition.rs` | credit loss composition; pure composition only |
| `market_risk/src/capital/mod.rs` | Module exports; no independent algorithms |
| `market_risk/src/capital/risk_weighted_exposure.rs` | risk weighted exposure; pure composition only |
| `market_risk/src/compat/mod.rs` | Temporary forwarding adapters; no new formulas |
| `treasury_fx/Cargo.toml` | Existing package identity and canonical dependencies |
| `treasury_fx/src/lib.rs` | Public exports; forbid unsafe code |
| `treasury_fx/src/error.rs` | Package-specific typed errors wrapping Common errors |
| `treasury_fx/src/types.rs` | Operation-specific inputs and outputs; reuse Common primitives |
| `treasury_fx/tests/vectors.rs` | Reference numerical vectors |
| `treasury_fx/tests/properties.rs` | Conservation, determinism and invalid inputs |
| `treasury_fx/tests/compatibility.rs` | Legacy API differential tests |
| `treasury_fx/src/liquidity/mod.rs` | Module exports; no independent algorithms |
| `treasury_fx/src/liquidity/liquidity_gap.rs` | liquidity gap; pure composition only |
| `treasury_fx/src/liquidity/funding_gap.rs` | funding gap; pure composition only |
| `treasury_fx/src/hedging/mod.rs` | Module exports; no independent algorithms |
| `treasury_fx/src/hedging/hedge_residual.rs` | hedge residual; pure composition only |
| `treasury_fx/src/hedging/hedge_effectiveness.rs` | hedge effectiveness; pure composition only |
| `treasury_fx/src/interest_rate/mod.rs` | Module exports; no independent algorithms |
| `treasury_fx/src/interest_rate/repricing_gap.rs` | repricing gap; pure composition only |
| `treasury_fx/src/compat/mod.rs` | Temporary forwarding adapters; no new formulas |
| `tax/Cargo.toml` | Existing package identity and canonical dependencies |
| `tax/src/lib.rs` | Public exports; forbid unsafe code |
| `tax/src/error.rs` | Package-specific typed errors wrapping Common errors |
| `tax/src/types.rs` | Operation-specific inputs and outputs; reuse Common primitives |
| `tax/tests/vectors.rs` | Reference numerical vectors |
| `tax/tests/properties.rs` | Conservation, determinism and invalid inputs |
| `tax/tests/compatibility.rs` | Legacy API differential tests |
| `tax/src/direct/mod.rs` | Module exports; no independent algorithms |
| `tax/src/direct/progressive_bands.rs` | progressive bands; pure composition only |
| `tax/src/indirect/mod.rs` | Module exports; no independent algorithms |
| `tax/src/indirect/inclusive_tax.rs` | inclusive tax; pure composition only |
| `tax/src/indirect/compound_tax.rs` | compound tax; pure composition only |
| `tax/src/compat/mod.rs` | Temporary forwarding adapters; no new formulas |

## Transitional packages

| Package | Minimum eventual facade | Gate |
|---|---|---|
| `advisory` | `Cargo.toml`, `src/lib.rs`, `tests/compatibility.rs` | Keep all current files until verified destination and consumer parity |
| `assurance` | `Cargo.toml`, `src/lib.rs`, `tests/compatibility.rs` | Keep all current files until verified destination and consumer parity |
| `budgeting` | `Cargo.toml`, `src/lib.rs`, `tests/compatibility.rs` | Keep all current files until verified destination and consumer parity |
| `capital_valuation` | `Cargo.toml`, `src/lib.rs`, `tests/compatibility.rs` | Keep all current files until verified destination and consumer parity |
| `equity_payroll` | `Cargo.toml`, `src/lib.rs`, `tests/compatibility.rs` | Keep all current files until verified destination and consumer parity |
| `group_accounting` | `Cargo.toml`, `src/lib.rs`, `tests/compatibility.rs` | Keep all current files until verified destination and consumer parity |
| `ifrs` | `Cargo.toml`, `src/lib.rs`, `tests/compatibility.rs` | Keep all current files until verified destination and consumer parity |
| `performance_measures` | `Cargo.toml`, `src/lib.rs`, `tests/compatibility.rs` | Keep all current files until verified destination and consumer parity |
| `ratios_statements` | `Cargo.toml`, `src/lib.rs`, `tests/compatibility.rs` | Keep all current files until verified destination and consumer parity |
| `reporting` | `Cargo.toml`, `src/lib.rs`, `tests/compatibility.rs` | Keep all current files until verified destination and consumer parity |
| `tax_reporting` | `Cargo.toml`, `src/lib.rs`, `tests/compatibility.rs` | Keep all current files until verified destination and consumer parity |

Facades must not introduce a Calculations-to-Domains dependency. Domain-owned consumers migrate directly to their domain API; if forwarding would create a cycle, retain existing code temporarily and block removal. Common delegation only after canonical API verification. Preserve settle and JobSettlement exports. Variance owns decomposition; Cost Accounting may call Variance, never reverse. No new implementation of quantiles, discounting, FX conversion, pricing, calendar or Money.

## Coverage and exceptions

Revision 92 inventory remains intact, including all 397 unique paths and 402 entries. The 21 proposed public operations are mapped to same-named files above. FIFO requires opening WIP completion by element; weighted average combines opening and current cost only under supplied method. Interaction attribution and conservation are internal helpers, not new public contracts. Distress, assurance sampling, specialised tax credits and other unresolved residuals remain migration blockers, not discarded features. Each prior path needs a verified destination symbol or explicit retention exception before removal. No source tests executed.


## Revision 95 migration gate
See `reconciliation/FEATURE-PRESERVING-MIGRATION.md` for 397 unique path records. No deletion or relocation until symbol-level destination, parity, consumer builds and approval are established. Proposed-only paths are not legacy implementations. Missing canonical APIs block migration.


## Revision 106 controlling consolidation
See `reconciliation/MASTER-ARCHITECTURE-CONSOLIDATION.md` (relative to Calculations root) for conflict precedence, protected residuals and migration sequencing. Five conditional retention candidates; 80 proposed files (19/18/14/16/13 for cost_accounting/variance/market_risk/treasury_fx/tax), 21 proposed operations, 397 migration records, 300 design-reviewed findings, zero closed. No source changes or deletion authorised.
