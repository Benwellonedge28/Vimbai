# Source-level reconciliation 034
Pinned commit: `2d52888d0b9532e0b9586e251aad44dc9bfca575`. First 5000 characters of each file inspected; comments are evidence of documented behavior, not proof of execution.

## taxes.rs — d3f16760b78d8f5818cd7df7d0d7e31c1afd9f1d
Preserve dated rules, exact rates and declared dependency order. SCALE=2 is fixed; unknown scope defaults to both directions; malformed rates can disappear through Option. Taxation owns determination and rule applicability; Accounting consumes versioned determination and selects financial treatment. Reject missing evidence, cycles and ambiguous scope; distinguish agency collections from revenue and expense. Preserve legacy results by version, not by retaining duplicate tax authority.

## ledger_book.rs — b731637df0705af6ef46e90deb17a36e310a53f0
REFERENCE_CHECKED has 19 named sources. Replace consumer-specific uniqueness with authoritative scoped operation identity and receipt binding. Preserve exact double-entry, immutable posted entries, legacy hash verification through Core, and posted-only balances. Comments document unknown normal side defaulting to credit, abnormal income movements omitted and current profit absent from balance sheet. Reject unknown classifications and reconcile all movements and equity. Verify actual execution and transaction boundaries before migration; do not infer atomicity from comments.

## subsidiary_journals.rs — 2ec9182d9e74ad57acaba8532a9bb11b6a430ba0
Comments document fixed chart numbers, purchase-return direction, receipts credited to revenue, unpaid document totals and fixed 30-day overdue rule. Existing imports delegate account resolution to Ledger Services; money_account checks registered money accounts and explicit selection. Preserve these delegations. Use authoritative obligation allocations, due dates and policy-selected account purposes; receipt of an existing receivable is not new revenue. Agency tax excluded from revenue where applicable. Preserve document-to-entry linkage through durable receipt; verify claimed atomicity in full body.

## lib.rs — 9ced1b51e9b70aa22997e1c3e1d716e12a691cce
Preserve public module and alias inventory from earlier complete inspection. Compatibility wrappers must delegate to authoritative operations, not recreate them. No consumer-specific imports or dispatch. Retain forbid(unsafe_code). Caller migration and compile checks required before removing any exports.

## Gate
No upstream Common or Calculations Rust inspected. No repository writes. No executable tests. All 44 files now have preliminary and deeper excerpt coverage (lib previously read fully; ageing fully read); not a full source audit. Next inspect posting, reversal, uniqueness, receipt and transaction bodies and reconcile original master design.
