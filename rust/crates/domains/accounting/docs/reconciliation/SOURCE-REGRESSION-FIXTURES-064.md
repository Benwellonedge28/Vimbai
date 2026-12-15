# Regression specifications 064

Unexecuted acceptance scenarios.

| ID | Scenario | Input | Expected |
|---|---|---|---|
| 064-01 | Rehearsal | Preview a receipt of 200 | No financial or register mutation |
| 064-02 | Stale rehearsal | Change policy revision after preview | Revalidate or reject stale intent |
| 064-03 | Settlement | Recognised receivable 500, receipt 200 | Receivable 300; no new revenue |
| 064-04 | Supplier settlement | Recognised payable 500, payment 200 | Payable 300; no new expense |
| 064-05 | Independent events | Two same-day receipts of 100 from same customer | Both distinct identities accepted |
| 064-06 | Retry | Repeat identical settlement identity | Original durable receipt; no duplicate |
| 064-07 | Missing receipt | Submission returns no journal identity | Unknown outcome, not posted |
| 064-08 | Noncash fact | Recognise accrued expense without cash account | Valid policy treatment without cash dependency |
| 064-09 | Extensibility | New authorised event type | Resolve registered treatment or explicit unsupported result |
| 064-10 | Ambiguous name | Two customers match same words | No posting until identity resolved |
| 064-11 | Historical position | January 1000, February receipt 200; query January | 1000 |
| 064-12 | Interval opening | Opening 1000, prior receipt 500, interval payment 200 | Opening 1500, closing 1300 |
| 064-13 | Pending history | Pending receipt 200 | No committed balance movement |
| 064-14 | Reversed history | Receipt 200 and later reversal | Historical before reversal includes receipt; after reversal net zero |
| 064-15 | Mixed currency | USD 100 and EUR 100 without rate | Separate positions; no combined 200 |
| 064-16 | Denomination | EUR 100 converted to USD 110 | Original EUR 100 and functional USD 110 remain distinct |
| 064-17 | Completeness | 1001 cash accounts | All included or explicit incomplete status |
| 064-18 | History completeness | 10001 cash entries | Complete indexed snapshot or explicit incomplete status |
| 064-19 | Period gap | January open, February closed | January remains open; no misleading earliest-open claim |
| 064-20 | Closure policy | Close mid-month | Allow only under explicit authorised policy |
| 064-21 | Reopening | Reopen closed period with reason | Immutable decision history; no journal rewrite |
| 064-22 | Concurrent close | Posting and closure race | Authoritative atomic precondition determines outcome |
| 064-23 | Malformed period | Invalid short period identifier | Typed validation error, no panic |
| 064-24 | Historical reporting | Query open fiscal interval | Statements available without closure |
