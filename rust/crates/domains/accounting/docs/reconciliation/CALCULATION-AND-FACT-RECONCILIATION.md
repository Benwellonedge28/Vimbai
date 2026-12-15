# Source reconciliation — batch 006

Pinned commit: `2d52888d0b9532e0b9586e251aad44dc9bfca575`. Evidence: first 2,000 characters of each listed source, including module documentation. Findings are preliminary; full bodies, tests and upstream contracts remain to be inspected.

## `depreciation.rs`

Evidence: Reads asset register charge rather than recomputing; month once.

Required design: Preserve reuse; verify calculation authority upstream; accept versioned charge evidence.

Acceptance: Repeated charge cannot post twice.

Status: preliminary; implementation and upstream verification pending.

## `accruals.rs`

Evidence: Exact prepayment split and reversing entries.

Required design: Reuse allocation capability where available; retain recognition timing and reversals.

Acceptance: Parts conserve total; reversal linked to original.

Status: preliminary; implementation and upstream verification pending.

## `revenue_recognition.rs`

Evidence: Mixed missing standalone prices can cause allocation total mismatch.

Required design: Require supported allocation policy and conserved total; retain historical results with versioned correction.

Acceptance: Mixed prices reject or resolve explicitly; allocation sums exactly.

Status: preliminary; implementation and upstream verification pending.

## `facts.rs`

Evidence: KINDS array contains spent and received.

Required design: Keep legacy adapter; introduce extensible fact schema and treatment resolution.

Acceptance: Unknown consumer with registered fact succeeds; unsupported fact fails explicitly.

Status: preliminary; implementation and upstream verification pending.

## `chart.rs`

Evidence: Five book kinds and non-overwriting seed.

Required design: Keep templates as data; allow new templates without engine edits.

Acceptance: Custom template seeds idempotently.

Status: preliminary; implementation and upstream verification pending.

