# Liabilities domain boundary — Revision 54

Source: `rust/crates/domains/liabilities/LIABILITIES-DESIGN.md`, pinned repository context commit `ba0466dca2a0e33d60f482d6bab25210bc2128e7`. Full continuation retrieval: 71,169 characters; selected ownership passages reviewed. No source implementation audit.

The design identifies monthly-only repayment calculations, floating-point provisions and f64 lease measurement. It assigns shared mathematical operations to authoritative foundations and prohibits parallel actuarial engines. The following dispositions are conditional, not deletion authority.

| Existing module or capability | Proposed disposition | Acceptance gate |
|---|---|---|
| ifrs/src/provisions.rs | Delegate probability-weighted arithmetic and discounting to Common; valuation measurement to Valuation; recognition to Accounting | Explicit probabilities, missing inputs rejected, exact Money output and residuals; no recognition decision |
| ifrs/src/lease_accounting.rs | Delegate discounting and interest to Financial Math; retain only unique numerical composition | Irregular dates, zero rate, explicit payment timing, principal and interest reconciliation |
| ifrs/src/lease_management.rs | Separate lifecycle into Liabilities/Assets; retain only distinct pure formulas | Modification and termination inputs explicit; no persistence or approval |
| equity_payroll/src/pension.rs | Delegate actuarial projections to Actuarial; reconcile with group pension module | Same assumptions and dates produce equivalent results; preserve legacy consumers |
| group_accounting/src/pension.rs | Same actuarial delegation; Accounting owns recognition | Plan asset and obligation roll-forwards conserve supplied movements; no duplicate engine |
| tax_reporting/src/provision.rs | Taxation supplies rules and rates; Accounting owns recognition; retain unique arithmetic only | Current/deferred tax inputs explicit; missing rate not zero; historical policy preserved |
| Debt schedules | Financial Math and Calendar own reusable methods; Liabilities supplies terms | Irregular periods, day-count, zero rate, final residual and early repayments |
| Contingent obligations | Valuation/Actuarial/Statistics own applicable models | Explicit uncertainty and scenario inputs; no unsupported authoritative measurement |

## Cross-cutting invariants
- Exact Money at authoritative boundaries; controlled intermediate precision, not a universal six-decimal ceiling. Approximate estimates labelled with error/rounding contract.
- No implicit monthly frequency, rate, currency conversion, probability or recognition policy. Invalid or unavailable inputs return typed errors or explicit incomplete results.
- No database, network, clock, liability register, journal, approval or settlement side effects in pure functions.
- Historical results retain input, methodology and version references externally; corrected results never silently replace evidence.
- Missing canonical APIs block migration; no local fallback engine. Verify consumers, differential tests, property tests and compatibility before retiring any implementation.

Open findings: OVL-018, OVL-070, OVL-116, OVL-150, OVL-152, OVL-154, OVL-210. No finding closed. Common, Domains and Ledger Core remain unchanged.
