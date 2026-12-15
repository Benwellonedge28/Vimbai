# Ledger execution regression specifications 046

Not executed. Expected outcomes are design acceptance criteria.

| ID | Scenario | Input | Expected |
|---|---|---|---|
| 046-01 | Opening | 100 before interval, -30 and +5 inside | 75 closing; opening 100 |
| 046-02 | Whole history | 100 and 30 with no start | 130 closing; zero opening |
| 046-03 | Imported opening | opening journal 100 and movement 30 | 130, no duplicate opening |
| 046-04 | General ledger | opening 100, credits 30 and 45 | 25 asset closing |
| 046-05 | Signed revenue | 75 debit on credit-normal revenue | -75 balance |
| 046-06 | Balanced window | 75 debit and 75 credit | exact equality |
| 046-07 | Corrupt read | 10 debit, zero credit | explicit imbalance, no certification |
| 046-08 | Draft | 10 draft debit | zero committed movements |
| 046-09 | Quiet account | existing account with no movements | present with zero |
| 046-10 | Unknown account | unregistered identifier | not found, not empty |
| 046-11 | Unauthorized account | known but inaccessible | policy-safe refusal |
| 046-12 | Account filter | one side of balanced journal | scope identified; no full-book proof |
| 046-13 | Equivalent views | same account and snapshot | identical balances and rows |
| 046-14 | Concurrent posting | commit during multi-account read | one consistent snapshot |
| 046-15 | Chart change | rename during read | pinned chart revision |
| 046-16 | Backdated posting | later recording time | historical watermark reproducible |
| 046-17 | Page boundary | more rows than page capacity | no omission or duplication |
| 046-18 | Page totals | partial page of full ledger | page and complete totals distinguished |
| 046-19 | Tie ordering | same effective and recording times | stable posting and line order |
| 046-20 | Missing line | entry references unavailable line | incomplete or integrity error |
| 046-21 | Offline snapshot | remote watermark unavailable | explicit local scope and freshness |
| 046-22 | Cross-book | same account number in two books | no leakage |
| 046-23 | New consumer | unknown authorized domain | same result without engine changes |
| 046-24 | Exact amount | 123456789012345678901.55 | lossless through query and wire contract |
