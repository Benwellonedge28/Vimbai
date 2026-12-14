# Source reconciliation 127

Pinned source commit: 77fab4aae4704665ce848f2b9cacdaf500b8b285. Persistent context 26e0d0ee-68b1-4ba3-b5a1-3e4b5e685e7f. Seven files retrieved through EOF with automatic pagination; selected lines inspected, not exhaustive semantic verification. No Rust tests executed. No repository modifications.

## IFRS
- instruments.rs (8e0c5944060062c087e671ad3e16656578d55633): fixed PD multipliers 3, 2.5, 10; simplified loss-rate fallback .01; failed Money conversion zero. Require supplied validated risk parameters, explicit conversion errors, canonical discounting; Accounting owns classification and recognition, Contracts supplies terms, Risk owns model inputs. Verify SPPI and hedge methodology before migration.
- lease_accounting.rs (2b66abec32d10f3036e60d81973ece304bf11d5c): payment amount times 12, sale-leaseback term times 12 and rate divided by 12, transfer_qualified based on PV >= 90% fair value. Require explicit frequency, dates, rate convention, checked period arithmetic and Accounting determination; canonical Financial Math PV and interest. Inspect zero and negative rate branches before migration.
- revenue.rs (6a8ea2b7a39b2cc8654391686035a8638e478d8c): missing progress defaults zero; failed Money conversion zero. Distinguish missing evidence from zero progress. Accounting owns recognition and modifications, Contracts terms; Common exact allocation and discounting. Fixture transaction price 900, SSP 600 and 400 gives 540 and 360; conserve total with explicit rounding.
- share_based.rs (62d9b81087b6c0b6a5b4d4bba241368e82ec53af): local option formula, fixed three-year performance period, failed Money conversion zero. Valuation owns pricing, Statistics distributions, Accounting recognition; explicit time and model inputs, typed errors. Preserve existing interfaces until verified equivalence.
- lib.rs (94617c9b8b772ae61e4735b145576c2aa7a3ace2): lease calculation/payment and provisions wrappers protected; no removal before consumer migration.

## Reporting
- analysis.rs (236645fc0ed2e3d34b6ce279d4e7af8566dd6f09): zero-denominator branches require review; KPI status thresholds 90 and 100, local fee and coverage arithmetic. Analytics supplies policy; Financial Math owns generic ratios. Distinguish missing categories from confirmed zero; require explicit denominator validity.
- lib.rs (d44c243e2b413fed5e0630036d0ed3589c77b0e3): document, project, ESG and XBRL wrappers protected pending consumer migration.

## Status and gates
Group Accounting 11/11, IFRS 9/9, Reporting 10/10 retrieved; overall 108/179 (60.3%), 71 remaining. OVL-050, 069, 070, 073, 116, 149, 150, 151, 153, 210 remain open; 0/300 closed. IFRS and Reporting remain transitional; preserve every public interface and capability until canonical API, numerical equivalence, consumer migration and independent tests establish safe retirement. No Common, Domains or Ledger Core changes. Next: Market Risk and Treasury FX.
