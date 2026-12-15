# Regression specifications 030
Not executed.

1. **Currency precision** — Convert under zero-, two-, three- and six-decimal policies; match declared rounding.
2. **Invalid same-currency rate** — Malformed or zero supplied rate is rejected.
3. **Missing FX rate** — Foreign document without approved rate yields unresolved decision.
4. **Rate provenance** — Wrong pair or effective date fails validation.
5. **Allocation** — Converted components reconcile to total with explicit residual.
6. **Original evidence** — Original currency and amounts survive conversion and replay.
7. **Functional currency** — Presentation currency change does not alter posting currency.
8. **Account rename** — FX classification unchanged after display name change.
9. **Settlement identity** — Different consumer labels with same evidence yield same treatment.
10. **FX reversal** — Reversal offsets original classification without fabricated gain.
11. **Complete history** — 4001 entries produce complete totals or explicit incomplete result.
12. **Exact input** — 9007199254740993 remains exact or explicitly rejected at boundary.
13. **Invalid amount** — Malformed numeric input never becomes zero.
14. **Direction** — Missing direction rejected rather than assumed inflow.
15. **Cash reconciliation** — Opening 100 plus flows 20 and FX effect 3 equals closing 123.
16. **Noncash event** — Depreciation excluded from direct cash flows.
17. **Initial investment** — Initial 100 outflow and later 130 inflow yield cumulative 30.
18. **Unequal lists** — Inflows [10], outflows [2,3] yield total 5.
19. **Forecast isolation** — Projected schedule cannot mutate actual ledger.
20. **Historical version** — Legacy schedule reproduces original totals; corrected version linked separately.
