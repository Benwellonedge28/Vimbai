# Reporting internal reconciliation — Revision 86

Baseline: Revision 85 package inventory and previously reviewed Common and Domain design documents at ba0466dca2a0e33d60f482d6bab25210bc2128e7. Reporting Rev35, Environmental Rev47, Projects Rev66, Accounting Rev27, Analytics Rev31 and Common Financial Mathematics, Statistics, Units, Classification and Standards comparisons inform this decision. No fresh source audit. Conditional migration; no permanent residual approved.

| Inventory path | Proposed ownership / disposition |
|---|---|
| `reporting/Cargo.toml` | Compatibility; preserve dependencies |
| `reporting/src/lib.rs` | Compatibility facade only |
| `reporting/src/analysis.rs` | Analytics; Common Financial Mathematics ratios |
| `reporting/src/annual.rs` | Reporting composition; Accounting recognition |
| `reporting/src/documents.rs` | Documents rendering; Reporting composition |
| `reporting/src/esg.rs` | Environmental methodology; Units conversion; supplied GWP factors |
| `reporting/src/financial.rs` | Accounting authoritative facts; Reporting composition |
| `reporting/src/management.rs` | Reporting composition; Analytics KPI semantics |
| `reporting/src/project_accounting.rs` | Projects earned-value methodology; Costing settlement; Accounting recognition |
| `reporting/src/regulatory.rs` | Regulatory requirements; Reporting submission |
| `reporting/src/xbrl.rs` | Reporting fact mapping and serialization; Common Classification taxonomy |
| `reporting/src/quantitative/mod.rs` | Conditional numerical interface |
| `reporting/src/quantitative/comparative_totals.rs` | Common exact sums; Reporting comparable scopes |
| `reporting/src/quantitative/percentages.rs` | Common Financial Mathematics; explicit denominator |
| `reporting/src/quantitative/quantitative_disclosures.rs` | Reporting disclosure selection; Accounting measurement |
| `reporting/src/reconciliation/mod.rs` | Conditional numerical interface |
| `reporting/src/reconciliation/cross_footing.rs` | Candidate pure row/column cross-footing; delegate exact sums |
| `reporting/src/reconciliation/consistency_checks.rs` | Reporting semantic checks; pure discrepancy arithmetic only |
| `reporting/tests/report_arithmetic.rs` | Preserve regression tests at canonical owner |
| `reporting/tests/reconciliation_vectors.rs` | Preserve reconciliation and migration vectors |

## Numerical contracts and acceptance vectors
- Cross-footing: matrix [[10,20],[30,40]] gives rows 30,70, columns 40,60, grand total 100. Compare supplied declared total 99: discrepancy +1 (computed minus declared). Equality does not prove completeness. Missing cell is not zero; duplicate facts require caller resolution. No silent currency or unit mixing.
- Comparative totals: 120 versus 100 gives +20 and +20%; zero base yields undefined percentage, negative base requires explicit methodology. Require matching scope, period basis, currency, restatement version and source snapshot.
- ESG: 10 tonnes activity times supplied factor 2 tonnes CO2e per tonne = 20 tonnes CO2e; factor version, dimension, validity and uncertainty required. No built-in GWP or emissions policy; Environmental owns methodology. Intensity 20/100 = 0.2 tonnes CO2e per supplied output unit; zero output undefined.
- Projects: earned value 80, actual cost 100, planned value 90 gives cost variance -20, schedule variance -10, CPI 0.8; Projects selects baseline and methodology; Costing owns settlement. No independent project accounting.
- XBRL: supplied facts 60 and 40, weights +1,+1, total 100; declared 101 gives discrepancy -1. Reporting owns contexts, dimensions, taxonomy relationships, precision/decimals interpretation and serialization. Never infer compliance from arithmetic; no XML parsing in pure kernel.
- Exact Money and explicit rounding; preserve residuals; reject incompatible dimensions, missing required values and overflow. Deterministic permutation tests for exact sums, chunked versus batch parity, explicit duplicate and missing input tests. No report assembly, ledger replay, persistence, clock or policy selection.

## Migration gates
Compare reporting/analysis with ratios_statements and performance_measures; annual/financial with IFRS interim and segment and group_accounting; ESG with Environmental; project_accounting with Projects and Cost Accounting; XBRL with Reporting and Regulatory. Verify canonical API signatures, normalized formulas, precision/errors, consumers and regression parity before relocation. Missing API blocks migration, never a local fallback. Retain public compatibility until feature preservation is evidenced. Cross-footing admission requires distinct cross-domain reusable composition beyond generic summation and existing Reporting reconciliation. No Common, Domain or Ledger Core changes authorised. OVL-071, OVL-072, OVL-073, OVL-074, OVL-116, OVL-210 remain open. Tests are specifications, not executed Rust tests.
