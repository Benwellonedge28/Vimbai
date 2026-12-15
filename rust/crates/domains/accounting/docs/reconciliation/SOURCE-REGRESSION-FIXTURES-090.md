# Regression specifications 090
Unexecuted; expected outcomes for target design.

| ID | Area | Input | Expected |
|---|---|---|---|
| 090-01 | Progress | Open period query | Committed actuals available without closing |
| 090-02 | Progress | Minute cutoff | Exclude later effective movements |
| 090-03 | Progress | Late recording | Knowledge cutoff reproduces earlier view |
| 090-04 | Progress | Leap day | Use declared Common calendar |
| 090-05 | Progress | Pending entries | Count separately from committed actuals |
| 090-06 | Progress | Forecast input | Never label projection actual |
| 090-07 | Measures | Revenue on credit | Do not label as cash received |
| 090-08 | Measures | New valid unit | Resolve declared unit contract |
| 090-09 | Measures | USD plus EUR | Require conversion evidence |
| 090-10 | Measures | Money minus count | Reject incompatible dimensions |
| 090-11 | Measures | Zero denominator | Return undefined with reason |
| 090-12 | Measures | Cyclic definitions | Reject cycle |
| 090-13 | Measures | Historical definition revision | Reproduce prior measure |
| 090-14 | Search | One-character exact account ID | Allow when policy permits |
| 090-15 | Search | 51 authorised hits | Cursor exposes remaining hit |
| 090-16 | Search | Unauthorised draft | No hit or metadata leakage |
| 090-17 | Search | Renamed account | Stable account identity retained |
| 090-18 | Search | New consumer source | No dispatch change |
| 090-19 | Bookkeeping | 1800 closing,1000 opening,150 drawings,200 contribution | Estimated profit 750 |
| 090-20 | Bookkeeping | 900 closing,1200 opening | Loss 300 |
| 090-21 | Bookkeeping | Equal balances without statement lines | Not certified reconciled |
| 090-22 | Bookkeeping | Draft journal 9999 | Excluded from committed balance |
| 090-23 | Tax | Negative discount | Reject or explicitly classify surcharge |
| 090-24 | Tax | Full discount | Evaluate zero-value applicability without fabricated tax |
