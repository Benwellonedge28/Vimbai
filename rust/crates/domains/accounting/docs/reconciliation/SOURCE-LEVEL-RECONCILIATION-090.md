# Source reconciliation 090
Baseline: 2d52888d0b9532e0b9586e251aad44dc9bfca575.

| Source | Blob | Read range | Next |
|---|---|---|---|
| taxes.rs | d3f16760b78d8f5818cd7df7d0d7e31c1afd9f1d | 50001–50731 | EOF |
| bookkeeping.rs | 983a9285e96cae8dc042f0d7b786034143fca058 | 40001–45000 | 45001 |
| measures.rs | dc3b7145293f51943be5b280100db4183e46ec63 | 1–5000 | 5001 |
| find.rs | de1be055ecc52582b15f1f61e20f5b059b2568fe | 1–5000 | 5001 |
| progress.rs | 2897593088cd6ecdf41b3c31551d45945e927a63 | 1–5000 | 5001 |

Progress explicitly avoids forecasts and mandatory closure; preserve actual/projection distinction and pending counts. Local Gregorian conversion, leap and month functions overlap declared Common calendar ownership; delegate through declared contract, flag missing API rather than copy. Day-only windows need explicit temporal precision and snapshot semantics. Measures are stored definitions, with six source kinds and money/percent/count units; preserve configurable definitions, extend via typed, versioned expressions with unit/currency checks, cycle validation and authoritative source references. Default labels must not conflate revenue with cash receipts. Analytics owns generic analysis; Accounting owns financial semantics. Search currently scans ledger entries and chart, caps each at 50, rejects one-character queries and matches source module text. Delegate authoritative retrieval to Ledger Services; use scoped stable cursors, configurable budgets, access checks and lifecycle-aware results. Do not dispatch by consumer name. Bookkeeping tests preserve capital-based earnings 1800−1000+150−200=750 and loss 300; preserve exactness, qualify incomplete-record estimates. Reconciliation test marks equal balances reconciled without statement lines; correct certification while preserving balance comparison and exclusion of drafts. Petty cash tests preserve account resolution and posting; require fund and receipt binding. Taxes EOF: negative discount rejected; preserve validation, classify surcharges separately; fully discounted documents need applicability evaluation rather than blanket refusal.

No Common or Calculations Rust inspected. No repository writes. All proposed changes are design only.
