# Batch 044 — existing regression reconciliation

Pinned commit `2d52888d0b9532e0b9586e251aad44dc9bfca575`. Accounting source characters 95001–105000 of ledger_book.rs (b731637df0705af6ef46e90deb17a36e310a53f0) and subsidiary_journals.rs (2ec9182d9e74ad57acaba8532a9bb11b6a430ba0). Test definitions inspected, not executed.

## Decisions

- **Signed period activity:** Preserve revenue 500, expense 300 and cash 200 for the observed sale/rent fixture.
- **Draft isolation:** Draft 900 and April posting 50 produce no March activity.
- **Cash sale and loan:** Preserve operating 500 and financing 2000, net 2500.
- **Rent outflow:** Preserve operating negative 300.
- **Equipment:** Preserve investing negative 800.
- **Opening cash:** Preserve opening 1000, movement 250, closing 1250; exclude April 999.
- **Draft cash:** No cash movement from draft 500.
- **Missing cash account:** Explicit unavailable configuration, not fabricated zero.
- **Cashbook discrepancy:** Preserve disclosure of ledger 250 versus cashbook 1200; compare matching snapshots.
- **Journal children:** Preserve two scoped line records linked to committed parent; test atomic failure.
- **Settlement:** Invoice 1000 and receipt 1000 clear debt without new revenue; reconcile both subsidiary views.
- **Missing money account:** Refuse receipt without authoritative account.
- **Disbursement:** Require appropriate approved treatment/account, not always expense.
- **Large exact amount:** Preserve 123456789012345678901.550000 exactly through wire and commitment.
- **Missing chart:** Reject missing purpose mapping; accept alternative account numbers.
- **Receivable ageing:** Correct fixed 30-day overdue rule using contractual due date; distinguish missing evidence.
- **Historical cutoff:** Exclude April invoice 999 from March snapshot containing invoice 100.
- **Payable source:** Preserve bill identity and amount 400; include authoritative vendor bills and settlements.
- **Calendar delegation:** Preserve leap day and year-boundary cases through Common declared contract.
- **Asset totals:** Preserve cost 105000, accumulated 13000, net 92000 for two recognised assets.
- **Disposed asset:** Retain historical row but exclude derecognised asset from current recognised totals.
- **Empty assets:** Return zero only for complete authorised empty snapshot.
- **Book isolation:** Extend existing isolation test to cross-book references and unauthorised queries.
- **Historical assets:** Correct date echo: require historical evidence or explicit unavailable result.

Accounting owns treatment; Common owns money/calendar; Ledger Services owns authoritative queries; Core owns financial integrity; adapters own durable atomic execution. No consumer allowlist. FakeGraph tests do not establish production atomicity. No upstream Rust inspected.