# Common consumer call-site qualification 13 — Batch 240
Baseline: Benwellonedge28/Vimbai commit 20489782b237c1f0b01303cb5a7a3be3f03eb7d7.

## Evidence
- rust/crates/domains/invoicing/src/discounts.rs blob 462992b96a941933bdaa04bec31eef96bf19f011, characters 18001–25586. Complete across batches 238–240. Ten tests inspected, not executed: compulsory percentage, targeted amount, minimum threshold, optional selection, sequential order, full-balance rejection, invalid definitions, expiry, quote, required end date.
- rust/crates/domains/invoicing/src/invoices.rs blob 335e05b4be96c757ee25c456bca5050f47399593, characters 1–9000 of 35206; next offset 9001. Payment and tax integration not yet inspected.

## Findings and acceptance specifications
- Preserve legacy discount fixtures. 10 percent then 100 fixed off 1000 yields 200 off; reverse yields 190. Require stable ordering and rule-version evidence. Preserve full-balance rejection and mandatory end dates pending approved policy change.
- lines_total uses amount_or_zero per item; missing/null becomes zero. Require explicit field policy; malformed input must not create records. Test missing/null/malformed amounts and exact numeric/string parity within retained precision.
- check_total accepts absolute drift <= 0.01. Separate currency denomination, rounding and reconciliation tolerance; one minor unit is not automatically correct tolerance. Version policy, preserve historical invoices. Test signed drift at, below and above approved thresholds for 0, 2 and 3 minor digits.
- check_discount rejects negative discounts and nonpositive remaining balance, including zero total with zero discount. Classify zero-value invoices, credit documents and full discounts explicitly; no silent policy change.
- status_of checks five names, not transition legality in this helper. Inspect callers before claiming lifecycle defects.
- customer_known, duplicate check, lookup and list use 500-record scans. Test scoped lookup beyond 500, duplicate races, cross-book isolation. Require atomic uniqueness via existing persistence authority. Customer deletion calls Records::delete; downstream referential behaviour unverified. Test historical invoice preservation and deletion policy.
- Module documentation rejects a second ledger posting route; payment implementation remains unread. No new posting or dependency edge proposed.

## Boundary and next steps
Design only. Common frozen; Accounting independently reconciled; Ledger Core protected. OVL-001–300, CO-01–20, DA-01–36, FC-001–487 and 126 existing routes unchanged. No source edits, tests executed, new edges, implementation admission or gate closure. Owner approval and executable verification remain outstanding. Inspect invoices.rs from offset 9001 and lib.rs; tax integration remains unqualified.
