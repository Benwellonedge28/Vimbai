# Revision 106 — Master architecture consolidation

## Authority and precedence
This document supersedes conflicting *proposed* Calculations design instructions only. Original records remain evidence, not deletion instructions. User's pure-calculation boundary takes precedence over earlier orchestration, policy, service and persistence proposals. Common and Domains are frozen. Baseline design comparison: ba0466dca2a0e33d60f482d6bab25210bc2128e7. No fresh source audit in this revision.

## Conflict resolution register
| Conflict | Controlling decision | Verification gate |
|---|---|---|
| Common vs specialist algorithms | Common owns generic mathematics; specialist composition admitted only with distinct semantics | Verify canonical symbol and differential vectors |
| Domain vs pure math | Domain owns facts, eligibility, policy and recognition; calculations consume supplied operands | No reverse domain dependency |
| IFRS algorithms vs Common | Standards references do not confer a second numerical owner; preserve legacy interfaces until parity | Trace each symbol and accounting consumer |
| Banking vs Market Data FX | Banking rate authority; Market Data observation; Financial Mathematics conversion | Verify supplied observation provenance and no missing-rate fallback |
| Six decimals vs exactness | Wire boundary only; internal precision follows canonical types | Exact round-trip or explicit authorised rounding |
| Costing vs Variance | Variance owns decomposition; Cost Accounting may call it, never reverse | Resolved feature graph and conservation |
| Inventory costing vs process costing | Physical inventory cost flow and production equivalent units are distinct; FIFO/weighted-average process helpers do not authorise competing inventory engine | Compare scope and cost conservation |
| Sales variance conventions | Explicit interaction convention; two-component and three-component bridges both conserve total | For P0=5,Q0=10,P1=6,Q1=12, 12+10=22 or 10+10+2=22 |
| ECL formula vs cash shortfalls | Distinct supplied model methods; no universal EAD×PD×LGD substitution | Weighted cash shortfall and exposure-model vectors separately |
| Risk estimate vs Money | Approximate outputs carry method and error bounds; no silent conversion | Precision metadata and rounding tests |
| Streaming vs exact quantiles | Exact accumulation may partition; approximate quantiles must disclose method/error | Chunking tests where applicable |
| Compatibility vs purity | Legacy domain-owned functions retained temporarily; consumers migrate directly, never add reverse dependency | Consumer compilation and rollback |
| Proposed paths vs source | 80 target files, 21 public contracts, 397 migration records are design inventory, not source facts or limits | Actual symbol and path inventory |
| No hardcoded limits vs resources | Explicit caller budgets, typed exhaustion, no partial success | Large population and budget tests |
| Continuous accounting vs period governance | Pure math needs no period closure; accounting determines recognition | Identical supplied inputs independent of period status |
| Successful calculation vs commitment | No posting, receipts, security decisions or durable side effects | Dependency and side-effect review |

## Package disposition
Five conditional retention candidates: cost_accounting, variance, market_risk, treasury_fx, tax. Eleven transitional packages: advisory, assurance, budgeting, capital_valuation, equity_payroll, group_accounting, ifrs, performance_measures, ratios_statements, reporting, tax_reporting. No removal authorised. A facade may forward only to verified permitted pure APIs; domain consumers migrate directly. No fixed target package count.

## Protected unresolved capabilities
| Capability | Candidate resolution | Required evidence |
|---|---|---|
| Distress models | Market Risk specialist composition or Risk model | Coefficients, version, inputs, domain interpretation separated |
| Monetary-unit sampling and misstatement projection | Statistics primitives; specialist assurance composition if unique | Inclusion probability, confidence, zero/negative populations |
| R&D tax credits | Tax supplied-parameter composition; Taxation eligibility | Caps, carryforward, refundability and rounding vectors |
| Target costing | Cost Accounting residual composition if unique | Margin vs markup, cost scope, exact residual |
| Throughput | Cost Accounting composition if unique | Bottleneck units, time, supplied variable cost definition |
| Cross-footing | Common arithmetic or specialist residual check | Signed totals, missing cells, currency, no audit conclusion |
| Inventory costing | Existing canonical owner pending source trace | FIFO/LIFO/weighted average, returns, oversale, conservation |
| Goodwill allocation | Accounting policy, Valuation measurement, pure allocation if unique | Allocation floors, residuals, no recognition |
| Contractual cash-flow tests | Financial Instruments terms, Accounting classification, pure numerical test if unique | Explicit cash flows and method, no classification conclusion |
| EPS and ownership allocation | Common arithmetic or specialist composition if unique | Weighted shares, dilution assumptions, class rights supplied |
| Pension roll-forward | Actuarial/Financial Mathematics, Accounting recognition | Preserve both legacy interfaces until equivalence |

## Target individual files

| Path | Responsibility |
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

## Implementation sequence and stop conditions
1. Freeze baseline, enumerate actual workspace manifests, features, exports and consumers; reconcile every design-only path with source evidence.
2. Verify canonical Common APIs without changing Common. Missing or impure APIs block affected migrations; do not create substitute formulas.
3. Establish independent Rust reference vectors, error contracts, precision and legacy differential tests before moving algorithms.
4. Implement unique retained compositions in dependency order: Variance before Cost Accounting; other candidates independent subject to resolved graph. Preserve existing signatures including settle/JobSettlement.
5. Migrate consumers individually; preserve historical reproducibility, document intentional corrections, and verify all supported targets/features.
6. Remove legacy code only with verified destination, consumer parity, rollback plan and explicit approval. Unresolved capabilities block removal, not unrelated work.
7. Close findings individually only on evidence; indirect findings require authoritative owner evidence, not Calculations changes.

## Evidence index and status
- `CAPABILITY-PUBLIC-API-INVENTORY.md`: 21 proposed contracts and original design paths.
- `TARGET-DIRECTORY-ARCHITECTURE.md`: 80 candidate files plus 11 transitional facade proposals.
- `DEPENDENCY-NUMERICAL-CONTRACTS.md`: operation-specific vectors and universal contracts.
- `FEATURE-PRESERVING-MIGRATION.md`: 397 unique migration records; all gated.
- `FINDINGS-001-030.md` through `FINDINGS-271-300.md`: ten individual review batches, 300 reviewed, zero closed.
- All prior package and domain comparison documents retained as evidence. This consolidation resolves design precedence, not source-level equivalence. No Rust tests run, no repository modifications, no deletion authorised. Implementation readiness assessment remains next.


## Revision 107 readiness decision
See reconciliation/IMPLEMENTATION-READINESS-ASSESSMENT.md (relative to Calculations root). Design assessment complete; implementation and release gates remain blocked pending source, canonical API, numerical tests, consumer and rollback evidence. All 300 findings remain open. No retirement authorised.


## Revision 137
See `reconciliation/CROSS-PACKAGE-AUTHORITY-137.md` for 15 capability groups and equivalence gates. All ownership provisional; no retirement authorized.
