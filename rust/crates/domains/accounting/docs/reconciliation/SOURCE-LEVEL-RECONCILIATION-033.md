# Source-level reconciliation 033
Pinned commit: 2d52888d0b9532e0b9586e251aad44dc9bfca575. First 5000 characters per file; not full-body verification.

## Trading account — 06721c1c7279e54b3affa0a2e18608cbfcef2a8e
Preserve generate/list and stored historical figures. compute uses optional monetary inputs, net sales, stock and manufacturing cost components, and zero margin on zero sales. Require explicit completeness and authoritative Inventory/Costing evidence for actuals; distinguish simulations. Delegate generic ratios and rounding to Common; retain historical zero-margin compatibility only under legacy version. Bind statement to snapshot, policy, currency and evidence. Caller timestamp is not trusted recording time. Invalid stored details must not silently become empty evidence.

## Measures — dc3b7145293f51943be5b280100db4183e46ec63
Preserve row-defined measures and defaults. Six source and three unit constants constrain extensibility. Use typed, versioned definitions referencing accounting facts and declared Common units; validate dependencies, cycles, dimensions, currency, permissions and completeness. No arbitrary executable expressions. Accounting owns accounting measure semantics; Analytics owns general analytical models. No duplicate generic evaluator if an authoritative compatible service exists. Default revenue label must not imply cash receipts. Verify install behaviour and deletion semantics in remaining body.

## Find — de1be055ecc52582b15f1f61e20f5b059b2568fe
Preserve entry/account reference, description and name discovery and draft status. Actual inspected implementation searches entries and accounts, not proof of all document types. Fixed 50 per category and minimum two characters become configurable query policy with stable cursors, scoped authorization, completeness and snapshot evidence. Delegate generic indexing/search where available; do not create a new search platform. Exact reference lookup may permit one character. Do not expose unauthorized metadata.

## Progress — 2897593088cd6ecdf41b3c31551d45945e927a63
Preserve actuals, like-for-like comparisons and unposted disclosure. Local leap/date conversion duplicates declared Common calendar authority; delegate subject to interface verification. Use explicit effective/recorded/knowledge times and consistent snapshot across ledger, cash, obligations and tax. Support subday queries only with sufficient source precision; disclose day-only evidence. No forecast mixed with actuals. Pending entries do not invalidate committed totals; disclose completeness separately. Comparison policy must explain unequal calendar lengths.

## Gates
No Common or Calculations Rust read; no upstream modifications. Missing declared API is a blocker, not permission to duplicate. Full source, caller, executable tests and original master merge remain open.
