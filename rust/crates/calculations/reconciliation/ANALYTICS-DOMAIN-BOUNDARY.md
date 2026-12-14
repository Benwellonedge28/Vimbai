# Analytics domain boundary — Revision 31

Evidence: `rust/crates/domains/analytics/ANALYTICS-DESIGN.md`, pinned commit `ba0466dca2a0e33d60f482d6bab25210bc2128e7`. Continuation retrieval completed (126999 characters returned); comparison based on extracted ownership passages, not source-code verification.

The design states that Statistics owns general forecasting and prediction, Financial Mathematics owns compound growth, and existing variance implementations remain authoritative pending approved consolidation. It identifies ten calculation components for reuse or reconciliation. The following dispositions are design requirements, not proof of existing equivalence.

| Existing component | Disposition | Verification gate |
|---|---|---|
| ratios_statements/ratio_analysis.rs | Delegate generic ratios; retain only distinct pure compositions | Zero denominator, negative equity, unit consistency |
| ratios_statements/investor_metrics.rs | Delegate return mathematics; retain unique indicators | Cash-flow timing and benchmark parity |
| ratios_statements/working_capital.rs | Pure supplied-input composition only; no balance retrieval | Sign conventions and currency consistency |
| ratios_statements/comparative.rs | Delegate generic change arithmetic | Zero and negative baselines, missing periods |
| performance_measures/scorecard.rs | Pure weighted scoring; Analytics selects KPI definitions and weights | Weight validation, missing observations, directionality |
| performance_measures/profit.rs | Reuse canonical ratio and costing functions | Revenue zero, losses, exact monetary inputs |
| performance_measures/inventory.rs | Pure turnover indicators; Inventory supplies authoritative quantities | Zero inventory, compatible periods and units |
| reporting/analysis.rs | Consolidate duplicate analytical formulas; no report generation | Consumer parity and reproducibility |
| variance/ | Preserve existing mathematical access until Cost Accounting equivalence is proven | Signed variance, decomposition conservation |
| budgeting/forecasting.rs | Delegate general forecasting to Statistics | Horizon, missing values, uncertainty, model version |
| treasury_fx/analytics.rs | Retain only specialised pure treasury compositions | Currency consistency, canonical return mathematics |

Analytics owns metric semantics, interpretation, benchmark selection, causation assessment, projections and dashboard lifecycle. Calculations must not access ledger balances, persistence, entitlements, clocks or networks. Inputs carry explicit units, periods, currency and missing-data status; approximate outputs carry uncertainty. No zero substitution for missing values. No generic forecasting or optimisation fallback when canonical APIs are absent. Preserve existing consumers through compatibility adapters until numerical equivalence and migration are verified. OVL-051, 063, 064, 073, 116, 204 and 210 remain open. No deletion authorised.
