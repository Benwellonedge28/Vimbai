# Exact Money and bounded ingress

## As built, 2026-12-27

This section describes the current code. Everything below it is the earlier design; where the two differ, this section is right.

| Rule | Where it is tested |
| --- | --- |
| Amounts are exact at any size; `1e400` and a 400-digit integer are both read | `survives_hyperinflation_and_scientific_notation` |
| An exponent may add at most 100,000 zeros to the digits written. Digits written in full have no limit here | `a_short_text_cannot_ask_for_endless_work` |
| Every digit of an amount is written out, however many there are, and never as `1E+20` (the owner's rule of 2026-12-26) | `every_digit_of_an_amount_is_written_out` |
| A whole number sent as a JSON number keeps all its digits. `Money::from_number` is the one place that reads one | `a_long_whole_number_in_json_keeps_its_last_digits` |
| An answer shows an amount with two places (`two_places`) or with all of them (`every_place`) | `an_answer_has_two_places_or_every_place` |
| A square root is worked out in decimals, to 34 places; a negative number has none | `a_square_root_is_worked_out_in_decimals` |
| So does one read by `amount_of`, which four calculators use. Until 2026-12-26 it went through a float | `a_long_whole_number_in_a_body_keeps_its_last_digit` |
| A sum that multiplies again and again can keep to so many digits, so that it ends; a shorter amount stays as it is | `only_an_amount_with_more_digits_is_shortened` |
| An amount is never made from a binary fraction or turned into one. `from_f64_shortest` and `to_f64_lossy` were taken out on 2026-12-27 | `the_repository_works_out_every_figure_exactly` in `rust/xtask/src/exact_amounts.rs` |
| `amount_of` refuses an amount that was not sent. Until 2026-12-27 it was read as zero | `no_amount_at_all_is_not_an_amount_of_nothing` |

A JSON number with a fraction keeps only about sixteen digits, because the JSON reader holds it as a float. A longer amount has to be sent as text.

The exponent rule protects the machine; it is not a limit on what an amount may be. Plus and minus cannot fail, so it has to be checked when the
text is read. Code that has a budget of its own uses [`numeric/decimal/parsing.rs`](numeric/decimal/parsing.rs.md).

Pinned source: [rust/crates/common/src/money.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/common/src/money.rs). Git blob `26ce98e6c0dde373f2e631422e5a35ef0e399f94`.

**Observed at the pin.** Money wraps BigDecimal and serializes as strings; measure_plain_decimal preflights shape/resource use, exact rounding and remainder arithmetic remain centralized.

**Implementation and preservation contract.** Do not route large tokens through float or duplicate semantics elsewhere; explicit resource budgets separate from numeric meaning; wire compatibility versioned.

**Acceptance and floor.** Round-trip precision beyond 15 digits, JSON string, negative rounding ties, exact allocation remainder and bounded-input rejection separately.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../../review/BATCH-098-CALCULATIONS-COVERAGE.md).


## Batch 101 readiness rider: Exact amount admission

[Review scope](../../../../review/BATCH-101-READINESS-DEPTH.md). Source-path identity: pinned blob `26ce98e6c0dde373f2e631422e5a35ef0e399f94`. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Common owns representation; the Book posting adapter owns currency scale and resource policy.

**Typed input and preconditions:** BookId, CurrencyCode, Scale, CanonicalDecimal, DigitBudget.

**Required result:** A USD minor-unit adapter represents 12.34 as 1234 at scale2, and passes exact Money to the existing canonical boundary.

**Failure/no-effect boundary:** Reject excess precision or budget violation before allocations with financial effects; never infer ISO or scale from amount.

**Acceptance cases (NotRun):**

- B101-01-A: USD12.345 refuses before journal submission.
- B101-01-B: A value beyond 15 significant digits round-trips under exact supported policy.


## Batch 103 readiness rider: No exactness by float re-encoding

[Review scope](../../../../review/BATCH-103-NUMERICAL-EVIDENCE-PACKET.md). Existing design and scoped repository observations reconciled in this numerical evidence packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `26ce98e6c0dde373f2e631422e5a35ef0e399f94`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Common owns Money. Protected adapter owns ingress policy and never changes legacy from_json.

**Typed input and preconditions:** QualifiedAmountInput with state PresentText, Absent, Null or Invalid, plus DigitBudget, currency and target scale.

**Required result:** Only bounded decimal strings enter the exact protected path. Normalize negative zero to numerical zero; serialize qualified handoff as canonical decimal text. Reject excess nonzero fraction rather than rounding at admission.

**Failure/no-effect boundary:** Invalid type, null, absent, excessive digits and precision mismatch are separate typed outcomes. A valid numerical zero cannot stand in for any of them.

**Acceptance cases (NotRun):**

- B103-01-A: Decimal string 9007199254740993.01 parses unchanged with sufficient budget; unquoted input of same digits is refused in this profile.
- B103-01-B: Null is MissingAmount rather than 0; text 0 is accepted, and USD 0.001 is rejected for exact scale 2.


