# Expense and accrual migration gates 117

- Commitment lookup: bind book, operation identity, request fingerprint and authoritative receipt. None must not be interpreted as proof of absence when the outcome is uncertain.
- Expense creation: preserve exact amounts and atomic expense/journal/cash evidence. No separate cash mutation or successful response before durable receipt.
- Accrual creation: distinguish coverage, recognition and recording dates; use canonical calendar and Money contracts. Preserve origin identity.
- Reversal: verify original effects, enforce linked reversal uniqueness, never erase original entries.
- Prepayment creation: distinguish payment evidence from coverage and recognition; no fabricated payment date.
- Release: enforce remaining carrying amount, stable occurrence identity and exact residual conservation; recover original receipt on retry.
- Queries: authoritative scope, snapshot and pagination; distinguish provisional, committed and incomplete records.

## Proposed acceptance cases (not executed)
1. Lost expense response: retry returns original receipt, no second journal or cash movement.
2. Same expense identity with changed amount: reject conflict.
3. Accrual reversal repeated: original outcome, no second reversal.
4. Prepayment 100 released as 33.33, 33.33, 33.34: exact zero remaining.
5. Release exceeding remaining amount: reject without mutation.
6. Unknown commitment during partition: no replacement operation identity.
7. Cross-book receipt lookup: deny without disclosing existence.
8. Historical list across concurrent writes: stable snapshot or explicit incomplete result.

Ledger Core validates, execution coordinates, adapter commits, Ledger Services supplies authoritative evidence. Accounting owns treatment. No upstream implementation changes. Ledger book and subsidiary journals signature inventories remain pending.
