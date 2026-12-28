# Common consumer call-site qualification 11 — Batch 238

Baseline: Benwellonedge28/Vimbai @ 20489782b237c1f0b01303cb5a7a3be3f03eb7d7. Design-only evidence; no new dependency edges or gate admission.

## Evidence
Fresh read of rust/crates/domains/invoicing/src/billing.rs, blob e8bc32b7f16aa1af84c22fb8953a6653f4848b50, first 9000 of 14570 characters; discounts.rs, blob 462992b96a941933bdaa04bec31eef96bf19f011, first 9000 of 25586 characters. Both next offset 9001. No skipped files. Remaining source and tests not inspected in this tranche.

## Billing
price_of uses fixed 0/49/199/999 table and unknown tier becomes zero. preview_upgrade uses table rather than stored plan. These are Book commercial plans, not evidence of platform monetization policy. as_number quantizes to two places and parses JSON, fallback zero; local amount parses decimal text as arbitrary JSON, so strings containing true or arrays may produce nonnumeric values, invalid syntax becomes zero. count delegates whole, inheriting unchecked u32 truncation and invalid-to-zero. Defaults 5/1/1000 are legacy policy. subscribe uses day_of and fixed 30/90/365 day cycles, unknown cycle defaults to 30 but original label retained; date_after failure falls back to today. Scoped plan get is positive evidence, not authorization proof. Lists capped 500. Preview proration tail unread.

## Discounts
Rule::from_record defaults unknown kind to amount, malformed value omits rule, malformed min_total becomes zero, missing targeting defaults all customers. fits compares dates lexically and skips date constraints when invoice date empty. is_day implementation unread. takes_off rounds percentage to 2 places but fixed amount unchanged; rejects negative discount and positive full-balance discount. save_discount accepts exactly 100 percent, creating declaration/application mismatch. Customer identifiers checked through customer_known; no claim of full access enforcement. Stored rule invalidity must be visible rather than silently broaden eligibility.

## Proposed acceptance specifications (not executed)
B238-01: required monetary inputs reject boolean, array, object, malformed text; optional defaults only for approved absence/null. Test numeric token 9007199254740993 versus decimal string and document upstream parser precision.
B238-02: count boundaries 4294967295, 4294967296, negative, fractional and string parity; reject overflow before write. Preserve explicitly approved missing defaults.
B238-03: unknown tier/cycle rejected or explicitly versioned; quote uses identified Book plan revision and currency, with historical fixed-table compatibility isolated. No platform monetization redesign.
B238-04: calendar policy distinguishes calendar month from 30-day term; test leap day, month end, invalid date, reversed period, unknown cycle. No silent date fallback.
B238-05: invalid stored rule kind/value/threshold/targeting reported, not silently omitted or broadened. Missing invoice date cannot bypass dated rule. Test inclusive start/end and malformed dates.
B238-06: reconcile 100 percent declaration with application; preserve legacy prohibition until owner approves change. Test zero, negative, exact balance and over-balance. Currency-specific quantization and deterministic rounding evidence; do not change legacy two-place outputs silently.
B238-07: scoped pagination beyond 500, stable ordering, no cross-book records; preserve historical records and explicit quote/rule version.

## Ownership and sequencing
Common owns checked numerical/calendar primitives; adapter translates decoding errors; Invoicing owns Book plan pricing, proration, discount eligibility and rounding policy. No Accounting or Ledger Core redesign. Existing FC-001–487 and 126 prerequisite routes unchanged. No source edits, Rust execution, gate closure or D4 certification. Next: read remaining billing and discount sections, then invoices/lib and payroll discovery.
