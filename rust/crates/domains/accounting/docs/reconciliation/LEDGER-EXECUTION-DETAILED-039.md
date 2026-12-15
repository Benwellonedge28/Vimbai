# Detailed ledger execution — 039

Pinned commit: `2d52888d0b9532e0b9586e251aad44dc9bfca575`. Source range 45001–55000 in each file; not a full audit.

## ledger_book.rs — b731637df0705af6ef46e90deb17a36e310a53f0
- `account_posting_page` sorts by business date and line ID, rejects cursors outside snapshot, returns has_more and next_after_id. Preserve; bind cursor to scope, query, revision and watermark. Totals are page totals, not complete balances.
- `get_entry` and `update_entry` fall back to drafts on any storage error. Only authoritative NotFound may permit fallback; propagate permission, corruption and availability errors.
- Posted entries reject edits. Preserve immutability. `reverse_entry` scans bounded entries and checks prior reversal before writing; require direct lookup and atomic reversal uniqueness. Do not infer adapter guarantees from this excerpt.
- Protected reversal requires exact string amounts, sorts lines, verifies stamp, constructs verified target, validates date and binds canonical command to security guard. Preserve all these properties; delegate financial integrity to Ledger Core. Recovery on conflict/invalid must resolve the same operation, never invent a new identity.
- Correction date defaults to original date in documented ordinary path. Require explicit policy and trusted effective date when closed periods or restatements apply.

## subsidiary_journals.rs — 2ec9182d9e74ad57acaba8532a9bb11b6a430ba0
- Sales/purchase returns recompute tax and resolve current account purposes, then post before remember. Original document reference is stored afterwards; no original-effect validation is visible in these functions. Require original committed evidence, remaining returnable quantity/value, tax policy version and atomic or recoverable linkage. Partial commercial returns are not necessarily full journal reversals.
- Vendor bills require named cost account (preserve), but account type is unrestricted in visible call. Validate treatment from economic facts; prevent duplicate recognition across purchase and bill. USD default must be replaced by authoritative currency. Post then remember requires recovery or atomic execution.
- `list_vendor_bills` expects entries property while `listing` returns array (verified preceding batch); enrichment is bypassed. Preserve response compatibility and foreign outstanding balances, delegate authoritative balance retrieval.

## Authority and migration
Accounting owns correction classification and intent, Ledger Core validates inverse effects, Ledger Services supplies snapshots and evidence, adapter commits atomically. Common and Calculations design contracts only; no upstream Rust inspected or changed. Preserve legacy public entry points until caller migration is verified. No tests executed.
