# Migration gates — ledger and subsidiary journals

1. Preserve account identifiers and historical references; retirement must not delete committed history.
2. Draft update/delete must reject committed entries; correction requires linked reversal and new intent.
3. Protected reversal binds original transaction, expected revision, authorisation and exact amounts; retry resolves original receipt.
4. Snapshot verification delegates integrity to Core; missing or incomplete evidence cannot pass.
5. Trial balance and ledger queries use one scoped snapshot; statement classification remains Accounting-owned.
6. Sales, purchases, receipts, disbursements, returns and bills consume neutral authoritative facts; no duplicate recognition or money transfer execution.
7. Subsidiary views reconcile to control accounts without independent canonical balances.
8. Preserve compatibility signatures until callers and regression fixtures are verified. No tests executed.
