# Batch 050 regression specifications

Not executed. Use authoritative snapshot, exact Common Money and established execution path.

| ID | Scenario | Expected |
|---|---|---|
| 050-01 | Missing journal | review; no repost |
| 050-02 | Invalid journal stamp | review |
| 050-03 | Missing cash record | review |
| 050-04 | Inconsistent cash amount | review |
| 050-05 | Correct direct linkage | verified |
| 050-06 | Unique legacy linkage | verified legacy only |
| 050-07 | Ambiguous legacy voucher | review |
| 050-08 | Wrong linked journal | review |
| 050-09 | Replay after release | original creation receipt |
| 050-10 | Restore register | no new financial effects |
| 050-11 | Same operation changed payload | conflict |
| 050-12 | Distinct events identical amounts | independent identities |
| 050-13 | Sub-cent valid amount | policy precision or explicit refusal |
| 050-14 | Zero schedule share | no zero journal line |
| 050-15 | Payment before coverage | actual payment date retained |
| 050-16 | Payment after coverage begins | separate liability and settlement treatment |
| 050-17 | Irregular coverage | policy schedule |
| 050-18 | Missing cash chart mapping | refuse |
| 050-19 | Tax exceeds inclusive gross | refuse |
| 050-20 | Equivalent expense retry | same receipt |
| 050-21 | Expense reference reused legitimately | distinct event accepted |
| 050-22 | Closed recognition interval | policy refusal without posting |
| 050-23 | Missing revenue account mapping | explicit unresolved outcome |
| 050-24 | Explicit recognition date | preserved in authoritative journal |
