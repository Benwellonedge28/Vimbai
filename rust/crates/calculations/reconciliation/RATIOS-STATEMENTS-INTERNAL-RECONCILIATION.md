# Revision 85 — Ratios Statements internal reconciliation

Baseline: ba0466dca2a0e33d60f482d6bab25210bc2128e7; inherited design evidence, not a fresh Rust source audit. Conditional migration; no permanent residual approved. Common Financial Mathematics owns generic ratios, growth and arithmetic; Statistics owns generic trend methods. Accounting owns recognition, classifications, statements and consolidation; Reporting owns presentation and comparative context; Analytics owns KPI definitions and interpretation; Ledger Core owns recorded balances. No changes outside Calculations.

## Path dispositions

| Inventory path | Proposed owner and disposition |
|---|---|
| `ratios_statements/Cargo.toml` | Preserve manifest; trace consumers |
| `ratios_statements/src/lib.rs` | Compatibility forwarding only |
| `ratios_statements/src/comparative.rs` | Analytics / Reporting; delegate change arithmetic |
| `ratios_statements/src/consolidation.rs` | Accounting; no consolidation engine |
| `ratios_statements/src/income_statement.rs` | Accounting / Reporting; supplied totals only |
| `ratios_statements/src/interim_reporting.rs` | Accounting / Reporting; no period-close prerequisite |
| `ratios_statements/src/investor_metrics.rs` | Investment / Financial Mathematics; supplied share weights |
| `ratios_statements/src/ledger_controls.rs` | Ledger Core / Audit; no independent balance or control authority |
| `ratios_statements/src/management_accounts.rs` | Accounting; no recognition |
| `ratios_statements/src/management_pack.rs` | Reporting / Analytics; no report assembly |
| `ratios_statements/src/ratio_analysis.rs` | Analytics; delegate ratios |
| `ratios_statements/src/ratios.rs` | Financial Mathematics; no duplicate division contract |
| `ratios_statements/src/segment_reporting.rs` | Accounting / Reporting; supplied segment membership |
| `ratios_statements/src/statements.rs` | Accounting / Reporting; no statement construction |
| `ratios_statements/src/trading_account.rs` | Accounting; supplied classifications |
| `ratios_statements/src/trial_balance.rs` | Accounting using authoritative Ledger balances; no replay |
| `ratios_statements/src/working_capital.rs` | Finance / Treasury; delegate subtraction |
| `ratios_statements/src/ratio_models/mod.rs` | Compatibility only |
| `ratios_statements/src/ratio_models/liquidity.rs` | Financial Mathematics / Treasury |
| `ratios_statements/src/ratio_models/profitability.rs` | Financial Mathematics / Analytics |
| `ratios_statements/src/ratio_models/solvency.rs` | Financial Mathematics / Risk |
| `ratios_statements/src/ratio_models/efficiency.rs` | Financial Mathematics / Analytics |
| `ratios_statements/src/ratio_models/leverage.rs` | Financial Mathematics / Finance |
| `ratios_statements/src/ratio_models/coverage.rs` | Financial Mathematics / Finance |
| `ratios_statements/src/comparisons/mod.rs` | Analytics / Reporting |
| `ratios_statements/src/comparisons/horizontal.rs` | Financial Mathematics / Analytics |
| `ratios_statements/src/comparisons/vertical.rs` | Financial Mathematics / Analytics |
| `ratios_statements/src/comparisons/common_size.rs` | Financial Mathematics / Reporting |
| `ratios_statements/src/comparisons/trend_index.rs` | Financial Mathematics / Statistics |
| `ratios_statements/tests/ratio_vectors.rs` | Preserve regression vectors |
| `ratios_statements/tests/zero_denominators.rs` | Preserve typed error vectors |
| `ratios_statements/tests/authoritative_balance_inputs.rs` | Preserve authority and snapshot integration vectors |

## Numerical contract and acceptance vectors

- Current ratio 150/100 = 1.5; working capital 150−100 = 50; quick ratio (150−40)/100 = 1.1 only when supplied exclusions total 40. No implicit classification.
- Gross margin (100−60)/100 = 40%; markup (100−60)/60 = 2/3; preserve distinct denominators. Inventory turnover 600/150 = 4; supplied average basis and period required.
- Debt/equity 200/100 = 2; interest coverage 80/20 = 4; negative equity is not automatically healthy or invalid: preserve signed result and caller interpretation. Zero denominator typed undefined; missing denominator distinct from zero.
- Horizontal change 120−100 = 20 and 20/100 = 20%; zero base percentage undefined; negative base requires explicitly selected signed or absolute-base convention. Common-size 30/120 = 25%; trend index 120/100×100 = 120. No invented base period.
- EPS 120000/60000 = 2 with supplied weighted shares; no independent share eligibility. Trial balance debit 100 and credit 90 yields difference 10, not a correction; equal totals do not prove completeness.
- Reject mixed currencies without supplied authoritative conversion; reject incompatible period or measurement scope. Distinguish stock vs flow, average vs ending balances, consolidated vs standalone, restated vs original snapshots. No automatic annualisation. Exact Money and explicit rounding; ratio precision distinct from six-decimal wire. Preserve immutable snapshot IDs, as-of and knowledge times; no ledger access from pure functions.

## Duplication and migration gates

Compare ratios.rs and ratio_analysis.rs with Common Financial Mathematics and performance_measures profit/inventory; comparative with Reporting analysis and Statistics; consolidation with group_accounting; interim and segments with IFRS and Reporting; investor metrics with equity_payroll EPS and capital_valuation returns; working capital with Treasury FX. One canonical implementation per equivalent equation and error contract. Preserve all public signatures and consumer features until dependency availability, normalized equation parity, signed/zero/missing cases, currency and temporal consistency, and integration tests pass. Missing canonical API blocks migration, never authorizes a fallback. No source deletion or Common redesign. OVL-058,069,071,072,073,116,210 remain open. Acceptance vectors are specifications, not executed Rust tests.
