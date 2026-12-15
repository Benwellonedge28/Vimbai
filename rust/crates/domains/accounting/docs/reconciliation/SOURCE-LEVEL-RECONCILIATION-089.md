# Batch 089 — source reconciliation
Pinned commit: 2d52888d0b9532e0b9586e251aad44dc9bfca575.

- bookkeeping.rs, blob 983a9285e96cae8dc042f0d7b786034143fca058, characters 35001–40000; next 40001. Tests explicitly expect unchanged capital despite contributions and withdrawals, pre-movement running balances, and bank-only receipts/payments. Correct these expectations; preserve exact large amounts and exclusion of evidenced non-credit sales from debtor control.
- taxes.rs, blob d3f16760b78d8f5818cd7df7d0d7e31c1afd9f1d, characters 45001–50000; next 50001. Preserve idempotent provisioning and exact gross/net discount conservation. Replace default zero tax with explicit applicability evidence; fully discounted transactions may be valid. Taxation owns statutory determination; Accounting owns recognition; Common owns reusable arithmetic.
- exchange.rs, blob e42bd492c01c6bf26602139aa5dbd83784e7f7ba, characters 5001–8468, EOF. Opposite signed movements are counted as opposite gain/loss; retain original correction lineage and applicable realisation and presentation policy. Preserve exact signed net, period validation and account-number independence. Historical classifications must be bound to snapshot and policy revisions. Ledger Services owns complete query evidence; no separate balance engine.

Tests are specifications, not executed. No upstream implementation inspection or repository writes.
