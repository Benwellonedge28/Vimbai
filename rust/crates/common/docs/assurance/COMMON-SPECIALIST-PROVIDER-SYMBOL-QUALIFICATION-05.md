# Batch 226 — Exact Money and public interface qualification

Status: source inspection complete for current 13-file tranche; implementation and admission open. Pinned commit `20489782b237c1f0b01303cb5a7a3be3f03eb7d7`. Full source read: `money.rs` blob `b16044469561c837cd6dde8ab67bf3f6600dca05` (23067 characters, two chunks); `lib.rs` blob `73ad8040a697df04af553b24bb660f5b624d1a4a` (3728 characters). No Rust execution.

## Money interface qualification

| Symbols | Existing behavior | Acceptance obligation |
|---|---|---|
| Money, MoneyError, zero, parse, from_i64, from_u64 | BigDecimal wrapper and string errors | Preserve exact decimal authority; validate resource budgets at ingress, preserve typed error distinctions |
| from_f64_shortest, to_f64_lossy | Explicit float bridges | Legacy only; prohibit silent authoritative precision loss |
| from_json, amount_of | Numbers through f64, null/missing zero, conversion fallback zero | Strict authoritative decoding; separate missing, invalid, zero; legacy adapter only |
| Serialize, Deserialize, Display, FromStr | String output; deserialize numbers via JSON representation, rejects null unlike from_json | Canonical six-decimal wire boundary where applicable, retain internal precision; verify compatibility, no claim current serialization enforces six decimals |
| as_decimal, plus, minus, times, sum, Add, Sub, Mul, Sum | Decimal arithmetic | Exact conservation and resource assurance; no competing Money type |
| over, Div, ratio_pct | over returns zero on zero divisor and rounds to scale 34; Div directly invokes BigDecimal division; ratio_pct zero guard | Checked division and explicit precision context; reconcile operator semantics; do not claim 34 significant digits from fixed scale; test dependency behavior |
| round, to_fixed, percentage, truncate | Half-even rounding, negative scale clamped to zero, truncation toward zero | Explicit rounding policy and scale validation; formatting budgets |
| abs, negate, max_zero, is_zero, is_negative, Neg, comparisons, Hash | Sign, ordering and equality helpers | Verify sign symmetry, equality/hash coherence and canonical encoding |
| pow | Exponentiation by squaring | Resource-aware computation without arbitrary global fixed limits |
| allocate, split_evenly, pow10 | Rounded shares, positive-only residual loop, negative weights zeroed, zero-weight fallback | Signed exact integer allocation with explicit weight policy, deterministic ties, bounded progress and conservation |

## Allocation defect and acceptance fixtures

Static trace: total 0.02, weights [1,1,1], scale 2 gives target 2, rounded shares [1,1,1], residual -1. Loop adds 1 and subtracts 1 from residual, moving away from zero. This is a nontermination risk, not an executed reproduction. Zero-weight path with total 0.02 and three recipients starts with three units and adds further units until loop bound, violating conservation. Proposed acceptance: allocate absolute integer minor units using exact quotient/remainder, distribute remaining units by descending remainder and stable index, then restore sign. Preserve approved policy for zero/negative weights only through explicit compatibility decisions. Test 0.02 and -0.02 across three equal weights, all-zero weights, empty recipients with nonzero total, uneven weights, huge amounts, permutations, and bounded termination. Test division by zero across method/operator, 1/3 at declared precision, extreme exponent/scale with configured budget, null/missing versus zero, 9007199254740993 numeric versus string, six-decimal boundary roundtrip and historical fixtures. Existing tests are source evidence only.

## Root interface qualification

Twelve public modules: clock, currencies, dates, document_money, fx, hash, ids, iso_currencies, ledger, money, normal, numbers. Reexports service_id, Money, MoneyError remain stable pending migration. `py_round`, `py_round2`, `py_float_repr` are legacy float compatibility; compare with numbers helpers without assuming identical behavior. `favorable_adverse` maps zero and NaN to Adverse; classification policy belongs to consumers. `with_id` overwrites object id and leaves nonobjects unchanged; verify identity ownership and compatibility. `secret_from_environment`, `secret_from` prefer VIMBAI_JWT_SECRET then JWT_SECRET, trim and ignore empty; preserve legacy precedence pending authorized security migration; no secret values accessed. No new identity or security authority in Common.

## Closure boundary

Current provider inspection 13/13, not conformance. Preserve OVL-001–300, CO-01–20, DA-01–36, FC-001–487, 126 prerequisite routes and all prior bindings. No new dependency edges, no source changes, no gate closure. Accounting and Ledger Core unchanged. Next: consolidate symbol evidence against existing specialist triplets, then verify actual consumer imports/calls and migration obligations. G1–G7 and E1–E6 remain open; D4 pending. No independent numerical or executable verification claimed.
