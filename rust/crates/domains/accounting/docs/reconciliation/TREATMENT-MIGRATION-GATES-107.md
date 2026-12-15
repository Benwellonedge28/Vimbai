# Treatment migration gates — 107

1. Inventory every public and private legacy function and caller before moving it. Preserve valid observable behaviour; document defect corrections separately.
2. Resolve each legacy anchor to one semantic owner. Shared helpers delegate to Common or an admitted Calculations contract; missing interfaces remain blockers.
3. Route treatment decisions through the existing engine; test identical economic facts through two different authorised consumers and require identical semantics and one recognition identity.
4. Preserve historical results and correction chains. Compare exact amounts, currency, policy revision, effective date and evidence, not only aggregate totals.
5. Verify ledger receipt binding and atomic adapter commitment before exposing posted status. Retry uncertain outcomes using the original operation identity.
6. Compile all existing callers and run migration, concurrency, offline and failure-injection tests before removing legacy paths.

The 18 treatment acceptance cases in the companion file are design scenarios, not executed tests. The specialised module is an extension entry point, not a second framework engine. Existing perspectives remain responsible for scope and aggregation. No repository writes or upstream implementation inspection occurred in this batch.
