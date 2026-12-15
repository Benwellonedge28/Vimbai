# Proposed regression fixtures 059

Not executed. Each scenario requires scoped authorised evidence unless testing its absence.

| ID | Scenario | Expected outcome |
|---|---|---|
| 059-01 | Suspense credit 500 with verified credit item | Dr suspense 500; Cr destination 500 |
| 059-02 | Suspense debit 80 with verified debit item | Dr destination 80; Cr suspense 80 |
| 059-03 | No original item | Needs evidence; no posting |
| 059-04 | Outstanding 100; request 101 | Reject excess |
| 059-05 | Outstanding 100; clear 40 | Remaining 60 |
| 059-06 | Two distinct items each 500 same day | Both may clear independently |
| 059-07 | Same item retry with changed human reference | No duplicate financial effect |
| 059-08 | Concurrent clearings 70 and 60 against 100 | At most 100 committed; stale revision rejected |
| 059-09 | Cross-book item | Reject |
| 059-10 | Large exact amount 123456789012345678901.55 | Preserve digits if supported by authoritative wire contract |
| 059-11 | Closed interval | Apply authorised correction policy; no silent backdating |
| 059-12 | Missing side | Reject |
| 059-13 | Debtor display name changes | Stable claim identity remains searchable |
| 059-14 | Two debtors with identical names | Distinct identities |
| 059-15 | Same date write-offs on separate claims | Both independently eligible |
| 059-16 | Write-off listing beyond 5000 | Complete paginated snapshot |
| 059-17 | Equal date and debtor sort keys | Stable unique tie-break |
| 059-18 | Allowance 450 to 200 | Release 250 |
| 059-19 | Allowance 450 to zero | Release 450 |
| 059-20 | Allowance zero to zero | No-change outcome; no journal |
| 059-21 | Negative allowance target | Reject invalid target |
| 059-22 | Two authorised assessments same day 450 then 500 | Second posts 50 against current revision |
| 059-23 | Concurrent assessments from same revision | Stale assessment re-evaluated; no double charge |
| 059-24 | Historical allowance query with later adjustment | Return as-of position and matching history |
