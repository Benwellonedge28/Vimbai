# Purchases boundary — Revision 68
Source: rust/crates/domains/purchases/PURCHASES-DESIGN.md at ba0466dca2a0e33d60f482d6bab25210bc2128e7. Full retrieval 104,084 characters; selected passages reviewed. Historical defect: record_transaction uses direction >= 0 while movement returns zero for discounts and unknown types, causing stamped/replayed balance disagreement. Do not implement a second replay engine.

| Capability | Disposition | Acceptance test |
|---|---|---|
| Trade discounts | Common Financial Mathematics; Purchases supplies terms | 100 x (1-0.1)=90; sequential discounts not additive unless specified |
| Settlement discounts | Payables supplies eligibility and recognised movement; Common Money | 100 obligation less recognised 5 discount less 95 settlement = 0; no eligibility inference |
| Purchase price variance | Existing variance/cost_accounting candidate; Costing owns methodology | 10 units x (12-10)=20 actual-minus-standard; align units and currency |
| Quantity variance | Existing variance candidate; explicit baseline and sign | 12 actual versus 10 standard at 5 = 10; no assumed favourability |
| Landed cost | Costing supplies eligible components; Common allocation | Freight 100 split 3:2 = 60+40; preserve residual and currency |
| Returns | Purchases supplies original acquisition evidence; Costing supplies valuation | 2 units at supplied historical cost 12 = 24; no current price substitution |
| Tax-inclusive arithmetic | Taxation supplies applicable basis and rate; delegate generic arithmetic | 115 inclusive at supplied 15% single rate = 100 base +15 tax; no assumed recoverability |
| Unit and FX conversion | Common Units, Currency, Market Data and Financial Mathematics | Reject incompatible dimensions or missing FX; preserve original amounts |

No new Purchases calculations package. No creditor registry, purchase lifecycle, replay, tax eligibility, accounting recognition or posting. Unknown movement must be rejected or explicitly unresolved, never silently zero. Historical discrepancies require Accounting/Payables reconciliation, not a mathematical rewrite of posted evidence. Exact Money and explicit rounding stage, no fixed two-decimal assumption. Preserve consumers until canonical API and equivalence verified. OVL-063, OVL-079, OVL-116, OVL-210 remain open. Common, Domains and Ledger Core unchanged.
