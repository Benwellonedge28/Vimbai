# rust/crates/common/src/money.rs — implementation contract

Commit `0801fdb6807c99f985a6a8ace878cf9de42345c6`, blob `b16044469561c837cd6dde8ab67bf3f6600dca05`. Review: first 15,000 characters; remaining tests pending. D2 candidate; proposed interfaces, unclaimed local draft.

## Authority and observed defects
Money wraps BigDecimal. Existing parse, integer constructors, float conversion, from_json, serialization, arithmetic, round, over, pow, allocate and split_evenly are observed. JSON numeric ingestion can lose precision; null becomes zero in some entry points. Division silently returns zero on zero denominator and rounds to fixed scale 34, not the documented significant digits. Allocation rounds shares half-even before distributing remainder, so negative leftover causes a loop moving away from zero. Even split can overallocate or underallocate. Unbounded exponent/scale work can exhaust resources. Preserve existing decimal-string wire compatibility where exact; do not claim arbitrary physical capacity.

## Proposed canonical contract
`DecimalBudget` validates input bytes, coefficient digits, exponent magnitude, output digits and operation work against deployment resources. `RoundingPolicy` identifies scale, mode and policy revision. `parse_exact(text, budget) -> Result<Money, MoneyError>` checks grammar and projected size before BigDecimal allocation; numeric tokens accepted only through lossless lexical decoder or exact integer conversion. `divide_checked(rhs, policy, budget) -> Result<Money, MoneyError>` rejects zero, computes integer quotient/remainder at requested scale, applies explicit rounding once; nonterminating ratios require policy. `allocate_checked(weights, policy, budget) -> Result<Vec<Money>, MoneyError>` uses integer minor units, rejects negative weights unless explicit legacy policy, rejects empty weights for nonzero total, requires explicit equal-split policy for all-zero weights. Types provisional; currency and accounting policy remain separate owners.

## Allocation algorithm
Quantize total once under policy; take sign and absolute integer minor units T. Normalize nonnegative decimal weights to exact common-scale integers with checked resource projection. For each weight w compute q,r = div_rem(T*w, sum(weights)); sum q, set L=T-sum(q). Prove 0 <= L < recipient count for positive denominator. Sort by descending exact remainder, stable recipient key (legacy position only for versioned compatibility). Increment first L quotients once; restore total sign and scale using exact decimal construction, never division through rounded Money::over. For equal split use div_rem(T,n) and same deterministic remainder rule. Return error before mutation on budget failure. Sum of outputs equals quantized total, no unit created or destroyed, negative allocation symmetric. No loop proportional to monetary magnitude.

## Integration and migration
Common Money owns arithmetic; database amounts/read delegate; wire schema distinguishes missing/null/invalid, exact strings and explicit legacy approximate inputs. Financial postings reject lossy inputs. Reporting-only float conversion explicitly labeled approximate, never feeds ledger. Preserve historical postings; corrections use audited entries. Inventory all over/div/allocate/round callers before changing signatures, retain deprecated adapters only for verified legacy behaviour, never retain nontermination. Safe Rust, bounded diagnostics, no secret amounts in public errors. Test with exact integer oracle and independent backend round trips; no runtime conformance asserted.

## Acceptance criteria
1. Two minor units split three ways conserves two units.
2. Negative total mirrors positive allocation.
3. Equal and unequal weights conserve quantized total.
4. Stable ties reproduce identical allocation.
5. Zero weights follow explicit policy.
6. Empty weights cannot lose nonzero total.
7. Zero denominator returns typed error.
8. Large integers survive JSON round trip exactly.
9. More than six fractional digits survive exact storage.
10. Extreme exponents fail within resource budget.
11. Division rounding matches integer oracle for both signs.
12. Property tests establish conservation and bounded termination across generated weights.
