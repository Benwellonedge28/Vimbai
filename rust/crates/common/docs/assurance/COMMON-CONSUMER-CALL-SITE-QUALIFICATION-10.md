# Batch 237 — Non-Accounting consumer discovery and migration sequencing

Baseline: Benwellonedge28/Vimbai, commit 20489782b237c1f0b01303cb5a7a3be3f03eb7d7. Design-only qualification; no source changes or gate admission.

## Repository evidence

Literal content searches, all traversal_complete=true, next_cursor=null, skipped=[]:
- rust/crates/domains/payroll/src: stored_amount( — 2 entries searched, zero matches.
- rust/crates/domains/invoicing/src: stored_amount( — 4 entries searched, zero matches.
- rust/crates/domains/invoicing/src: Money — 4 entries searched, four content matches:
  - billing.rs: e8bc32b7f16aa1af84c22fb8953a6653f4848b50
  - discounts.rs: 462992b96a941933bdaa04bec31eef96bf19f011
  - invoices.rs: 335e05b4be96c757ee25c456bca5050f47399593
  - lib.rs: 4f93c519d8621c94721d43d2772c5b88206b17c7

No source bodies read in this batch. Negative literal matches are not evidence of absent indirect calls, aliases, whitespace variants or other decoders. Money matches may be comments or imports; no symbol binding established. Counts are search entries, not unique workspace files.

## Proposed migration sequence (not approved implementation)

M1 discover candidate consumers and inspect imports, aliases, calls and manifests; M2 classify each field as required, explicitly optional, historical or undefined, preserving evidence; M3 qualify exact token and checked integer primitives under existing Common contracts; M4 preserve legacy wire shape and persistence semantics through versioned migration; M5 specify domain-owned policy corrections; M6 verify compiled compatibility, regression, replay and resource bounds; M7 independent approval under existing G1–G7 gates. No new dependency edges. Accounting independently reconciled; Ledger Core authority unchanged. Preserve OVL-001–300, CO-01–20, DA-01–36, FC-001–487 and 126 existing prerequisite routes.

## Acceptance and next work

Inspect the four invoicing candidate bodies before classifying actual calls; search payroll for Money and alternate readers. For each verified call record path, blob, symbol, field policy, precision boundary, error translation, legacy compatibility and test obligation. Do not classify a consumer as safe solely from search absence. Verify malformed input, missing/null/zero distinctions, large integer tokens, six-place wire and historical ambiguity where applicable. No Rust tests executed; all gates remain open. Workspace discovery incomplete.
