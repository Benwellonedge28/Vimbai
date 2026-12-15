# Regression fixtures 028

All are proposed acceptance scenarios, not executed. Each requires scoped evidence, deterministic result and no unauthorised ledger effect.

| ID | Fixture | Expected |
|---|---|---|
| F01 | Opening 100, recognised income 20, expense 5 | Net assets 115; opening remains 100; cash separately derived |
| F02 | 1001 fund records | Complete scoped result or explicit incomplete status |
| F03 | Missing income/expense classification | Indeterminate, no guessed posting |
| F04 | Restricted grant transfer | Restriction and both dimensions preserved |
| F05 | Retry same fund transaction | Same authoritative outcome, no duplicate |
| T01 | 4001 posted tax movements | Complete opening and closing reconciliation |
| T02 | Same settlement from two consumer types | Identical treatment |
| T03 | Tax payment versus input tax recovery | Distinct movement classes |
| T04 | Refund and reversal | Correct signed effects and original references |
| T05 | Missing tax determination | Explicit unresolved state |
| X01 | Partial settlement at configured six-decimal precision | Conservation under declared rounding policy |
| X02 | Full settlement | Zero residual carrying balance |
| X03 | Excess settlement | Explicit excess allocation, not silent loss |
| X04 | Negative settlement | Explicit correction evidence required |
| X05 | Unmatched settlement | Remains unmatched, no guessed document |
| X06 | USD and EUR exposures | Separate currency pairs and rate evidence |
| X07 | Equal foreign asset and liability with rising rate | Opposite gain/loss effects |
| X08 | Stale or missing rate provenance | No authoritative revaluation |
| X09 | Repeated revaluation at unchanged snapshot and rate | No duplicate effect |
| X10 | Interrupted submission | Resolve original receipt before retry |

Run against legacy fixtures and new interfaces; preserve historical records, version corrected behaviour, and verify adapter atomicity and Core invariants. No test pass claimed.