## Exact money parsing and pre-allocation validation

### Ownership

This file owns decimal grammar, typed validation result and input-budget measurement.

### Does not own

This file does not own currency policy, financial interpretation, or transport authorization.

### Invariants

Preserve legacy Money::from_json accepting Null as zero and numeric compatibility conversion. Qualified text rejects invalid and excessive input before decimal construction; require distinct absent, null, explicit zero and invalid outcomes. A caller-required exact value never crosses an intermediate float; no rounding on parse.

### Integration

~~~text
Decimal text plus parsing budget and admission profile
   ↓
Exact money parsing and pre-allocation validation
   ↓
Exact Money callers
~~~

### Scalability

Bound input bytes, scale and digit work explicitly by configured profile; report budget rather than rewriting amounts.

### Determinism

Same text, grammar edition and budget yield same normalized exact value or field reason.

### Resource safety

Use safe Rust, pre-scan bounded input, and omit raw sensitive field values from diagnostics.

### Errors

NullNotAllowed, InvalidDecimal, DigitBudgetExceeded.

### Serialization

Exact decimal text, optional presence state and stable typed reason.

### Testing

**Proposed; NotRun.** 9007199254740993.0100001 round-trips from text. Blank, null and zero differ; over-budget digits fail before construction.

---

## Reconciled contract: rust/crates/common/src/money.rs — implementation contract

> Merged unchanged from the former design overlay. The source has changed since it was written, so check its statements about existing behaviour against the code first. Its requirements add to those above. If the two disagree, a binding ADR decides; without one, record the conflict before implementing.

## rust/crates/common/src/money.rs — implementation contract

Commit `0801fdb6807c99f985a6a8ace878cf9de42345c6`, blob `b16044469561c837cd6dde8ab67bf3f6600dca05`. Review: first 15,000 characters; remaining tests pending. D2 candidate; proposed interfaces, unclaimed local draft.

### Authority and observed defects
Money wraps BigDecimal. Existing parse, integer constructors, float conversion, from_json, serialization, arithmetic, round, over, pow, allocate and split_evenly are observed. JSON numeric ingestion can lose precision; null becomes zero in some entry points. Division silently returns zero on zero denominator and rounds to fixed scale 34, not the documented significant digits. Allocation rounds shares half-even before distributing remainder, so negative leftover causes a loop moving away from zero. Even split can overallocate or underallocate. (Both allocation faults were fixed on 2026-12-26; see the last section of [COMMON-DESIGN.md](../COMMON-DESIGN.md).) Unbounded exponent/scale work can exhaust resources. Preserve existing decimal-string wire compatibility where exact; do not claim arbitrary physical capacity.

### Proposed canonical contract
`DecimalBudget` validates input bytes, coefficient digits, exponent magnitude, output digits and operation work against deployment resources. `RoundingPolicy` identifies scale, mode and policy revision. `parse_exact(text, budget) -> Result<Money, MoneyError>` checks grammar and projected size before BigDecimal allocation; numeric tokens accepted only through lossless lexical decoder or exact integer conversion. `divide_checked(rhs, policy, budget) -> Result<Money, MoneyError>` rejects zero, computes integer quotient/remainder at requested scale, applies explicit rounding once; nonterminating ratios require policy. `allocate_checked(weights, policy, budget) -> Result<Vec<Money>, MoneyError>` uses integer minor units, rejects negative weights unless explicit legacy policy, rejects empty weights for nonzero total, requires explicit equal-split policy for all-zero weights. Types provisional; currency and accounting policy remain separate owners.

### Allocation algorithm
Quantize total once under policy; take sign and absolute integer minor units T. Normalize nonnegative decimal weights to exact common-scale integers with checked resource projection. For each weight w compute q,r = div_rem(T*w, sum(weights)); sum q, set L=T-sum(q). Prove 0 <= L < recipient count for positive denominator. Sort by descending exact remainder, stable recipient key (legacy position only for versioned compatibility). Increment first L quotients once; restore total sign and scale using exact decimal construction, never division through rounded Money::over. For equal split use div_rem(T,n) and same deterministic remainder rule. Return error before mutation on budget failure. Sum of outputs equals quantized total, no unit created or destroyed, negative allocation symmetric. No loop proportional to monetary magnitude.

### Integration and migration
Common Money owns arithmetic; database amounts/read delegate; wire schema distinguishes missing/null/invalid, exact strings and explicit legacy approximate inputs. Financial postings reject lossy inputs. Reporting-only float conversion explicitly labeled approximate, never feeds ledger. Preserve historical postings; corrections use audited entries. Inventory all over/div/allocate/round callers before changing signatures, retain deprecated adapters only for verified legacy behaviour, never retain nontermination. Safe Rust, bounded diagnostics, no secret amounts in public errors. Test with exact integer oracle and independent backend round trips; no runtime conformance asserted.

### Acceptance criteria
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
