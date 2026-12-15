# Regression specifications — 040

Not executed. Each case must assert authoritative scope, exact values and explicit completeness where applicable.

| ID | Case | Input | Expected |
|---|---|---|---|
| B040-01 | AR settlement | Invoice 1000, payment 600, credit 100 | Outstanding 300; reconcile committed movements |
| B040-02 | AP settlement | Bill 1000, payment 600 | Outstanding 400 |
| B040-03 | Discount | Invoice 1000 discount 50 | Recognised receivable 950, not gross |
| B040-04 | Future payment | Payment after snapshot | Exclude from historical balance |
| B040-05 | Pending payment | Uncommitted payment | Do not reduce committed balance |
| B040-06 | Vendor bills | Bill exists only in vendor bill records | Include authoritative obligation once |
| B040-07 | Duplicate purchase | Purchase and bill reference same obligation | Recognise once |
| B040-08 | Due date | Invoice 45 days old due in 60 days | Not overdue |
| B040-09 | Short terms | Invoice 10 days old due in 5 days | Overdue |
| B040-10 | Invalid date | Malformed invoice date | Explicit evidence error |
| B040-11 | Missing date | No due date | Disclose missing evidence and approved fallback |
| B040-12 | Large book | 2001 obligations | Complete totals or explicit incomplete result |
| B040-13 | Counterparty | Unknown customer name | Use identifier, not invented name |
| B040-14 | Asset history | Asset acquired after requested date | Exclude from historical recognised assets |
| B040-15 | Asset disposal | Asset sold after snapshot | Include at earlier date if recognised |
| B040-16 | Asset status | Fully depreciated but still held | Do not infer derecognition |
| B040-17 | Asset limit | 5001 assets | Complete snapshot or explicit incompleteness |
| B040-18 | Legacy hash | Known valid legacy stamp | Verify using historical encoding |
| B040-19 | Missing predecessor | Non-genesis record without predecessor | Reject incomplete chain |
| B040-20 | Truncated chain | Valid prefix missing authoritative tail | Do not certify complete history |
| B040-21 | Deletion | Committed entry with altered status | Refuse deletion |
| B040-22 | Storage error | Journal lookup unavailable | Propagate error, do not treat as absent |
| B040-23 | Snapshot validation | Balanced lines but unverified commitment | Do not certify financial snapshot |
| B040-24 | Reversal | Original reference already ends -R | Use stable correction identity, not suffix uniqueness |
