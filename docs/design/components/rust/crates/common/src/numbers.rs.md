# numbers.rs — implementation contract

Commit `0801fdb6807c99f985a6a8ace878cf9de42345c6`, blob `527a3822d8574b88cd0b90a815371336839bcd29`. Complete source inspected. D2 candidate; proposed interfaces, unclaimed local draft.

## Authority and current behavior
round_dp formats f64 then parses it, returning nonfinite values unchanged and falling back to original on parse failure. money fixes two decimals. python_float approximates Python narrative formatting. Tests pin binary rounding 2.675 -> 2.67, unlike exact Money 2.68. This module is not monetary authority.

## Proposed interfaces and algorithm
`ApproximationPolicy { max_output_digits, rounding_mode, revision }` validated against runtime budget; `round_approx(value, places, policy) -> Result<ApproximateValue, NumericError>` rejects nonfinite input and excessive projected formatting work before allocation; explicit binary input provenance, no implicit conversion to Money. `format_legacy_float` retains versioned narrative compatibility only, with finite checks and bounded output. Exact accounting delegates to Money and currency quantization, not `money(f64)`. Remove or deprecate misleading helper after all group accounting, risk, performance and tax callers classified. For exact inputs parse lexical decimal; for approximate model outputs preserve error metadata and require explicit approved valuation boundary before posting. Never promise Python parity without differential tests against pinned interpreter and documented exceptions.

## Integration and failure
No storage, clock or network dependency. Safe Rust; typed invalid/nonfinite/budget errors; deterministic diagnostics, no fallback to original value on failed operation. Policy supplied by consumer, no global mutable state. Test binary and decimal paths independently; migration preserves historical amounts and audits any correction.

## Acceptance criteria
1. Exact 2.675 rounds according to Money policy.
2. Legacy binary rounding stays isolated.
3. NaN and infinities rejected by checked interface.
4. Excessive precision rejected before allocation.
5. No silent parse fallback.
6. Currency precision is not fixed to two.
7. Approximate output cannot implicitly become a posting.
8. Pinned compatibility vectors cover signed zero and exponent formatting.
