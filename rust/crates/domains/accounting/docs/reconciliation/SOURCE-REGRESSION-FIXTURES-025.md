# Regression fixtures 025
All scenarios are proposed, not executed. Exact decimal values are illustrative. Use canonical Common types once contracts resolve.

| ID | Fixture | Expected |
|---|---|---|
| R025-01 | A→B 100 USD and B→A 100 EUR | No automatic match; approved translation evidence required |
| R025-02 | A→B and A→B, equal currency and amount | Reject mirrored-pair match |
| R025-03 | Same transaction ID twice | Reject self-match |
| R025-04 | Retry pair in reversed order | Same outcome, one elimination |
| R025-05 | Failure between match updates and elimination creation | Atomic rollback or authoritative recovery, no partial success |
| R025-06 | 1001 eligible transactions | Complete snapshot traversal |
| R025-07 | Pending cash receipt 50 | Committed balance unchanged |
| R025-08 | Void committed receipt twice | At most one authorised reversal |
| R025-09 | Attempt to post voided entry | Invalid transition |
| R025-10 | Opening cash 100, committed receipt 20 | Running balance 120 |
| R025-11 | Concurrent identical cash account code | One authoritative registration |
| R025-12 | Numerator 1, denominator 0.5 | Ratio 2, not 1 |
| R025-13 | Denominator zero | Explicit undefined outcome |
| R025-14 | Assets 100, liabilities plus equity 99.999 | Exact gap disclosed; display rounding not proof of balance |
| R025-15 | Included departments A/B, active C excluded by inclusion | C receives no allocation |
| R025-16 | Headcount A=1 B=3, pool 100 | Approved allocation 25/75; exact conservation |
| R025-17 | Missing revenue driver | Explicit incomplete evidence, not fabricated zero |
| R025-18 | Expense budget 100, actual 80, revenue 150 | Expense variance 20 favourable under explicit convention |

Tests require authoritative fixtures, snapshot identity, policy revision and receipt evidence where relevant. Preserve legacy outputs as migration fixtures, not correctness oracles. No Common or Calculations implementation inspection.
