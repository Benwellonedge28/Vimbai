# Source reconciliation — batch 006

Pinned commit: `2d52888d0b9532e0b9586e251aad44dc9bfca575`. Evidence: first 2,000 characters of each listed source, including module documentation. Findings are preliminary; full bodies, tests and upstream contracts remain to be inspected.

## `periods.rs`

Evidence: Month-specific period parsing and protected periods.

Required design: Use common calendar and authoritative posting guard; support arbitrary configured periods.

Acceptance: Statements available without closing; protected period rejects posting.

Status: preliminary; implementation and upstream verification pending.

## `year_end_close.rs`

Evidence: Requires all months closed; first-day-next-year entry.

Required design: Preserve optional close policy; verify snapshot and ledger idempotency; no close prerequisite for reporting.

Acceptance: Repeat close has one effect; reports work before close.

Status: preliminary; implementation and upstream verification pending.

## `exchange.rs`

Evidence: Reads ledger gains/losses; identifies account by name and type.

Required design: Use semantic account roles; preserve realized/unrealized distinction.

Acceptance: Renamed account retains correct treatment.

Status: preliminary; implementation and upstream verification pending.

## `fx_revaluation.rs`

Evidence: Uses Money multiplication and common fx difference.

Required design: Reuse shared FX capability; verify rate provenance and policy timing.

Acceptance: Missing rate fails; exact difference reproducible.

Status: preliminary; implementation and upstream verification pending.

## `fx_settlement.rs`

Evidence: Uses common fx; unknown document side defaults receivable.

Required design: Retain common reuse; explicit typed side and legacy compatibility.

Acceptance: Unknown side rejected in new contract; payable and receivable reconcile.

Status: preliminary; implementation and upstream verification pending.

