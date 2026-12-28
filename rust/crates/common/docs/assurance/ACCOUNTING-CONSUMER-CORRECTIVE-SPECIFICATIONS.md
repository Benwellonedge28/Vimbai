# Accounting consumer-side corrective specifications — Batch 211

Pinned repository commit: `20489782b237c1f0b01303cb5a7a3be3f03eb7d7`. Fresh contextual inspection of five files. Common and Ledger Core frozen; design only.

## AC-FIX-001 — aged_receivables

Source: `rust/crates/domains/accounting/src/aged_receivables.rs`; blob `481609d9dd466a7333b7026d89965cd94612cc61`; lines 244, 338–345.

Observed: Invalid dates default to zero; sorting reparses serialized owed values and defaults errors to zero.

Proposed correction: Validate dates; retain typed Money sort keys and existing tie-breaker; serialize after sorting. Preserve legitimate absent-credit default at 229.

Rust acceptance: Malformed date, same-day date, missing owed, equal balances, signed and forty-digit amounts; assert deterministic order and explicit error.

Failure policy: fail the affected report explicitly rather than fabricate zero; preserve durable evidence. Existing public signatures and wire schema are compatibility targets; inspect callers before changing them. Status: open; no tests executed.

## AC-FIX-002 — fx_balances

Source: `rust/crates/domains/accounting/src/fx_balances.rs`; blob `f9ec91124a9f9b964202d11c5eba707de0c0cf45`; lines 324–335.

Observed: Generated JSON rows reparsed with zero fallback for units and carried amounts.

Proposed correction: Aggregate typed Outstanding values before wire encoding; separate currencies and carrying amounts; retain existing response schema.

Rust acceptance: Partial and full settlement, mixed currencies, exact residual, malformed evidence; compare typed sums to wire totals.

Failure policy: fail the affected report explicitly rather than fabricate zero; preserve durable evidence. Existing public signatures and wire schema are compatibility targets; inspect callers before changing them. Status: open; no tests executed.

## AC-FIX-003 — measures

Source: `rust/crates/domains/accounting/src/measures.rs`; blob `dc3b7145293f51943be5b280100db4183e46ec63`; lines 343–351.

Observed: Receivables/payables and tax result parsing defaults to zero.

Proposed correction: Validate required fields and propagate Money::parse failures through existing StoreError boundary; do not expose raw sensitive input.

Rust acceptance: Missing, null, malformed, valid zero and negative values; no successful zero for failed read.

Failure policy: fail the affected report explicitly rather than fabricate zero; preserve durable evidence. Existing public signatures and wire schema are compatibility targets; inspect callers before changing them. Status: open; no tests executed.

## AC-FIX-004 — progress

Source: `rust/crates/domains/accounting/src/progress.rs`; blob `2897593088cd6ecdf41b3c31551d45945e927a63`; lines 163–185, 242–260.

Observed: Five parse fallbacks and collection shape defaults.

Proposed correction: Validate arrays and required fields, preserve valid empty arrays, propagate failures before publishing summary; validate count independently.

Rust acceptance: Malformed array, empty array, invalid amount in each of five paths, valid zero; no misleading complete report.

Failure policy: fail the affected report explicitly rather than fabricate zero; preserve durable evidence. Existing public signatures and wire schema are compatibility targets; inspect callers before changing them. Status: open; no tests executed.

## AC-FIX-005 — subsidiary_journals

Source: `rust/crates/domains/accounting/src/subsidiary_journals.rs`; blob `2ec9182d9e74ad57acaba8532a9bb11b6a430ba0`; lines 1449–1452, 1522–1530, 1594–1602.

Observed: Documented policy treats unreadable date as zero age.

Proposed correction: Use existing Option result; propagate invalid dates at report boundary; preserve historical records, offer explicit incomplete status only through separately qualified response contract.

Rust acceptance: Invalid date versus same-day, leap day, future date, historical malformed record; no mutation of journal or silent current classification.

Failure policy: fail the affected report explicitly rather than fabricate zero; preserve durable evidence. Existing public signatures and wire schema are compatibility targets; inspect callers before changing them. Status: open; no tests executed.

## Admission sequence

1. Inspect full caller and error mappings, including API and offline clients.
2. Add failing Rust regressions at the existing Accounting test boundaries.
3. Correct consumer logic only, retaining Money and dates interfaces.
4. Verify exact outputs, error privacy, stable ordering and unchanged historical records.
5. Run workspace compatibility and independent review before admission. Existing provider defects remain separate prerequisites; no new Common contract is admitted.
