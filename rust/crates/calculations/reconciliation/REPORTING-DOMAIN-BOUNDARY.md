# Reporting domain boundary — revision 35

Evidence: domains/reporting/REPORTING-DESIGN.md, pinned repository commit ba0466dca2a0e33d60f482d6bab25210bc2128e7. Continuation retrieval completed (105572 characters); ownership passages extracted, not a source-code audit.

The design explicitly prohibits reproducing Reporting Calculations mathematics in Reporting. It identifies esg.rs and xbrl.rs for reconciliation and assigns report fact mapping to Reporting. Its closing ownership statement separates ledger truth, accounting meaning, mathematical results and report composition.

| Capability | Disposition | Acceptance gate |
|---|---|---|
| reporting/esg.rs | Preserve unique numerical composition; delegate unit conversion, statistical and valuation primitives; Environmental supplies measurement semantics | Reject incompatible units; preserve missing data and methodology versions; reconcile totals |
| reporting/xbrl.rs | Retain only unique numerical checks or aggregation; Reporting owns mapping and structured output | No taxonomy parsing or serialization in pure kernels; validate supplied weights and contexts; no fabricated facts |
| reporting/analysis.rs | Reconcile with Analytics, Statistics and ratios packages | One implementation per formula; explicit undefined denominators |
| Segment and interim mathematics | Preserve unique numerical compositions; Accounting supplies recognition and segment policy | No double counting; distinguish interim estimates from posted facts; reconcile supplied totals |
| Comparative reporting | Delegate generic ratios and growth to Financial Mathematics | Comparable currency, units, periods and explicit missing observations |
| Tax reporting | Taxation supplies applicable rules; reuse tax kernels; Reporting composes output | No duplicate tax formulas; preserve rounding and effective-date context |

Pure functions accept immutable explicit inputs and return typed values, errors and numerical diagnostics. No database, network, clock, report lifecycle, regulatory submission or policy selection. Missing canonical APIs block migration; do not create local fallback implementations. Preserve compatibility until reference vectors, edge cases, consumer parity and numerical equivalence pass. OVL-071, 072, 073, 074, 116, 210 remain open. No deletion authorised. Common, Domains and Ledger Core remain frozen.
