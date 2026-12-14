# Payments domain boundary — Revision 63

Source: rust/crates/domains/payments/PAYMENTS-DESIGN.md at ba0466dca2a0e33d60f482d6bab25210bc2128e7. Full retrieval 87,704 characters; selected ownership passages reviewed, not a source-code audit.

Evidence: preserve gross payments, fees, refunds, reserves and net settlement separately; fees use provider evidence or explicitly identified estimates; Payables and Receivables own obligation allocation rules; original currency and amount preserved; no binary floating-point authoritative arithmetic, silent zero fallback or unexplained over-allocation.

| Capability | Disposition | Acceptance criterion |
|---|---|---|
| Gross/net bridge | Pure composition candidate only if unique; otherwise delegate Common Money | 100 gross less 3 fee = 97 net; separately supplied refund and reserve adjustments; signed components and reconciliation residual explicit |
| Fee mathematics | Delegate generic percentage and fixed fee arithmetic to Financial Mathematics | 100 × 0.03 = 3; actual provider fee distinct from estimate; missing fee not silently zero |
| Minor units | Delegate Currency metadata and Money conversion | 123 minor units with exponent 0 = 123; exponent 3 = 0.123; provider contract explicit |
| FX settlement | Delegate Financial Mathematics and Market Data | 100 USD × 0.9 EUR/USD = 90 EUR; original preserved; missing rate error; direction explicit |
| Partial allocation | Delegate generic exact allocation; obligation rules outside | 97 allocated as 60 + 37; 98 rejected unless explicit separately supplied credit capacity; residual deterministic |
| Refund and chargeback | Pure signed arithmetic only | 100 less 20 refund = 80 before other adjustments; do not infer lifecycle or payment confirmation |
| Reconciliation difference | Delegate exact subtraction | expected 97 vs observed 96.99 yields -0.01; no automatic tolerance or settlement status |
| Tax and recognition | Taxation and Accounting supply determinations | No inferred tax eligibility, journal or recognition from fee arithmetic |

No payment initiation, custody, provider calls, persistence, matching workflow, authentication or ledger replay in Calculations. Inputs carry currency, rate direction, precision, rounding policy and numerical methodology version. Preserve estimates as estimates. No implicit cross-currency addition. Canonical API availability, consumer migration and regression equivalence required before retiring any existing implementation. OVL-065, OVL-066, OVL-116, OVL-210 remain open. No new Payments calculations package justified. No Common, domain or Ledger Core changes.
