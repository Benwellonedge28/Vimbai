# Ledger execution reconciliation 043

Pinned commit: `2d52888d0b9532e0b9586e251aad44dc9bfca575`. Both accounting source excerpts cover characters 85001–95000. Ledger blob `b731637df0705af6ef46e90deb17a36e310a53f0`; subsidiary blob `2ec9182d9e74ad57acaba8532a9bb11b6a430ba0`. Tests inspected, not executed.

## Proposed regression specifications (not executed)

| ID | Scenario | Input | Expected |
|---|---|---|---|
| 043-01 | Opening before window | Posted 100 before start, 20 inside | Opening 100; closing 120 |
| 043-02 | Opening absent | No earlier movements | Opening zero with complete evidence |
| 043-03 | Exact residual | Opening 0.000001; movement 0.000002 | Closing 0.000003 |
| 043-04 | Unknown class | Cash +10 with unmapped counterpart | Unclassified +10; incomplete |
| 043-05 | Negative unknown | Cash -10 unmapped | Unclassified -10 |
| 043-06 | Same name | Two accounts share label | Distinct identities |
| 043-07 | Renamed account | Historical name changes | Stable identity and historical label |
| 043-08 | Internal transfer | Cash A -50 B +50 | No external flow |
| 043-09 | Offset external | External receipt 50 and payment 50 | Gross flows retained when required |
| 043-10 | Mixed noncash | Cash purchase plus noncash financing | Only supported cash allocation |
| 043-11 | Missing allocation | Mixed entry ambiguous | Review/incomplete |
| 043-12 | Historical cashbook | Later deposit after report date | Compare historical not current |
| 043-13 | Closed bank | Account active during period now closed | Include historical flows |
| 043-14 | Cash scope mismatch | Different currency or book | Refuse reconciliation |
| 043-15 | Settlement | Invoice 1000 receipt 600 | Remaining 400; no new revenue |
| 043-16 | Overpayment | Receipt 1100 against 1000 | Allocate 1000; classify excess separately |
| 043-17 | Inclusive tax | Gross 115 agency tax 15 | Revenue 100, tax liability 15 |
| 043-18 | Missing tax account | Required account unresolved | No commitment |
| 043-19 | Invalid tax | Inclusive tax 150 gross 100 | Reject under applicable policy |
| 043-20 | Closed interval | Posting into protected interval | Refuse without journal mutation |
| 043-21 | Draft promotion | Draft in protected interval | Retain draft; refuse posting |
| 043-22 | Interrupted write | Journal committed before document failure | Recover original outcome without repost |
| 043-23 | Concurrent retry | Two identical requests | One durable financial effect |
| 043-24 | Conflicting retry | Same identity changed amount | Conflict; original unchanged |
