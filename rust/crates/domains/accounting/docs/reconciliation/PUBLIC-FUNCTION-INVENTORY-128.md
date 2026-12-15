# Complete module inventory, batches 125–128

Pinned commit: `2d52888d0b9532e0b9586e251aad44dc9bfca575`. Complete concatenated source reads confirm 30 and 17 top-level public function declarations. This is a name inventory, not compiler-certified API compatibility.

## ledger_book.rs

Blob `b731637df0705af6ef46e90deb17a36e310a53f0`; 134226 characters.

| Function | Proposed destination / authority |
|---|---|
| `accounts` | Ledger Services query or authoritative document view; compatibility facade |
| `create_account` | Accounting chart policy; Ledger Services account resolution; adapter persistence |
| `get_account` | Ledger Services query or authoritative document view; compatibility facade |
| `list_accounts` | Ledger Services query or authoritative document view; compatibility facade |
| `update_account` | Accounting chart policy; Ledger Services account resolution; adapter persistence |
| `delete_account` | Accounting chart policy; Ledger Services account resolution; adapter persistence |
| `account_balance` | Ledger Services query or authoritative document view; compatibility facade |
| `account_period_activity` | Ledger Services query or authoritative document view; compatibility facade |
| `posted_activity` | Ledger Services query or authoritative document view; compatibility facade |
| `create_entry` | Accounting treatment or journal intent; Core validation and adapter commitment where financial effects occur |
| `protected_journal_amount` | Accounting treatment or journal intent; Core validation and adapter commitment where financial effects occur |
| `create_protected_entry` | Accounting treatment or journal intent; Core validation and adapter commitment where financial effects occur |
| `post_draft` | Accounting treatment or journal intent; Core validation and adapter commitment where financial effects occur |
| `account_postings` | Ledger Services query or authoritative document view; compatibility facade |
| `get_entry` | Ledger Services query or authoritative document view; compatibility facade |
| `list_entries` | Ledger Services query or authoritative document view; compatibility facade |
| `update_entry` | Accounting treatment or journal intent; Core validation and adapter commitment where financial effects occur |
| `reverse_entry` | Accounting correction decision; Core validation; adapter commit |
| `prepare_protected_reversal` | Accounting correction decision; Core validation; adapter commit |
| `commit_protected_reversal` | Accounting correction decision; Core validation; adapter commit |
| `delete_entry` | Accounting treatment or journal intent; Core validation and adapter commitment where financial effects occur |
| `verify_chain` | Ledger Core verification via Ledger Services evidence |
| `verify_journal_snapshot` | Ledger Core verification via Ledger Services evidence |
| `verify_journal_snapshot_at` | Ledger Core verification via Ledger Services evidence |
| `ledger_report` | Ledger Services query or authoritative document view; compatibility facade |
| `general_ledger` | Ledger Services query or authoritative document view; compatibility facade |
| `trial_balance` | Ledger Services query or authoritative document view; compatibility facade |
| `income_statement` | Accounting statements; authoritative ledger snapshot |
| `balance_sheet` | Accounting statements; authoritative ledger snapshot |
| `cash_flow` | Accounting statements; authoritative ledger snapshot |

## subsidiary_journals.rs

Blob `2ec9182d9e74ad57acaba8532a9bb11b6a430ba0`; 110505 characters.

| Function | Proposed destination / authority |
|---|---|
| `create_sale` | Accounting treatment or journal intent; Core validation and adapter commitment where financial effects occur |
| `list_sales` | Ledger Services query or authoritative document view; compatibility facade |
| `get_sale` | Ledger Services query or authoritative document view; compatibility facade |
| `create_purchase` | Accounting treatment or journal intent; Core validation and adapter commitment where financial effects occur |
| `list_purchases` | Ledger Services query or authoritative document view; compatibility facade |
| `create_receipt` | Accounting treatment or journal intent; Core validation and adapter commitment where financial effects occur |
| `list_receipts` | Ledger Services query or authoritative document view; compatibility facade |
| `create_disbursement` | Accounting treatment or journal intent; Core validation and adapter commitment where financial effects occur |
| `list_disbursements` | Ledger Services query or authoritative document view; compatibility facade |
| `create_sales_return` | Accounting treatment or journal intent; Core validation and adapter commitment where financial effects occur |
| `create_purchases_return` | Accounting treatment or journal intent; Core validation and adapter commitment where financial effects occur |
| `create_vendor_bill` | Accounting treatment or journal intent; Core validation and adapter commitment where financial effects occur |
| `list_vendor_bills` | Ledger Services query or authoritative document view; compatibility facade |
| `receivables_ledger` | Ledger Services query or authoritative document view; compatibility facade |
| `payables_ledger` | Ledger Services query or authoritative document view; compatibility facade |
| `fixed_assets_ledger` | Ledger Services query or authoritative document view; compatibility facade |
| `inventory_ledger` | Ledger Services query or authoritative document view; compatibility facade |

Public types: `PreparedReversal`, `SnapshotReport` in ledger_book. Preserve their observable contracts pending field and method inventory. No public top-level type declarations matched in subsidiary_journals.

Cumulative count: 230 + 47 = 277 across 43 non-root modules.
