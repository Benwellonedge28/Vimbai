# Source reconciliation — batch 006

Pinned commit: `2d52888d0b9532e0b9586e251aad44dc9bfca575`. Evidence: first 2,000 characters of each listed source, including module documentation. Findings are preliminary; full bodies, tests and upstream contracts remain to be inspected.

## `ledger_book.rs`

Evidence: Claims book-of-record ownership, exact Money and legacy hash verification.

Required design: Inspect actual writes and kernel contracts; retain legacy verification via authoritative ledger migration, not a second ledger.

Acceptance: Legacy and exact entries verify; only committed entries contribute.

Status: preliminary; implementation and upstream verification pending.

## `bookkeeping.rs`

Evidence: Fixed petty cash 1001 and fallback 6600; capital calculation ignores movements when profit/loss absent.

Required design: Resolve accounts by policy; preserve vouchers and working papers; correct capital treatment with explicit migration.

Acceptance: Unknown category fails explicitly; capital movements remain included.

Status: preliminary; implementation and upstream verification pending.

## `subsidiary_journals.rs`

Evidence: Fixed sales/purchase accounts; documented gross sales and tax expense treatment.

Required design: Use semantic mappings; review tax recognition against applicable policy; preserve atomic document/posting linkage.

Acceptance: Custom chart works; collected agency tax not revenue; retry produces one posting.

Status: preliminary; implementation and upstream verification pending.

