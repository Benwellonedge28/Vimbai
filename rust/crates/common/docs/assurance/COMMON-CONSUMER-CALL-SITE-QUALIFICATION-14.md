# Common consumer call-site qualification 14 — Batch 241

## Evidence and scope
Pinned commit `20489782b237c1f0b01303cb5a7a3be3f03eb7d7`; `rust/crates/domains/invoicing/src/invoices.rs`, blob `335e05b4be96c757ee25c456bca5050f47399593`, characters 9001–18000, next offset 18001, total 35206. Static inspection only. No new dependency edges, source edits, implementation admission or gate closure. Common frozen; Accounting independent; Ledger Core untouched.

## Findings and proposed qualification
| ID | Evidence | Candidate correction |
|---|---|---|
| INV-241-01 | held_invoice lists 500 | Complete scoped indexed lookup |
| INV-241-02 | Duplicate check then create | Atomic scoped uniqueness |
| INV-241-03 | No explicit nonempty invoice number check | Required identifier validation |
| INV-241-04 | total_amount uses amount_or_zero | Required exact input |
| INV-241-05 | quantity uses Money decoding | Qualify quantity semantics without duplicating Common |
| INV-241-06 | quantity, unit_price, amount independent | Validate line arithmetic under explicit rounding policy |
| INV-241-07 | Manual discount added before aggregate validation | Reject negative individual discount even when aggregate positive |
| INV-241-08 | Dates compared lexically | Checked calendar semantics |
| INV-241-09 | Missing invoice date replaced by stamp | Consistent document date |
| INV-241-10 | Any recognized initial status accepted | Explicit lifecycle admission |

## Update integrity
update_invoice checks total only when supplied, recalculates amount_due only when discount supplied, does not refresh discount breakdown, accepts empty items, silently retains old items for malformed array input, and does not revalidate due date or lifecycle transitions. Example: gross 1000, discount 100, due 900; update gross and matching lines to 1500 without discount leaves due 900 instead of 1400. Static trace, not executed. Construct complete candidate, validate all fields, recompute dependent amounts, enforce revision and atomic persistence. Preserve historical versions; no silent recalculation of existing records.

## Payment and authority
record_invoice_payment requires positive amount and creates PAYMENT before reading previous paid amount. Remaining function and Store transaction guarantees unread; atomicity, retry and concurrent update risks are provisional. Existing document_money named_currency and exchange_rate interfaces remain authoritative. No tax calculation verified in this segment; no new ledger posting route.

## Proposed regression evidence
Test missing/blank invoice identifier; duplicate concurrent creation; lookup beyond 500; missing and malformed amounts; inconsistent quantity times price; negative manual discount offset by positive automatic discount; invalid calendar dates; invalid initial status; items-only and total-only updates; malformed/empty items; stale discount breakdown; due date before issue; revision conflict; payment retry and injected failure (pending Store qualification). Verify exact wire values, unchanged records on rejection, book isolation and historical replay. All tests unexecuted. Preserve OVL-001–300, CO-01–20, DA-01–36, FC-001–487 and 126 prerequisite routes; no admission changes.

## Next
Read invoices.rs from offset 18001; complete payment logic and tests, then lib.rs. All assurance gates remain open.
