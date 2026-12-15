# Regression specifications — 039

Not executed. Each case requires scoped fixtures and authoritative outcome evidence.

| ID | Scenario | Expected |
|---|---|---|
| 039-01 | Cursor outside snapshot | Reject without returning unrelated rows |
| 039-02 | Cursor from another book | Reject scope mismatch |
| 039-03 | Changed snapshot | Reject or resume original watermark |
| 039-04 | Page of 2 of 5 lines | Label totals as page totals |
| 039-05 | Storage unavailable on get | Propagate unavailable, no draft fallback |
| 039-06 | Permission denied on update | Propagate denial |
| 039-07 | True not found | Allow scoped draft lookup |
| 039-08 | Posted edit | Reject without mutation |
| 039-09 | Original beyond 4000 entries | Resolve directly |
| 039-10 | Two concurrent reversals | At most one committed inverse |
| 039-11 | Identical protected retry | Return original verified outcome |
| 039-12 | Different command same identity | Conflict |
| 039-13 | Tampered original stamp | Reject protected reversal |
| 039-14 | Legacy numeric original | Require supported verified migration evidence |
| 039-15 | Closed original period | Apply approved correction date policy |
| 039-16 | Partial sales return | Bound by original remaining amount |
| 039-17 | Repeated return | No duplicate recognition |
| 039-18 | Tax rate changed since sale | Use applicable correction evidence, not blind current rate |
| 039-19 | Purchase return of capital asset | Correct original asset treatment |
| 039-20 | Return wrong counterparty | Reject mismatched evidence |
| 039-21 | Vendor bill already recognised by purchase | No duplicate liability |
| 039-22 | Failure after bill posting | Recover linked record without reposting |
| 039-23 | Foreign bill list array | Return enriched balances under compatible contract |
| 039-24 | Missing currency | Resolve authoritative book currency or reject |
