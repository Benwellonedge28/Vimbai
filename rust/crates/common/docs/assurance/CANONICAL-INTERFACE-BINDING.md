# Canonical interface binding — Batch 63

Pinned source evidence: `a8b5ac33941a5a008718c45c6771f0d78de503d3`. Fresh inspection of `src/lib.rs` (73ad8040a697df04af553b24bb660f5b624d1a4a), `src/money.rs` (b16044469561c837cd6dde8ab67bf3f6600dca05; excerpt), `src/hash.rs` (d594ca880ce8314235789b428afc40426067b420). Proposed paths below are design contracts, not observed exports. No new compile edges admitted.

## Existing interface evidence

- Root exports `Money`, `MoneyError`, `service_id`; declares twelve legacy modules. Keep compatibility until consumer migration is verified. `secret_from` and `secret_from_environment` are deployment compatibility helpers, not authority for key management.
- `Money::parse(&str) -> Result<Self, MoneyError>` exists; `from_json` accepts null as zero and converts JSON numbers through f64. `over` returns zero for zero divisor and rounds to scale 34. These are not qualified exact interfaces.
- `Money::allocate` uses half-even rounding for initial shares and increments leftovers only. A negative leftover can move away from zero; e.g. total 2, scale 0, three equal weights gives three rounded shares of 1. Require signed residual correction and bounded termination; do not execute this case against unqualified code.
- `hash::sha256_hex(&[u8]) -> String` exists; target streaming digest API must preserve historical lowercase hex and published vectors. Hashing is not authentication.

## Individual provider bindings

Each row records proposed semantic input/output and a provider acceptance counterexample. A facade is not a symbol: require concrete exported signature, feature matrix, import direction and consumer compilation before admitting a dependency.

### PB-001 — FC-042 → FC-001
- Anchor: numeric representation; proposed provider `src/numeric/decimal/representation.rs`.
- Provider responsibility: Exact coefficient and signed scale.
- Semantic signature: Integer coefficient and scale → Validated decimal.
- Failure: Unrepresentable scale or budget exhaustion.
- Acceptance: Equal values with different scales compare equal; huge coefficient survives..
- Consumer invariant: No competing Money or domain identity.
- Status: proposed binding; exact Rust export and feature compatibility pending.

### PB-002 — FC-043 → FC-058
- Anchor: version representation; proposed provider `src/primitives/versions/representation.rs`.
- Provider responsibility: Represent version identity.
- Semantic signature: Validated version components → Typed version.
- Failure: Malformed version.
- Acceptance: Reject negative version component where unsigned required..
- Consumer invariant: Interpretation is explicit and versioned.
- Status: proposed binding; exact Rust export and feature compatibility pending.

### PB-003 — FC-069 → FC-004
- Anchor: numeric/decimal arithmetic; proposed provider `src/numeric/decimal/arithmetic.rs`.
- Provider responsibility: Exact addition subtraction multiplication and division classification.
- Semantic signature: Decimals and operation → Exact decimal or rational result.
- Failure: Zero divisor or budget exhaustion.
- Acceptance: 1/3 remains rational; 0.1+0.2 equals 0.3..
- Consumer invariant: No silent rounding or incompatible mixing.
- Status: proposed binding; exact Rust export and feature compatibility pending.

### PB-004 — FC-073 → FC-138
- Anchor: primitives/sequences; proposed provider `src/primitives/sequences/mod.rs`.
- Provider responsibility: Compose primitives/sequences module family; declare direct children exhaustion, progression, representation..
- Semantic signature: Child interfaces and approved export register → One module namespace with qualified reexports.
- Failure: Missing or duplicate declaration blocks build qualification.
- Acceptance: See original contract.
- Consumer invariant: No implicit arrival-order authority.
- Status: proposed binding; exact Rust export and feature compatibility pending.

### PB-005 — FC-077 → FC-001
- Anchor: numeric representation; proposed provider `src/numeric/decimal/representation.rs`.
- Provider responsibility: Exact coefficient and signed scale.
- Semantic signature: Integer coefficient and scale → Validated decimal.
- Failure: Unrepresentable scale or budget exhaustion.
- Acceptance: Equal values with different scales compare equal; huge coefficient survives..
- Consumer invariant: No implicit calendar-month conversion.
- Status: proposed binding; exact Rust export and feature compatibility pending.

### PB-006 — FC-080 → FC-075
- Anchor: civil_date; proposed provider `src/temporal/civil_date.rs`.
- Provider responsibility: Represent validated civil date.
- Semantic signature: Calendar-tagged date components → Civil date.
- Failure: Invalid date or unsupported calendar.
- Acceptance: Reject February 30 in Gregorian calendar..
- Consumer invariant: No inferred timezone or locale.
- Status: proposed binding; exact Rust export and feature compatibility pending.

### PB-007 — FC-081 → FC-077
- Anchor: duration; proposed provider `src/temporal/duration.rs`.
- Provider responsibility: Represent exact elapsed duration.
- Semantic signature: Integer or exact decimal magnitude and unit → Duration.
- Failure: Unrepresentable duration.
- Acceptance: One month cannot silently become 30 days..
- Consumer invariant: Wall clock and monotonic clock distinct.
- Status: proposed binding; exact Rust export and feature compatibility pending.

### PB-008 — FC-144 → FC-141
- Anchor: temporal/clocks; proposed provider `src/temporal/clocks/mod.rs`.
- Provider responsibility: Compose temporal/clocks module family; declare direct children contract, supplied, system..
- Semantic signature: Child interfaces and approved export register → One module namespace with qualified reexports.
- Failure: Missing or duplicate declaration blocks build qualification.
- Acceptance: See original contract.
- Consumer invariant: No clock grants ordering authority.
- Status: proposed binding; exact Rust export and feature compatibility pending.

### PB-009 — FC-145 → FC-167
- Anchor: currency; proposed provider `src/currency/mod.rs`.
- Provider responsibility: Declare and curate currency module.
- Semantic signature: Qualified child declarations: src/currency/compatibility/mod.rs, src/currency/conversion/mod.rs, src/currency/denomination/mod.rs, src/currency/identity/mod.rs → Reviewed module namespace.
- Failure: Missing or duplicate child declaration.
- Acceptance: See original contract.
- Consumer invariant: No second registry.
- Status: proposed binding; exact Rust export and feature compatibility pending.

### PB-010 — FC-146 → FC-167
- Anchor: currency; proposed provider `src/currency/mod.rs`.
- Provider responsibility: Declare and curate currency module.
- Semantic signature: Qualified child declarations: src/currency/compatibility/mod.rs, src/currency/conversion/mod.rs, src/currency/denomination/mod.rs, src/currency/identity/mod.rs → Reviewed module namespace.
- Failure: Missing or duplicate child declaration.
- Acceptance: See original contract.
- Consumer invariant: ISO subset not universal currency authority.
- Status: proposed binding; exact Rust export and feature compatibility pending.

### PB-011 — FC-147 → FC-142
- Anchor: temporal; proposed provider `src/temporal/mod.rs`.
- Provider responsibility: Compose temporal module family; declare direct children civil_date, clocks, duration, instant, interval, offset, parsing..
- Semantic signature: Child interfaces and approved export register → One module namespace with qualified reexports.
- Failure: Missing or duplicate declaration blocks build qualification.
- Acceptance: See original contract.
- Consumer invariant: No implicit timezone or calendar.
- Status: proposed binding; exact Rust export and feature compatibility pending.

### PB-012 — FC-147 → FC-190
- Anchor: calendar; proposed provider `src/calendar/mod.rs`.
- Provider responsibility: Declare and curate calendar module.
- Semantic signature: Qualified child declarations: src/calendar/business/mod.rs, src/calendar/civil/mod.rs, src/calendar/compatibility/mod.rs, src/calendar/day_count/mod.rs, src/calendar/intervals/mod.rs, src/calendar/temporal/mod.rs → Reviewed module namespace.
- Failure: Missing or duplicate child declaration.
- Acceptance: See original contract.
- Consumer invariant: No implicit timezone or calendar.
- Status: proposed binding; exact Rust export and feature compatibility pending.

### PB-013 — FC-149 → FC-167
- Anchor: currency; proposed provider `src/currency/mod.rs`.
- Provider responsibility: Declare and curate currency module.
- Semantic signature: Qualified child declarations: src/currency/compatibility/mod.rs, src/currency/conversion/mod.rs, src/currency/denomination/mod.rs, src/currency/identity/mod.rs → Reviewed module namespace.
- Failure: Missing or duplicate child declaration.
- Acceptance: See original contract.
- Consumer invariant: No market rate selection or posting authority.
- Status: proposed binding; exact Rust export and feature compatibility pending.

### PB-014 — FC-149 → FC-125
- Anchor: monetary; proposed provider `src/monetary/mod.rs`.
- Provider responsibility: Compose monetary module family; declare direct children allocation, arithmetic, conversion, representation, validation..
- Semantic signature: Child interfaces and approved export register → One module namespace with qualified reexports.
- Failure: Missing or duplicate declaration blocks build qualification.
- Acceptance: See original contract.
- Consumer invariant: No market rate selection or posting authority.
- Status: proposed binding; exact Rust export and feature compatibility pending.

### PB-015 — FC-150 → FC-115
- Anchor: cryptography; proposed provider `src/cryptography/mod.rs`.
- Provider responsibility: Compose cryptography module family; declare direct children digest, hashing..
- Semantic signature: Child interfaces and approved export register → One module namespace with qualified reexports.
- Failure: Missing or duplicate declaration blocks build qualification.
- Acceptance: See original contract.
- Consumer invariant: No ledger commitment schema.
- Status: proposed binding; exact Rust export and feature compatibility pending.

### PB-016 — FC-151 → FC-135
- Anchor: primitives/identifiers; proposed provider `src/primitives/identifiers/mod.rs`.
- Provider responsibility: Compose primitives/identifiers module family; declare direct children generation, namespace, parsing, representation, validation..
- Semantic signature: Child interfaces and approved export register → One module namespace with qualified reexports.
- Failure: Missing or duplicate declaration blocks build qualification.
- Acceptance: See original contract.
- Consumer invariant: No authorization inference.
- Status: proposed binding; exact Rust export and feature compatibility pending.

### PB-017 — FC-152 → FC-136
- Anchor: primitives; proposed provider `src/primitives/mod.rs`.
- Provider responsibility: Compose primitives module family; declare direct children identifiers, ranges, sequences, values, versions..
- Semantic signature: Child interfaces and approved export register → One module namespace with qualified reexports.
- Failure: Missing or duplicate declaration blocks build qualification.
- Acceptance: See original contract.
- Consumer invariant: No journal validation or commitment.
- Status: proposed binding; exact Rust export and feature compatibility pending.

### PB-018 — FC-154 → FC-118
- Anchor: encoding; proposed provider `src/encoding/mod.rs`.
- Provider responsibility: Compose encoding module family; declare direct children binary, canonical, structured..
- Semantic signature: Child interfaces and approved export register → One module namespace with qualified reexports.
- Failure: Missing or duplicate declaration blocks build qualification.
- Acceptance: See original contract.
- Consumer invariant: No silent change of historical bytes.
- Status: proposed binding; exact Rust export and feature compatibility pending.

### PB-019 — FC-154 → FC-143
- Anchor: validation; proposed provider `src/validation/mod.rs`.
- Provider responsibility: Compose validation module family; declare direct children numeric, presence, range, resource_budget, text..
- Semantic signature: Child interfaces and approved export register → One module namespace with qualified reexports.
- Failure: Missing or duplicate declaration blocks build qualification.
- Acceptance: See original contract.
- Consumer invariant: No silent change of historical bytes.
- Status: proposed binding; exact Rust export and feature compatibility pending.

### PB-020 — FC-160 → FC-130
- Anchor: numeric/fractions; proposed provider `src/numeric/fractions/mod.rs`.
- Provider responsibility: Compose numeric/fractions module family; declare direct children percentage, ratio, rational..
- Semantic signature: Child interfaces and approved export register → One module namespace with qualified reexports.
- Failure: Missing or duplicate declaration blocks build qualification.
- Acceptance: See original contract.
- Consumer invariant: No automatic rate selection or inversion.
- Status: proposed binding; exact Rust export and feature compatibility pending.

### PB-021 — FC-161 → FC-130
- Anchor: numeric/fractions; proposed provider `src/numeric/fractions/mod.rs`.
- Provider responsibility: Compose numeric/fractions module family; declare direct children percentage, ratio, rational..
- Semantic signature: Child interfaces and approved export register → One module namespace with qualified reexports.
- Failure: Missing or duplicate declaration blocks build qualification.
- Acceptance: See original contract.
- Consumer invariant: Never rewrite original balances.
- Status: proposed binding; exact Rust export and feature compatibility pending.

### PB-022 — FC-162 → FC-134
- Anchor: numeric/rounding; proposed provider `src/numeric/rounding/mod.rs`.
- Provider responsibility: Compose numeric/rounding module family; declare direct children modes, quantization, residual..
- Semantic signature: Child interfaces and approved export register → One module namespace with qualified reexports.
- Failure: Missing or duplicate declaration blocks build qualification.
- Acceptance: See original contract.
- Consumer invariant: Delegate rounding to Common numeric; no implicit scale.
- Status: proposed binding; exact Rust export and feature compatibility pending.

### PB-023 — FC-162 → FC-124
- Anchor: monetary/conversion; proposed provider `src/monetary/conversion/mod.rs`.
- Provider responsibility: Compose monetary/conversion module family; declare direct children exact, loss_detection, quantized..
- Semantic signature: Child interfaces and approved export register → One module namespace with qualified reexports.
- Failure: Missing or duplicate declaration blocks build qualification.
- Acceptance: See original contract.
- Consumer invariant: Delegate rounding to Common numeric; no implicit scale.
- Status: proposed binding; exact Rust export and feature compatibility pending.

### PB-024 — FC-164 → FC-130
- Anchor: numeric/fractions; proposed provider `src/numeric/fractions/mod.rs`.
- Provider responsibility: Compose numeric/fractions module family; declare direct children percentage, ratio, rational..
- Semantic signature: Child interfaces and approved export register → One module namespace with qualified reexports.
- Failure: Missing or duplicate declaration blocks build qualification.
- Acceptance: See original contract.
- Consumer invariant: Positive ratios; consistent cycles; no decimal-only assumption.
- Status: proposed binding; exact Rust export and feature compatibility pending.

### PB-025 — FC-166 → FC-135
- Anchor: primitives/identifiers; proposed provider `src/primitives/identifiers/mod.rs`.
- Provider responsibility: Compose primitives/identifiers module family; declare direct children generation, namespace, parsing, representation, validation..
- Semantic signature: Child interfaces and approved export register → One module namespace with qualified reexports.
- Failure: Missing or duplicate declaration blocks build qualification.
- Acceptance: See original contract.
- Consumer invariant: Code reuse never merges identities.
- Status: proposed binding; exact Rust export and feature compatibility pending.

### PB-026 — FC-166 → FC-142
- Anchor: temporal; proposed provider `src/temporal/mod.rs`.
- Provider responsibility: Compose temporal module family; declare direct children civil_date, clocks, duration, instant, interval, offset, parsing..
- Semantic signature: Child interfaces and approved export register → One module namespace with qualified reexports.
- Failure: Missing or duplicate declaration blocks build qualification.
- Acceptance: See original contract.
- Consumer invariant: Code reuse never merges identities.
- Status: proposed binding; exact Rust export and feature compatibility pending.

### PB-027 — FC-168 → FC-130
- Anchor: numeric/fractions; proposed provider `src/numeric/fractions/mod.rs`.
- Provider responsibility: Compose numeric/fractions module family; declare direct children percentage, ratio, rational..
- Semantic signature: Child interfaces and approved export register → One module namespace with qualified reexports.
- Failure: Missing or duplicate declaration blocks build qualification.
- Acceptance: See original contract.
- Consumer invariant: Offset applies only to absolute values.
- Status: proposed binding; exact Rust export and feature compatibility pending.

### PB-028 — FC-169 → FC-130
- Anchor: numeric/fractions; proposed provider `src/numeric/fractions/mod.rs`.
- Provider responsibility: Compose numeric/fractions module family; declare direct children percentage, ratio, rational..
- Semantic signature: Child interfaces and approved export register → One module namespace with qualified reexports.
- Failure: Missing or duplicate declaration blocks build qualification.
- Acceptance: See original contract.
- Consumer invariant: Never infer density or time from unit symbols.
- Status: proposed binding; exact Rust export and feature compatibility pending.

### PB-029 — FC-170 → FC-130
- Anchor: numeric/fractions; proposed provider `src/numeric/fractions/mod.rs`.
- Provider responsibility: Compose numeric/fractions module family; declare direct children percentage, ratio, rational..
- Semantic signature: Child interfaces and approved export register → One module namespace with qualified reexports.
- Failure: Missing or duplicate declaration blocks build qualification.
- Acceptance: See original contract.
- Consumer invariant: Compose scales before rounding.
- Status: proposed binding; exact Rust export and feature compatibility pending.

### PB-030 — FC-172 → FC-131
- Anchor: numeric/integer; proposed provider `src/numeric/integer/mod.rs`.
- Provider responsibility: Compose numeric/integer module family; declare direct children checked, conversion..
- Semantic signature: Child interfaces and approved export register → One module namespace with qualified reexports.
- Failure: Missing or duplicate declaration blocks build qualification.
- Acceptance: See original contract.
- Consumer invariant: Checked exponents; distinguish count and angle.
- Status: proposed binding; exact Rust export and feature compatibility pending.

### PB-031 — FC-172 → FC-136
- Anchor: primitives; proposed provider `src/primitives/mod.rs`.
- Provider responsibility: Compose primitives module family; declare direct children identifiers, ranges, sequences, values, versions..
- Semantic signature: Child interfaces and approved export register → One module namespace with qualified reexports.
- Failure: Missing or duplicate declaration blocks build qualification.
- Acceptance: See original contract.
- Consumer invariant: Checked exponents; distinguish count and angle.
- Status: proposed binding; exact Rust export and feature compatibility pending.

### PB-032 — FC-175 → FC-135
- Anchor: primitives/identifiers; proposed provider `src/primitives/identifiers/mod.rs`.
- Provider responsibility: Compose primitives/identifiers module family; declare direct children generation, namespace, parsing, representation, validation..
- Semantic signature: Child interfaces and approved export register → One module namespace with qualified reexports.
- Failure: Missing or duplicate declaration blocks build qualification.
- Acceptance: See original contract.
- Consumer invariant: Symbols alone not globally unique.
- Status: proposed binding; exact Rust export and feature compatibility pending.

### PB-033 — FC-180 → FC-135
- Anchor: primitives/identifiers; proposed provider `src/primitives/identifiers/mod.rs`.
- Provider responsibility: Compose primitives/identifiers module family; declare direct children generation, namespace, parsing, representation, validation..
- Semantic signature: Child interfaces and approved export register → One module namespace with qualified reexports.
- Failure: Missing or duplicate declaration blocks build qualification.
- Acceptance: See original contract.
- Consumer invariant: No universal weekend assumption.
- Status: proposed binding; exact Rust export and feature compatibility pending.

### PB-034 — FC-180 → FC-142
- Anchor: temporal; proposed provider `src/temporal/mod.rs`.
- Provider responsibility: Compose temporal module family; declare direct children civil_date, clocks, duration, instant, interval, offset, parsing..
- Semantic signature: Child interfaces and approved export register → One module namespace with qualified reexports.
- Failure: Missing or duplicate declaration blocks build qualification.
- Acceptance: See original contract.
- Consumer invariant: No universal weekend assumption.
- Status: proposed binding; exact Rust export and feature compatibility pending.

### PB-035 — FC-186 → FC-130
- Anchor: numeric/fractions; proposed provider `src/numeric/fractions/mod.rs`.
- Provider responsibility: Compose numeric/fractions module family; declare direct children percentage, ratio, rational..
- Semantic signature: Child interfaces and approved export register → One module namespace with qualified reexports.
- Failure: Missing or duplicate declaration blocks build qualification.
- Acceptance: See original contract.
- Consumer invariant: Endpoint and denominator rules explicit.
- Status: proposed binding; exact Rust export and feature compatibility pending.

### PB-036 — FC-199 → FC-135
- Anchor: Common identifiers; proposed provider `src/primitives/identifiers/mod.rs`.
- Provider responsibility: Compose primitives/identifiers module family; declare direct children generation, namespace, parsing, representation, validation..
- Semantic signature: Child interfaces and approved export register → One module namespace with qualified reexports.
- Failure: Missing or duplicate declaration blocks build qualification.
- Acceptance: See original contract.
- Consumer invariant: Identity independent of display name.
- Status: proposed binding; exact Rust export and feature compatibility pending.

### PB-037 — FC-205 → FC-135
- Anchor: Common identifiers; proposed provider `src/primitives/identifiers/mod.rs`.
- Provider responsibility: Compose primitives/identifiers module family; declare direct children generation, namespace, parsing, representation, validation..
- Semantic signature: Child interfaces and approved export register → One module namespace with qualified reexports.
- Failure: Missing or duplicate declaration blocks build qualification.
- Acceptance: See original contract.
- Consumer invariant: Overlaps allowed; containment cycles forbidden.
- Status: proposed binding; exact Rust export and feature compatibility pending.

### PB-038 — FC-206 → FC-142
- Anchor: Common temporal; proposed provider `src/temporal/mod.rs`.
- Provider responsibility: Compose temporal module family; declare direct children civil_date, clocks, duration, instant, interval, offset, parsing..
- Semantic signature: Child interfaces and approved export register → One module namespace with qualified reexports.
- Failure: Missing or duplicate declaration blocks build qualification.
- Acceptance: See original contract.
- Consumer invariant: No future knowledge leakage.
- Status: proposed binding; exact Rust export and feature compatibility pending.

### PB-039 — FC-221 → FC-135
- Anchor: Common identifiers; proposed provider `src/primitives/identifiers/mod.rs`.
- Provider responsibility: Compose primitives/identifiers module family; declare direct children generation, namespace, parsing, representation, validation..
- Semantic signature: Child interfaces and approved export register → One module namespace with qualified reexports.
- Failure: Missing or duplicate declaration blocks build qualification.
- Acceptance: See original contract.
- Consumer invariant: Edition is part of meaning.
- Status: proposed binding; exact Rust export and feature compatibility pending.

### PB-040 — FC-221 → FC-140
- Anchor: versions; proposed provider `src/primitives/versions/mod.rs`.
- Provider responsibility: Compose primitives/versions module family; declare direct children comparison, progression, representation..
- Semantic signature: Child interfaces and approved export register → One module namespace with qualified reexports.
- Failure: Missing or duplicate declaration blocks build qualification.
- Acceptance: See original contract.
- Consumer invariant: Edition is part of meaning.
- Status: proposed binding; exact Rust export and feature compatibility pending.

### PB-041 — FC-226 → FC-142
- Anchor: Common temporal; proposed provider `src/temporal/mod.rs`.
- Provider responsibility: Compose temporal module family; declare direct children civil_date, clocks, duration, instant, interval, offset, parsing..
- Semantic signature: Child interfaces and approved export register → One module namespace with qualified reexports.
- Failure: Missing or duplicate declaration blocks build qualification.
- Acceptance: See original contract.
- Consumer invariant: Preserve historical editions.
- Status: proposed binding; exact Rust export and feature compatibility pending.

### PB-042 — FC-227 → FC-135
- Anchor: Common identifiers; proposed provider `src/primitives/identifiers/mod.rs`.
- Provider responsibility: Compose primitives/identifiers module family; declare direct children generation, namespace, parsing, representation, validation..
- Semantic signature: Child interfaces and approved export register → One module namespace with qualified reexports.
- Failure: Missing or duplicate declaration blocks build qualification.
- Acceptance: See original contract.
- Consumer invariant: Names are not identities.
- Status: proposed binding; exact Rust export and feature compatibility pending.

### PB-043 — FC-241 → FC-166
- Anchor: currency registry; proposed provider `src/currency/identity/registry.rs`.
- Provider responsibility: Stable currency identity resolution.
- Semantic signature: Opaque ID or alias, effective date, edition and provenance → Unique identity or explicit unresolved result.
- Failure: Ambiguous alias, conflicting edition.
- Acceptance: See original contract.
- Consumer invariant: Never mutate Money or infer identity from symbol.
- Status: proposed binding; exact Rust export and feature compatibility pending.

### PB-044 — FC-243 → FC-183
- Anchor: calendar civil validation; proposed provider `src/calendar/civil/validation.rs`.
- Provider responsibility: Calendar-specific civil date validation.
- Semantic signature: Calendar system and year/month/day → Validated date.
- Failure: Invalid date or unsupported system.
- Acceptance: See original contract.
- Consumer invariant: No change to instant or calendar semantics.
- Status: proposed binding; exact Rust export and feature compatibility pending.

### PB-045 — FC-244 → FC-135
- Anchor: Common identifiers; proposed provider `src/primitives/identifiers/mod.rs`.
- Provider responsibility: Compose primitives/identifiers module family; declare direct children generation, namespace, parsing, representation, validation..
- Semantic signature: Child interfaces and approved export register → One module namespace with qualified reexports.
- Failure: Missing or duplicate declaration blocks build qualification.
- Acceptance: See original contract.
- Consumer invariant: No implicit system locale.
- Status: proposed binding; exact Rust export and feature compatibility pending.

### PB-046 — FC-247 → FC-134
- Anchor: Common numeric rounding; proposed provider `src/numeric/rounding/mod.rs`.
- Provider responsibility: Compose numeric/rounding module family; declare direct children modes, quantization, residual..
- Semantic signature: Child interfaces and approved export register → One module namespace with qualified reexports.
- Failure: Missing or duplicate declaration blocks build qualification.
- Acceptance: See original contract.
- Consumer invariant: Display rounding never changes stored value.
- Status: proposed binding; exact Rust export and feature compatibility pending.

### PB-047 — FC-249 → FC-002
- Anchor: Common decimal parsing; proposed provider `src/numeric/decimal/parsing.rs`.
- Provider responsibility: Strict decimal text parser.
- Semantic signature: Text and explicit grammar version → Exact decimal.
- Failure: Malformed text or exhausted budget.
- Acceptance: Reject NaN, infinity and ambiguous separators..
- Consumer invariant: No guessing ambiguous separators.
- Status: proposed binding; exact Rust export and feature compatibility pending.

### PB-048 — FC-254 → FC-135
- Anchor: Common identifiers; proposed provider `src/primitives/identifiers/mod.rs`.
- Provider responsibility: Compose primitives/identifiers module family; declare direct children generation, namespace, parsing, representation, validation..
- Semantic signature: Child interfaces and approved export register → One module namespace with qualified reexports.
- Failure: Missing or duplicate declaration blocks build qualification.
- Acceptance: See original contract.
- Consumer invariant: No assertion of delivery completion.
- Status: proposed binding; exact Rust export and feature compatibility pending.

### PB-049 — FC-254 → FC-142
- Anchor: temporal; proposed provider `src/temporal/mod.rs`.
- Provider responsibility: Compose temporal module family; declare direct children civil_date, clocks, duration, instant, interval, offset, parsing..
- Semantic signature: Child interfaces and approved export register → One module namespace with qualified reexports.
- Failure: Missing or duplicate declaration blocks build qualification.
- Acceptance: See original contract.
- Consumer invariant: No assertion of delivery completion.
- Status: proposed binding; exact Rust export and feature compatibility pending.

### PB-050 — FC-256 → FC-176
- Anchor: Units; proposed provider `src/units/mod.rs`.
- Provider responsibility: Declare and curate units module.
- Semantic signature: Qualified child declarations: src/units/conversion/mod.rs, src/units/dimensions/mod.rs, src/units/identity/mod.rs, src/units/quantities/mod.rs → Reviewed module namespace.
- Failure: Missing or duplicate child declaration.
- Acceptance: See original contract.
- Consumer invariant: No inferred grade from price.
- Status: proposed binding; exact Rust export and feature compatibility pending.

### PB-051 — FC-260 → FC-135
- Anchor: Common identifiers; proposed provider `src/primitives/identifiers/mod.rs`.
- Provider responsibility: Compose primitives/identifiers module family; declare direct children generation, namespace, parsing, representation, validation..
- Semantic signature: Child interfaces and approved export register → One module namespace with qualified reexports.
- Failure: Missing or duplicate declaration blocks build qualification.
- Acceptance: See original contract.
- Consumer invariant: Names not identity.
- Status: proposed binding; exact Rust export and feature compatibility pending.

### PB-052 — FC-264 → FC-176
- Anchor: Units; proposed provider `src/units/mod.rs`.
- Provider responsibility: Declare and curate units module.
- Semantic signature: Qualified child declarations: src/units/conversion/mod.rs, src/units/dimensions/mod.rs, src/units/identity/mod.rs, src/units/quantities/mod.rs → Reviewed module namespace.
- Failure: Missing or duplicate child declaration.
- Acceptance: See original contract.
- Consumer invariant: Unknown measurement not pass.
- Status: proposed binding; exact Rust export and feature compatibility pending.

### PB-053 — FC-266 → FC-176
- Anchor: Units; proposed provider `src/units/mod.rs`.
- Provider responsibility: Declare and curate units module.
- Semantic signature: Qualified child declarations: src/units/conversion/mod.rs, src/units/dimensions/mod.rs, src/units/identity/mod.rs, src/units/quantities/mod.rs → Reviewed module namespace.
- Failure: Missing or duplicate child declaration.
- Acceptance: See original contract.
- Consumer invariant: No implicit moisture or density assumption.
- Status: proposed binding; exact Rust export and feature compatibility pending.

### PB-054 — FC-266 → FC-132
- Anchor: Common numeric; proposed provider `src/numeric/mod.rs`.
- Provider responsibility: Compose numeric module family; declare direct children approximation, decimal, fractions, integer, precision, rounding..
- Semantic signature: Child interfaces and approved export register → One module namespace with qualified reexports.
- Failure: Missing or duplicate declaration blocks build qualification.
- Acceptance: See original contract.
- Consumer invariant: No implicit moisture or density assumption.
- Status: proposed binding; exact Rust export and feature compatibility pending.

### PB-055 — FC-271 → FC-115
- Anchor: Common cryptography; proposed provider `src/cryptography/mod.rs`.
- Provider responsibility: Compose cryptography module family; declare direct children digest, hashing..
- Semantic signature: Child interfaces and approved export register → One module namespace with qualified reexports.
- Failure: Missing or duplicate declaration blocks build qualification.
- Acceptance: See original contract.
- Consumer invariant: Digest not proof of enforceability.
- Status: proposed binding; exact Rust export and feature compatibility pending.

### PB-056 — FC-273 → FC-135
- Anchor: Common identifiers; proposed provider `src/primitives/identifiers/mod.rs`.
- Provider responsibility: Compose primitives/identifiers module family; declare direct children generation, namespace, parsing, representation, validation..
- Semantic signature: Child interfaces and approved export register → One module namespace with qualified reexports.
- Failure: Missing or duplicate declaration blocks build qualification.
- Acceptance: See original contract.
- Consumer invariant: Revision distinct from identity.
- Status: proposed binding; exact Rust export and feature compatibility pending.

### PB-057 — FC-273 → FC-140
- Anchor: versions; proposed provider `src/primitives/versions/mod.rs`.
- Provider responsibility: Compose primitives/versions module family; declare direct children comparison, progression, representation..
- Semantic signature: Child interfaces and approved export register → One module namespace with qualified reexports.
- Failure: Missing or duplicate declaration blocks build qualification.
- Acceptance: See original contract.
- Consumer invariant: Revision distinct from identity.
- Status: proposed binding; exact Rust export and feature compatibility pending.

### PB-058 — FC-275 → FC-125
- Anchor: Common Money; proposed provider `src/monetary/mod.rs`.
- Provider responsibility: Compose monetary module family; declare direct children allocation, arithmetic, conversion, representation, validation..
- Semantic signature: Child interfaces and approved export register → One module namespace with qualified reexports.
- Failure: Missing or duplicate declaration blocks build qualification.
- Acceptance: See original contract.
- Consumer invariant: Promise not settlement.
- Status: proposed binding; exact Rust export and feature compatibility pending.

### PB-059 — FC-275 → FC-176
- Anchor: Units; proposed provider `src/units/mod.rs`.
- Provider responsibility: Declare and curate units module.
- Semantic signature: Qualified child declarations: src/units/conversion/mod.rs, src/units/dimensions/mod.rs, src/units/identity/mod.rs, src/units/quantities/mod.rs → Reviewed module namespace.
- Failure: Missing or duplicate child declaration.
- Acceptance: See original contract.
- Consumer invariant: Promise not settlement.
- Status: proposed binding; exact Rust export and feature compatibility pending.

### PB-060 — FC-279 → FC-190
- Anchor: Calendar; proposed provider `src/calendar/mod.rs`.
- Provider responsibility: Declare and curate calendar module.
- Semantic signature: Qualified child declarations: src/calendar/business/mod.rs, src/calendar/civil/mod.rs, src/calendar/compatibility/mod.rs, src/calendar/day_count/mod.rs, src/calendar/intervals/mod.rs, src/calendar/temporal/mod.rs → Reviewed module namespace.
- Failure: Missing or duplicate child declaration.
- Acceptance: See original contract.
- Consumer invariant: No posting or automatic settlement.
- Status: proposed binding; exact Rust export and feature compatibility pending.

### PB-061 — FC-280 → FC-220
- Anchor: Classification; proposed provider `src/classification/mod.rs`.
- Provider responsibility: Declare and curate classification module.
- Semantic signature: Qualified child declarations: src/classification/codes/mod.rs, src/classification/concepts/mod.rs, src/classification/extensions/mod.rs, src/classification/history/mod.rs, src/classification/labels/mod.rs, src/classification/mappings/mod.rs, src/classification/schemes/mod.rs → Reviewed module namespace.
- Failure: Missing or duplicate child declaration.
- Acceptance: See original contract.
- Consumer invariant: No accounting classification verdict.
- Status: proposed binding; exact Rust export and feature compatibility pending.

### PB-062 — FC-285 → FC-135
- Anchor: Common identifiers; proposed provider `src/primitives/identifiers/mod.rs`.
- Provider responsibility: Compose primitives/identifiers module family; declare direct children generation, namespace, parsing, representation, validation..
- Semantic signature: Child interfaces and approved export register → One module namespace with qualified reexports.
- Failure: Missing or duplicate declaration blocks build qualification.
- Acceptance: See original contract.
- Consumer invariant: Ticker not identity.
- Status: proposed binding; exact Rust export and feature compatibility pending.

### PB-063 — FC-287 → FC-274
- Anchor: Contracts; proposed provider `src/contracts/mod.rs`.
- Provider responsibility: Declare and curate contracts module.
- Semantic signature: Qualified child declarations: src/contracts/amendments/mod.rs, src/contracts/evidence/mod.rs, src/contracts/identity/mod.rs, src/contracts/terms/mod.rs → Reviewed module namespace.
- Failure: Missing or duplicate child declaration.
- Acceptance: See original contract.
- Consumer invariant: No actual settlement assertion.
- Status: proposed binding; exact Rust export and feature compatibility pending.

### PB-064 — FC-287 → FC-190
- Anchor: Calendar; proposed provider `src/calendar/mod.rs`.
- Provider responsibility: Declare and curate calendar module.
- Semantic signature: Qualified child declarations: src/calendar/business/mod.rs, src/calendar/civil/mod.rs, src/calendar/compatibility/mod.rs, src/calendar/day_count/mod.rs, src/calendar/intervals/mod.rs, src/calendar/temporal/mod.rs → Reviewed module namespace.
- Failure: Missing or duplicate child declaration.
- Acceptance: See original contract.
- Consumer invariant: No actual settlement assertion.
- Status: proposed binding; exact Rust export and feature compatibility pending.

### PB-065 — FC-287 → FC-125
- Anchor: Common Money; proposed provider `src/monetary/mod.rs`.
- Provider responsibility: Compose monetary module family; declare direct children allocation, arithmetic, conversion, representation, validation..
- Semantic signature: Child interfaces and approved export register → One module namespace with qualified reexports.
- Failure: Missing or duplicate declaration blocks build qualification.
- Acceptance: See original contract.
- Consumer invariant: No actual settlement assertion.
- Status: proposed binding; exact Rust export and feature compatibility pending.

### PB-066 — FC-288 → FC-274
- Anchor: Contracts; proposed provider `src/contracts/mod.rs`.
- Provider responsibility: Declare and curate contracts module.
- Semantic signature: Qualified child declarations: src/contracts/amendments/mod.rs, src/contracts/evidence/mod.rs, src/contracts/identity/mod.rs, src/contracts/terms/mod.rs → Reviewed module namespace.
- Failure: Missing or duplicate child declaration.
- Acceptance: See original contract.
- Consumer invariant: No NAV calculation.
- Status: proposed binding; exact Rust export and feature compatibility pending.

### PB-067 — FC-289 → FC-274
- Anchor: Contracts; proposed provider `src/contracts/mod.rs`.
- Provider responsibility: Declare and curate contracts module.
- Semantic signature: Qualified child declarations: src/contracts/amendments/mod.rs, src/contracts/evidence/mod.rs, src/contracts/identity/mod.rs, src/contracts/terms/mod.rs → Reviewed module namespace.
- Failure: Missing or duplicate child declaration.
- Acceptance: See original contract.
- Consumer invariant: Unknown trigger not satisfied.
- Status: proposed binding; exact Rust export and feature compatibility pending.

### PB-068 — FC-289 → FC-125
- Anchor: Common Money; proposed provider `src/monetary/mod.rs`.
- Provider responsibility: Compose monetary module family; declare direct children allocation, arithmetic, conversion, representation, validation..
- Semantic signature: Child interfaces and approved export register → One module namespace with qualified reexports.
- Failure: Missing or duplicate declaration blocks build qualification.
- Acceptance: See original contract.
- Consumer invariant: Unknown trigger not satisfied.
- Status: proposed binding; exact Rust export and feature compatibility pending.

### PB-069 — FC-290 → FC-274
- Anchor: Contracts; proposed provider `src/contracts/mod.rs`.
- Provider responsibility: Declare and curate contracts module.
- Semantic signature: Qualified child declarations: src/contracts/amendments/mod.rs, src/contracts/evidence/mod.rs, src/contracts/identity/mod.rs, src/contracts/terms/mod.rs → Reviewed module namespace.
- Failure: Missing or duplicate child declaration.
- Acceptance: See original contract.
- Consumer invariant: No accrual posting.
- Status: proposed binding; exact Rust export and feature compatibility pending.

### PB-070 — FC-290 → FC-190
- Anchor: Calendar; proposed provider `src/calendar/mod.rs`.
- Provider responsibility: Declare and curate calendar module.
- Semantic signature: Qualified child declarations: src/calendar/business/mod.rs, src/calendar/civil/mod.rs, src/calendar/compatibility/mod.rs, src/calendar/day_count/mod.rs, src/calendar/intervals/mod.rs, src/calendar/temporal/mod.rs → Reviewed module namespace.
- Failure: Missing or duplicate child declaration.
- Acceptance: See original contract.
- Consumer invariant: No accrual posting.
- Status: proposed binding; exact Rust export and feature compatibility pending.

### PB-071 — FC-291 → FC-274
- Anchor: Contracts; proposed provider `src/contracts/mod.rs`.
- Provider responsibility: Declare and curate contracts module.
- Semantic signature: Qualified child declarations: src/contracts/amendments/mod.rs, src/contracts/evidence/mod.rs, src/contracts/identity/mod.rs, src/contracts/terms/mod.rs → Reviewed module namespace.
- Failure: Missing or duplicate child declaration.
- Acceptance: See original contract.
- Consumer invariant: No valuation or execution.
- Status: proposed binding; exact Rust export and feature compatibility pending.

### PB-072 — FC-291 → FC-132
- Anchor: Common numeric; proposed provider `src/numeric/mod.rs`.
- Provider responsibility: Compose numeric module family; declare direct children approximation, decimal, fractions, integer, precision, rounding..
- Semantic signature: Child interfaces and approved export register → One module namespace with qualified reexports.
- Failure: Missing or duplicate declaration blocks build qualification.
- Acceptance: See original contract.
- Consumer invariant: No valuation or execution.
- Status: proposed binding; exact Rust export and feature compatibility pending.

### PB-073 — FC-292 → FC-274
- Anchor: Contracts; proposed provider `src/contracts/mod.rs`.
- Provider responsibility: Declare and curate contracts module.
- Semantic signature: Qualified child declarations: src/contracts/amendments/mod.rs, src/contracts/evidence/mod.rs, src/contracts/identity/mod.rs, src/contracts/terms/mod.rs → Reviewed module namespace.
- Failure: Missing or duplicate child declaration.
- Acceptance: See original contract.
- Consumer invariant: No ownership register or dividend declaration.
- Status: proposed binding; exact Rust export and feature compatibility pending.

### PB-074 — FC-297 → FC-115
- Anchor: Common cryptography; proposed provider `src/cryptography/mod.rs`.
- Provider responsibility: Compose cryptography module family; declare direct children digest, hashing..
- Semantic signature: Child interfaces and approved export register → One module namespace with qualified reexports.
- Failure: Missing or duplicate declaration blocks build qualification.
- Acceptance: See original contract.
- Consumer invariant: Digest not truth or authorization.
- Status: proposed binding; exact Rust export and feature compatibility pending.

### PB-075 — FC-299 → FC-176
- Anchor: Units; proposed provider `src/units/mod.rs`.
- Provider responsibility: Declare and curate units module.
- Semantic signature: Qualified child declarations: src/units/conversion/mod.rs, src/units/dimensions/mod.rs, src/units/identity/mod.rs, src/units/quantities/mod.rs → Reviewed module namespace.
- Failure: Missing or duplicate child declaration.
- Acceptance: See original contract.
- Consumer invariant: No accounting recognition.
- Status: proposed binding; exact Rust export and feature compatibility pending.

### PB-076 — FC-301 → FC-135
- Anchor: Common identifiers; proposed provider `src/primitives/identifiers/mod.rs`.
- Provider responsibility: Compose primitives/identifiers module family; declare direct children generation, namespace, parsing, representation, validation..
- Semantic signature: Child interfaces and approved export register → One module namespace with qualified reexports.
- Failure: Missing or duplicate declaration blocks build qualification.
- Acceptance: See original contract.
- Consumer invariant: Not ledger idempotency authority.
- Status: proposed binding; exact Rust export and feature compatibility pending.

### PB-077 — FC-305 → FC-220
- Anchor: Classification; proposed provider `src/classification/mod.rs`.
- Provider responsibility: Declare and curate classification module.
- Semantic signature: Qualified child declarations: src/classification/codes/mod.rs, src/classification/concepts/mod.rs, src/classification/extensions/mod.rs, src/classification/history/mod.rs, src/classification/labels/mod.rs, src/classification/mappings/mod.rs, src/classification/schemes/mod.rs → Reviewed module namespace.
- Failure: Missing or duplicate child declaration.
- Acceptance: See original contract.
- Consumer invariant: No automatic journal mapping.
- Status: proposed binding; exact Rust export and feature compatibility pending.

### PB-078 — FC-308 → FC-142
- Anchor: Common temporal; proposed provider `src/temporal/mod.rs`.
- Provider responsibility: Compose temporal module family; declare direct children civil_date, clocks, duration, instant, interval, offset, parsing..
- Semantic signature: Child interfaces and approved export register → One module namespace with qualified reexports.
- Failure: Missing or duplicate declaration blocks build qualification.
- Acceptance: See original contract.
- Consumer invariant: No ledger ordering inferred.
- Status: proposed binding; exact Rust export and feature compatibility pending.

### PB-079 — FC-310 → FC-190
- Anchor: Calendar; proposed provider `src/calendar/mod.rs`.
- Provider responsibility: Declare and curate calendar module.
- Semantic signature: Qualified child declarations: src/calendar/business/mod.rs, src/calendar/civil/mod.rs, src/calendar/compatibility/mod.rs, src/calendar/day_count/mod.rs, src/calendar/intervals/mod.rs, src/calendar/temporal/mod.rs → Reviewed module namespace.
- Failure: Missing or duplicate child declaration.
- Acceptance: See original contract.
- Consumer invariant: No summing incompatible currencies.
- Status: proposed binding; exact Rust export and feature compatibility pending.

### PB-080 — FC-310 → FC-125
- Anchor: Common Money; proposed provider `src/monetary/mod.rs`.
- Provider responsibility: Compose monetary module family; declare direct children allocation, arithmetic, conversion, representation, validation..
- Semantic signature: Child interfaces and approved export register → One module namespace with qualified reexports.
- Failure: Missing or duplicate declaration blocks build qualification.
- Acceptance: See original contract.
- Consumer invariant: No summing incompatible currencies.
- Status: proposed binding; exact Rust export and feature compatibility pending.

### PB-081 — FC-311 → FC-021
- Anchor: Common numeric interpolation; proposed provider `src/numeric/approximation/interpolation.rs`.
- Provider responsibility: Generic numerical interpolation.
- Semantic signature: Ordered knots, query and method → Exact or bounded result.
- Failure: Invalid knots or unsupported extrapolation.
- Acceptance: Linear midpoint exact; duplicate abscissa rejected..
- Consumer invariant: No implicit extrapolation.
- Status: proposed binding; exact Rust export and feature compatibility pending.

### PB-082 — FC-314 → FC-190
- Anchor: Calendar; proposed provider `src/calendar/mod.rs`.
- Provider responsibility: Declare and curate calendar module.
- Semantic signature: Qualified child declarations: src/calendar/business/mod.rs, src/calendar/civil/mod.rs, src/calendar/compatibility/mod.rs, src/calendar/day_count/mod.rs, src/calendar/intervals/mod.rs, src/calendar/temporal/mod.rs → Reviewed module namespace.
- Failure: Missing or duplicate child declaration.
- Acceptance: See original contract.
- Consumer invariant: Nominal and effective rates distinct.
- Status: proposed binding; exact Rust export and feature compatibility pending.

### PB-083 — FC-314 → FC-132
- Anchor: Common numeric; proposed provider `src/numeric/mod.rs`.
- Provider responsibility: Compose numeric module family; declare direct children approximation, decimal, fractions, integer, precision, rounding..
- Semantic signature: Child interfaces and approved export register → One module namespace with qualified reexports.
- Failure: Missing or duplicate declaration blocks build qualification.
- Acceptance: See original contract.
- Consumer invariant: Nominal and effective rates distinct.
- Status: proposed binding; exact Rust export and feature compatibility pending.

### PB-084 — FC-317 → FC-134
- Anchor: Common rounding; proposed provider `src/numeric/rounding/mod.rs`.
- Provider responsibility: Compose numeric/rounding module family; declare direct children modes, quantization, residual..
- Semantic signature: Child interfaces and approved export register → One module namespace with qualified reexports.
- Failure: Missing or duplicate declaration blocks build qualification.
- Acceptance: See original contract.
- Consumer invariant: No implicit rounding.
- Status: proposed binding; exact Rust export and feature compatibility pending.

### PB-085 — FC-317 → FC-124
- Anchor: monetary conversion; proposed provider `src/monetary/conversion/mod.rs`.
- Provider responsibility: Compose monetary/conversion module family; declare direct children exact, loss_detection, quantized..
- Semantic signature: Child interfaces and approved export register → One module namespace with qualified reexports.
- Failure: Missing or duplicate declaration blocks build qualification.
- Acceptance: See original contract.
- Consumer invariant: No implicit rounding.
- Status: proposed binding; exact Rust export and feature compatibility pending.

### PB-086 — FC-318 → FC-190
- Anchor: Calendar; proposed provider `src/calendar/mod.rs`.
- Provider responsibility: Declare and curate calendar module.
- Semantic signature: Qualified child declarations: src/calendar/business/mod.rs, src/calendar/civil/mod.rs, src/calendar/compatibility/mod.rs, src/calendar/day_count/mod.rs, src/calendar/intervals/mod.rs, src/calendar/temporal/mod.rs → Reviewed module namespace.
- Failure: Missing or duplicate child declaration.
- Acceptance: See original contract.
- Consumer invariant: Principal conservation and explicit residual.
- Status: proposed binding; exact Rust export and feature compatibility pending.

### PB-087 — FC-318 → FC-125
- Anchor: Common Money; proposed provider `src/monetary/mod.rs`.
- Provider responsibility: Compose monetary module family; declare direct children allocation, arithmetic, conversion, representation, validation..
- Semantic signature: Child interfaces and approved export register → One module namespace with qualified reexports.
- Failure: Missing or duplicate declaration blocks build qualification.
- Acceptance: See original contract.
- Consumer invariant: Principal conservation and explicit residual.
- Status: proposed binding; exact Rust export and feature compatibility pending.

### PB-088 — FC-320 → FC-128
- Anchor: Common numerical approximation; proposed provider `src/numeric/approximation/mod.rs`.
- Provider responsibility: Compose numeric/approximation module family; declare direct children error_bounds, finite, interpolation, solvers, tolerance, transcendental..
- Semantic signature: Child interfaces and approved export register → One module namespace with qualified reexports.
- Failure: Missing or duplicate declaration blocks build qualification.
- Acceptance: See original contract.
- Consumer invariant: Units and perturbation recorded.
- Status: proposed binding; exact Rust export and feature compatibility pending.

### PB-089 — FC-322 → FC-022
- Anchor: Common solvers; proposed provider `src/numeric/approximation/solvers.rs`.
- Provider responsibility: Bounded deterministic root solving.
- Semantic signature: Function contract, bracket, tolerance and budget → Root enclosure or failure.
- Failure: No bracket, cancellation or exhaustion.
- Acceptance: Nonconvergent function returns failure..
- Consumer invariant: No assumption of unique root.
- Status: proposed binding; exact Rust export and feature compatibility pending.

### PB-090 — FC-324 → FC-023
- Anchor: Common transcendental algorithms; proposed provider `src/numeric/approximation/transcendental.rs`.
- Provider responsibility: Decimal exp log and related approximations.
- Semantic signature: Exact argument, function and precision context → Certified approximation.
- Failure: Domain error or nonconvergence.
- Acceptance: log(1)=0; log(0) rejected..
- Consumer invariant: Positive admissible factor; no float fallback.
- Status: proposed binding; exact Rust export and feature compatibility pending.

### PB-091 — FC-327 → FC-111
- Anchor: Common accumulation; proposed provider `src/accumulation/mod.rs`.
- Provider responsibility: Compose accumulation module family; declare direct children incremental, keyed, merge, ordered, signed_movement, sum..
- Semantic signature: Child interfaces and approved export register → One module namespace with qualified reexports.
- Failure: Missing or duplicate declaration blocks build qualification.
- Acceptance: See original contract.
- Consumer invariant: No incompatible units or silent normalization.
- Status: proposed binding; exact Rust export and feature compatibility pending.

### PB-092 — FC-329 → FC-008
- Anchor: Common rational; proposed provider `src/numeric/fractions/rational.rs`.
- Provider responsibility: Reduced exact rational representation.
- Semantic signature: Numerator and denominator → Normalized rational.
- Failure: Zero denominator.
- Acceptance: 2/6 equals 1/3; zero denominator rejected..
- Consumer invariant: Sample and population denominators distinct.
- Status: proposed binding; exact Rust export and feature compatibility pending.

### PB-093 — FC-329 → FC-111
- Anchor: accumulation; proposed provider `src/accumulation/mod.rs`.
- Provider responsibility: Compose accumulation module family; declare direct children incremental, keyed, merge, ordered, signed_movement, sum..
- Semantic signature: Child interfaces and approved export register → One module namespace with qualified reexports.
- Failure: Missing or duplicate declaration blocks build qualification.
- Acceptance: See original contract.
- Consumer invariant: Sample and population denominators distinct.
- Status: proposed binding; exact Rust export and feature compatibility pending.

### PB-094 — FC-330 → FC-128
- Anchor: Common approximation; proposed provider `src/numeric/approximation/mod.rs`.
- Provider responsibility: Compose numeric/approximation module family; declare direct children error_bounds, finite, interpolation, solvers, tolerance, transcendental..
- Semantic signature: Child interfaces and approved export register → One module namespace with qualified reexports.
- Failure: Missing or duplicate declaration blocks build qualification.
- Acceptance: See original contract.
- Consumer invariant: CDF monotone within certified bounds.
- Status: proposed binding; exact Rust export and feature compatibility pending.

### PB-095 — FC-331 → FC-008
- Anchor: Common rational; proposed provider `src/numeric/fractions/rational.rs`.
- Provider responsibility: Reduced exact rational representation.
- Semantic signature: Numerator and denominator → Normalized rational.
- Failure: Zero denominator.
- Acceptance: 2/6 equals 1/3; zero denominator rejected..
- Consumer invariant: Mass nonnegative and normalized.
- Status: proposed binding; exact Rust export and feature compatibility pending.

### PB-096 — FC-334 → FC-022
- Anchor: Common solvers; proposed provider `src/numeric/approximation/solvers.rs`.
- Provider responsibility: Bounded deterministic root solving.
- Semantic signature: Function contract, bracket, tolerance and budget → Root enclosure or failure.
- Failure: No bracket, cancellation or exhaustion.
- Acceptance: Nonconvergent function returns failure..
- Consumer invariant: No silent rank deficiency.
- Status: proposed binding; exact Rust export and feature compatibility pending.

### PB-097 — FC-336 → FC-190
- Anchor: Calendar; proposed provider `src/calendar/mod.rs`.
- Provider responsibility: Declare and curate calendar module.
- Semantic signature: Qualified child declarations: src/calendar/business/mod.rs, src/calendar/civil/mod.rs, src/calendar/compatibility/mod.rs, src/calendar/day_count/mod.rs, src/calendar/intervals/mod.rs, src/calendar/temporal/mod.rs → Reviewed module namespace.
- Failure: Missing or duplicate child declaration.
- Acceptance: See original contract.
- Consumer invariant: No future observation leakage.
- Status: proposed binding; exact Rust export and feature compatibility pending.

### PB-098 — FC-339 → FC-008
- Anchor: Common rational arithmetic; proposed provider `src/numeric/fractions/rational.rs`.
- Provider responsibility: Reduced exact rational representation.
- Semantic signature: Numerator and denominator → Normalized rational.
- Failure: Zero denominator.
- Acceptance: 2/6 equals 1/3; zero denominator rejected..
- Consumer invariant: Nonnegative and total one unless explicit normalization.
- Status: proposed binding; exact Rust export and feature compatibility pending.

### PB-099 — FC-341 → FC-021
- Anchor: interpolation; proposed provider `src/numeric/approximation/interpolation.rs`.
- Provider responsibility: Generic numerical interpolation.
- Semantic signature: Ordered knots, query and method → Exact or bounded result.
- Failure: Invalid knots or unsupported extrapolation.
- Acceptance: Linear midpoint exact; duplicate abscissa rejected..
- Consumer invariant: No hidden interpolation choice.
- Status: proposed binding; exact Rust export and feature compatibility pending.

### PB-100 — FC-343 → FC-131
- Anchor: Common integers; proposed provider `src/numeric/integer/mod.rs`.
- Provider responsibility: Compose numeric/integer module family; declare direct children checked, conversion..
- Semantic signature: Child interfaces and approved export register → One module namespace with qualified reexports.
- Failure: Missing or duplicate declaration blocks build qualification.
- Acceptance: See original contract.
- Consumer invariant: No use as security randomness.
- Status: proposed binding; exact Rust export and feature compatibility pending.

### PB-101 — FC-344 → FC-128
- Anchor: Common approximation; proposed provider `src/numeric/approximation/mod.rs`.
- Provider responsibility: Compose numeric/approximation module family; declare direct children error_bounds, finite, interpolation, solvers, tolerance, transcendental..
- Semantic signature: Child interfaces and approved export register → One module namespace with qualified reexports.
- Failure: Missing or duplicate declaration blocks build qualification.
- Acceptance: See original contract.
- Consumer invariant: Confidence not prediction or numerical error.
- Status: proposed binding; exact Rust export and feature compatibility pending.

### PB-102 — FC-348 → FC-140
- Anchor: Common versions; proposed provider `src/primitives/versions/mod.rs`.
- Provider responsibility: Compose primitives/versions module family; declare direct children comparison, progression, representation..
- Semantic signature: Child interfaces and approved export register → One module namespace with qualified reexports.
- Failure: Missing or duplicate declaration blocks build qualification.
- Acceptance: See original contract.
- Consumer invariant: No retrospective overwrite.
- Status: proposed binding; exact Rust export and feature compatibility pending.

### PB-103 — FC-348 → FC-190
- Anchor: Calendar; proposed provider `src/calendar/mod.rs`.
- Provider responsibility: Declare and curate calendar module.
- Semantic signature: Qualified child declarations: src/calendar/business/mod.rs, src/calendar/civil/mod.rs, src/calendar/compatibility/mod.rs, src/calendar/day_count/mod.rs, src/calendar/intervals/mod.rs, src/calendar/temporal/mod.rs → Reviewed module namespace.
- Failure: Missing or duplicate child declaration.
- Acceptance: See original contract.
- Consumer invariant: No retrospective overwrite.
- Status: proposed binding; exact Rust export and feature compatibility pending.

### PB-104 — FC-350 → FC-274
- Anchor: Contracts; proposed provider `src/contracts/mod.rs`.
- Provider responsibility: Declare and curate contracts module.
- Semantic signature: Qualified child declarations: src/contracts/amendments/mod.rs, src/contracts/evidence/mod.rs, src/contracts/identity/mod.rs, src/contracts/terms/mod.rs → Reviewed module namespace.
- Failure: Missing or duplicate child declaration.
- Acceptance: See original contract.
- Consumer invariant: Expectation not actual payment.
- Status: proposed binding; exact Rust export and feature compatibility pending.

### PB-105 — FC-350 → FC-125
- Anchor: Common Money; proposed provider `src/monetary/mod.rs`.
- Provider responsibility: Compose monetary module family; declare direct children allocation, arithmetic, conversion, representation, validation..
- Semantic signature: Child interfaces and approved export register → One module namespace with qualified reexports.
- Failure: Missing or duplicate declaration blocks build qualification.
- Acceptance: See original contract.
- Consumer invariant: Expectation not actual payment.
- Status: proposed binding; exact Rust export and feature compatibility pending.

### PB-106 — FC-352 → FC-337
- Anchor: Statistics; proposed provider `src/statistics/mod.rs`.
- Provider responsibility: Declare and curate statistics module.
- Semantic signature: Qualified child declarations: src/statistics/aggregation/mod.rs, src/statistics/descriptive/mod.rs, src/statistics/distributions/mod.rs, src/statistics/estimation/mod.rs, src/statistics/forecasting/mod.rs, src/statistics/probability/mod.rs, src/statistics/ranking/mod.rs, src/statistics/sampling/mod.rs, src/statistics/uncertainty/mod.rs → Reviewed module namespace.
- Failure: Missing or duplicate child declaration.
- Acceptance: See original contract.
- Consumer invariant: No automatic assumption adoption.
- Status: proposed binding; exact Rust export and feature compatibility pending.

### PB-107 — FC-362 → FC-190
- Anchor: Calendar; proposed provider `src/calendar/mod.rs`.
- Provider responsibility: Declare and curate calendar module.
- Semantic signature: Qualified child declarations: src/calendar/business/mod.rs, src/calendar/civil/mod.rs, src/calendar/compatibility/mod.rs, src/calendar/day_count/mod.rs, src/calendar/intervals/mod.rs, src/calendar/temporal/mod.rs → Reviewed module namespace.
- Failure: Missing or duplicate child declaration.
- Acceptance: See original contract.
- Consumer invariant: No negative mass or implicit interpolation.
- Status: proposed binding; exact Rust export and feature compatibility pending.

### PB-108 — FC-366 → FC-118
- Anchor: Common encoding; proposed provider `src/encoding/mod.rs`.
- Provider responsibility: Compose encoding module family; declare direct children binary, canonical, structured..
- Semantic signature: Child interfaces and approved export register → One module namespace with qualified reexports.
- Failure: Missing or duplicate declaration blocks build qualification.
- Acceptance: See original contract.
- Consumer invariant: Original evidence bytes retained.
- Status: proposed binding; exact Rust export and feature compatibility pending.

### PB-109 — FC-366 → FC-113
- Anchor: digests; proposed provider `src/cryptography/digest/mod.rs`.
- Provider responsibility: Compose cryptography/digest module family; declare direct children algorithm, representation, validation..
- Semantic signature: Child interfaces and approved export register → One module namespace with qualified reexports.
- Failure: Missing or duplicate declaration blocks build qualification.
- Acceptance: See original contract.
- Consumer invariant: Original evidence bytes retained.
- Status: proposed binding; exact Rust export and feature compatibility pending.

### PB-110 — FC-367 → FC-167
- Anchor: Currency; proposed provider `src/currency/mod.rs`.
- Provider responsibility: Declare and curate currency module.
- Semantic signature: Qualified child declarations: src/currency/compatibility/mod.rs, src/currency/conversion/mod.rs, src/currency/denomination/mod.rs, src/currency/identity/mod.rs → Reviewed module namespace.
- Failure: Missing or duplicate child declaration.
- Acceptance: See original contract.
- Consumer invariant: Observation never grants posting authority.
- Status: proposed binding; exact Rust export and feature compatibility pending.

### PB-111 — FC-370 → FC-135
- Anchor: Common identifiers; proposed provider `src/primitives/identifiers/mod.rs`.
- Provider responsibility: Compose primitives/identifiers module family; declare direct children generation, namespace, parsing, representation, validation..
- Semantic signature: Child interfaces and approved export register → One module namespace with qualified reexports.
- Failure: Missing or duplicate declaration blocks build qualification.
- Acceptance: See original contract.
- Consumer invariant: Equal prices do not imply equal observations.
- Status: proposed binding; exact Rust export and feature compatibility pending.

### PB-112 — FC-370 → FC-286
- Anchor: Financial Instruments; proposed provider `src/financial_instruments/mod.rs`.
- Provider responsibility: Declare and curate financial_instruments module.
- Semantic signature: Qualified child declarations: src/financial_instruments/classification/mod.rs, src/financial_instruments/history/mod.rs, src/financial_instruments/identity/mod.rs, src/financial_instruments/terms/mod.rs → Reviewed module namespace.
- Failure: Missing or duplicate child declaration.
- Acceptance: See original contract.
- Consumer invariant: Equal prices do not imply equal observations.
- Status: proposed binding; exact Rust export and feature compatibility pending.

### PB-113 — FC-372 → FC-142
- Anchor: Common temporal; proposed provider `src/temporal/mod.rs`.
- Provider responsibility: Compose temporal module family; declare direct children civil_date, clocks, duration, instant, interval, offset, parsing..
- Semantic signature: Child interfaces and approved export register → One module namespace with qualified reexports.
- Failure: Missing or duplicate declaration blocks build qualification.
- Acceptance: See original contract.
- Consumer invariant: No look-ahead in as-known selection.
- Status: proposed binding; exact Rust export and feature compatibility pending.

### PB-114 — FC-372 → FC-190
- Anchor: Calendar; proposed provider `src/calendar/mod.rs`.
- Provider responsibility: Declare and curate calendar module.
- Semantic signature: Qualified child declarations: src/calendar/business/mod.rs, src/calendar/civil/mod.rs, src/calendar/compatibility/mod.rs, src/calendar/day_count/mod.rs, src/calendar/intervals/mod.rs, src/calendar/temporal/mod.rs → Reviewed module namespace.
- Failure: Missing or duplicate child declaration.
- Acceptance: See original contract.
- Consumer invariant: No look-ahead in as-known selection.
- Status: proposed binding; exact Rust export and feature compatibility pending.

### PB-115 — FC-376 → FC-167
- Anchor: Currency; proposed provider `src/currency/mod.rs`.
- Provider responsibility: Declare and curate currency module.
- Semantic signature: Qualified child declarations: src/currency/compatibility/mod.rs, src/currency/conversion/mod.rs, src/currency/denomination/mod.rs, src/currency/identity/mod.rs → Reviewed module namespace.
- Failure: Missing or duplicate child declaration.
- Acceptance: See original contract.
- Consumer invariant: No silent midpoint or inversion.
- Status: proposed binding; exact Rust export and feature compatibility pending.

### PB-116 — FC-376 → FC-176
- Anchor: Units; proposed provider `src/units/mod.rs`.
- Provider responsibility: Declare and curate units module.
- Semantic signature: Qualified child declarations: src/units/conversion/mod.rs, src/units/dimensions/mod.rs, src/units/identity/mod.rs, src/units/quantities/mod.rs → Reviewed module namespace.
- Failure: Missing or duplicate child declaration.
- Acceptance: See original contract.
- Consumer invariant: No silent midpoint or inversion.
- Status: proposed binding; exact Rust export and feature compatibility pending.

### PB-117 — FC-376 → FC-132
- Anchor: Common numeric; proposed provider `src/numeric/mod.rs`.
- Provider responsibility: Compose numeric module family; declare direct children approximation, decimal, fractions, integer, precision, rounding..
- Semantic signature: Child interfaces and approved export register → One module namespace with qualified reexports.
- Failure: Missing or duplicate declaration blocks build qualification.
- Acceptance: See original contract.
- Consumer invariant: No silent midpoint or inversion.
- Status: proposed binding; exact Rust export and feature compatibility pending.

### PB-118 — FC-381 → FC-125
- Anchor: Common Money; proposed provider `src/monetary/mod.rs`.
- Provider responsibility: Compose monetary module family; declare direct children allocation, arithmetic, conversion, representation, validation..
- Semantic signature: Child interfaces and approved export register → One module namespace with qualified reexports.
- Failure: Missing or duplicate declaration blocks build qualification.
- Acceptance: See original contract.
- Consumer invariant: No implicit depreciation or accounting posting.
- Status: proposed binding; exact Rust export and feature compatibility pending.

### PB-119 — FC-381 → FC-176
- Anchor: Units; proposed provider `src/units/mod.rs`.
- Provider responsibility: Declare and curate units module.
- Semantic signature: Qualified child declarations: src/units/conversion/mod.rs, src/units/dimensions/mod.rs, src/units/identity/mod.rs, src/units/quantities/mod.rs → Reviewed module namespace.
- Failure: Missing or duplicate child declaration.
- Acceptance: See original contract.
- Consumer invariant: No implicit depreciation or accounting posting.
- Status: proposed binding; exact Rust export and feature compatibility pending.

### PB-120 — FC-383 → FC-369
- Anchor: Market Data; proposed provider `src/market_data/mod.rs`.
- Provider responsibility: Declare and curate market_data module.
- Semantic signature: Qualified child declarations: src/market_data/curves/mod.rs, src/market_data/datasets/mod.rs, src/market_data/exchange_rates/mod.rs, src/market_data/observations/mod.rs, src/market_data/quality/mod.rs, src/market_data/quotes/mod.rs, src/market_data/selection/mod.rs, src/market_data/series/mod.rs → Reviewed module namespace.
- Failure: Missing or duplicate child declaration.
- Acceptance: See original contract.
- Consumer invariant: No invented comparable or automatic midpoint.
- Status: proposed binding; exact Rust export and feature compatibility pending.

### PB-121 — FC-386 → FC-118
- Anchor: Common encoding; proposed provider `src/encoding/mod.rs`.
- Provider responsibility: Compose encoding module family; declare direct children binary, canonical, structured..
- Semantic signature: Child interfaces and approved export register → One module namespace with qualified reexports.
- Failure: Missing or duplicate declaration blocks build qualification.
- Acceptance: See original contract.
- Consumer invariant: No substitution of latest observation.
- Status: proposed binding; exact Rust export and feature compatibility pending.

### PB-122 — FC-387 → FC-369
- Anchor: Market Data; proposed provider `src/market_data/mod.rs`.
- Provider responsibility: Declare and curate market_data module.
- Semantic signature: Qualified child declarations: src/market_data/curves/mod.rs, src/market_data/datasets/mod.rs, src/market_data/exchange_rates/mod.rs, src/market_data/observations/mod.rs, src/market_data/quality/mod.rs, src/market_data/quotes/mod.rs, src/market_data/selection/mod.rs, src/market_data/series/mod.rs → Reviewed module namespace.
- Failure: Missing or duplicate child declaration.
- Acceptance: See original contract.
- Consumer invariant: Missing distinct from zero; no future leakage.
- Status: proposed binding; exact Rust export and feature compatibility pending.

### PB-123 — FC-387 → FC-167
- Anchor: Currency; proposed provider `src/currency/mod.rs`.
- Provider responsibility: Declare and curate currency module.
- Semantic signature: Qualified child declarations: src/currency/compatibility/mod.rs, src/currency/conversion/mod.rs, src/currency/denomination/mod.rs, src/currency/identity/mod.rs → Reviewed module namespace.
- Failure: Missing or duplicate child declaration.
- Acceptance: See original contract.
- Consumer invariant: Missing distinct from zero; no future leakage.
- Status: proposed binding; exact Rust export and feature compatibility pending.

### PB-124 — FC-387 → FC-176
- Anchor: Units; proposed provider `src/units/mod.rs`.
- Provider responsibility: Declare and curate units module.
- Semantic signature: Qualified child declarations: src/units/conversion/mod.rs, src/units/dimensions/mod.rs, src/units/identity/mod.rs, src/units/quantities/mod.rs → Reviewed module namespace.
- Failure: Missing or duplicate child declaration.
- Acceptance: See original contract.
- Consumer invariant: Missing distinct from zero; no future leakage.
- Status: proposed binding; exact Rust export and feature compatibility pending.

### PB-125 — FC-387 → FC-190
- Anchor: Calendar; proposed provider `src/calendar/mod.rs`.
- Provider responsibility: Declare and curate calendar module.
- Semantic signature: Qualified child declarations: src/calendar/business/mod.rs, src/calendar/civil/mod.rs, src/calendar/compatibility/mod.rs, src/calendar/day_count/mod.rs, src/calendar/intervals/mod.rs, src/calendar/temporal/mod.rs → Reviewed module namespace.
- Failure: Missing or duplicate child declaration.
- Acceptance: See original contract.
- Consumer invariant: Missing distinct from zero; no future leakage.
- Status: proposed binding; exact Rust export and feature compatibility pending.

### PB-126 — FC-389 → FC-229
- Anchor: Standards; proposed provider `src/standards/mod.rs`.
- Provider responsibility: Declare and curate standards module.
- Semantic signature: Qualified child declarations: src/standards/adoption/mod.rs, src/standards/editions/mod.rs, src/standards/identity/mod.rs, src/standards/policy/mod.rs, src/standards/provisions/mod.rs, src/standards/registry/mod.rs, src/standards/relationships/mod.rs → Reviewed module namespace.
- Failure: Missing or duplicate child declaration.
- Acceptance: See original contract.
- Consumer invariant: No universal hierarchy across standards.
- Status: proposed binding; exact Rust export and feature compatibility pending.

### PB-127 — FC-391 → FC-229
- Anchor: Standards; proposed provider `src/standards/mod.rs`.
- Provider responsibility: Declare and curate standards module.
- Semantic signature: Qualified child declarations: src/standards/adoption/mod.rs, src/standards/editions/mod.rs, src/standards/identity/mod.rs, src/standards/policy/mod.rs, src/standards/provisions/mod.rs, src/standards/registry/mod.rs, src/standards/relationships/mod.rs → Reviewed module namespace.
- Failure: Missing or duplicate child declaration.
- Acceptance: See original contract.
- Consumer invariant: No accounting impairment decision.
- Status: proposed binding; exact Rust export and feature compatibility pending.

### PB-128 — FC-393 → FC-135
- Anchor: Common identifiers; proposed provider `src/primitives/identifiers/mod.rs`.
- Provider responsibility: Compose primitives/identifiers module family; declare direct children generation, namespace, parsing, representation, validation..
- Semantic signature: Child interfaces and approved export register → One module namespace with qualified reexports.
- Failure: Missing or duplicate declaration blocks build qualification.
- Acceptance: See original contract.
- Consumer invariant: No automatic substitution of method.
- Status: proposed binding; exact Rust export and feature compatibility pending.

### PB-129 — FC-393 → FC-140
- Anchor: versions; proposed provider `src/primitives/versions/mod.rs`.
- Provider responsibility: Compose primitives/versions module family; declare direct children comparison, progression, representation..
- Semantic signature: Child interfaces and approved export register → One module namespace with qualified reexports.
- Failure: Missing or duplicate declaration blocks build qualification.
- Acceptance: See original contract.
- Consumer invariant: No automatic substitution of method.
- Status: proposed binding; exact Rust export and feature compatibility pending.

### PB-130 — FC-393 → FC-229
- Anchor: Standards; proposed provider `src/standards/mod.rs`.
- Provider responsibility: Declare and curate standards module.
- Semantic signature: Qualified child declarations: src/standards/adoption/mod.rs, src/standards/editions/mod.rs, src/standards/identity/mod.rs, src/standards/policy/mod.rs, src/standards/provisions/mod.rs, src/standards/registry/mod.rs, src/standards/relationships/mod.rs → Reviewed module namespace.
- Failure: Missing or duplicate child declaration.
- Acceptance: See original contract.
- Consumer invariant: No automatic substitution of method.
- Status: proposed binding; exact Rust export and feature compatibility pending.

### PB-131 — FC-396 → FC-286
- Anchor: Financial Instruments; proposed provider `src/financial_instruments/mod.rs`.
- Provider responsibility: Declare and curate financial_instruments module.
- Semantic signature: Qualified child declarations: src/financial_instruments/classification/mod.rs, src/financial_instruments/history/mod.rs, src/financial_instruments/identity/mod.rs, src/financial_instruments/terms/mod.rs → Reviewed module namespace.
- Failure: Missing or duplicate child declaration.
- Acceptance: See original contract.
- Consumer invariant: Payoff distinct from model price.
- Status: proposed binding; exact Rust export and feature compatibility pending.

### PB-132 — FC-396 → FC-337
- Anchor: Statistics; proposed provider `src/statistics/mod.rs`.
- Provider responsibility: Declare and curate statistics module.
- Semantic signature: Qualified child declarations: src/statistics/aggregation/mod.rs, src/statistics/descriptive/mod.rs, src/statistics/distributions/mod.rs, src/statistics/estimation/mod.rs, src/statistics/forecasting/mod.rs, src/statistics/probability/mod.rs, src/statistics/ranking/mod.rs, src/statistics/sampling/mod.rs, src/statistics/uncertainty/mod.rs → Reviewed module namespace.
- Failure: Missing or duplicate child declaration.
- Acceptance: See original contract.
- Consumer invariant: Payoff distinct from model price.
- Status: proposed binding; exact Rust export and feature compatibility pending.

### PB-133 — FC-398 → FC-125
- Anchor: Common monetary; proposed provider `src/monetary/mod.rs`.
- Provider responsibility: Compose monetary module family; declare direct children allocation, arithmetic, conversion, representation, validation..
- Semantic signature: Child interfaces and approved export register → One module namespace with qualified reexports.
- Failure: Missing or duplicate declaration blocks build qualification.
- Acceptance: See original contract.
- Consumer invariant: No hidden rounding.
- Status: proposed binding; exact Rust export and feature compatibility pending.

### PB-134 — FC-398 → FC-134
- Anchor: rounding; proposed provider `src/numeric/rounding/mod.rs`.
- Provider responsibility: Compose numeric/rounding module family; declare direct children modes, quantization, residual..
- Semantic signature: Child interfaces and approved export register → One module namespace with qualified reexports.
- Failure: Missing or duplicate declaration blocks build qualification.
- Acceptance: See original contract.
- Consumer invariant: No hidden rounding.
- Status: proposed binding; exact Rust export and feature compatibility pending.

### PB-135 — FC-400 → FC-337
- Anchor: Statistics; proposed provider `src/statistics/mod.rs`.
- Provider responsibility: Declare and curate statistics module.
- Semantic signature: Qualified child declarations: src/statistics/aggregation/mod.rs, src/statistics/descriptive/mod.rs, src/statistics/distributions/mod.rs, src/statistics/estimation/mod.rs, src/statistics/forecasting/mod.rs, src/statistics/probability/mod.rs, src/statistics/ranking/mod.rs, src/statistics/sampling/mod.rs, src/statistics/uncertainty/mod.rs → Reviewed module namespace.
- Failure: Missing or duplicate child declaration.
- Acceptance: See original contract.
- Consumer invariant: Numerical error distinct from model uncertainty.
- Status: proposed binding; exact Rust export and feature compatibility pending.


## Batch 64 — Rust interface and allocation qualification
See assurance/RUST-PUBLIC-INTERFACE-QUALIFICATION.md and assurance/EXACT-ALLOCATION-CORRECTION.md under Common. All 135 PB bindings reviewed; exact exports remain pending. OR-005 proposes a shared integer apportionment kernel, subject to approval and path reconciliation. Allocation nontermination is production-blocking. No new compile edges or D4 promotion; existing source evidence reused.


## Batch 95 — Canonical type reconciliation
See `assurance/CANONICAL-TYPE-RECONCILIATION.md` under Common: sixteen proposed semantic ownership pairs, fresh Money source evidence, checked construction and decoding, dimensionless rates, evidence identity and compatibility gates. Existing FC paths and statuses unchanged; concrete exports and package placement pending.


## Batch 101 numerical prerequisite refinement

See `assurance/NUMERICAL-PREREQUISITE-CLOSURE.md` under Common for 32 individual numerical anchor dispositions, concrete candidate providers, source evidence and counterexamples. No executable closure or dependency admission; FC-320 and FC-334 require additional algorithm ownership decisions. Existing statuses retained.


## Batch 103 — Identity and evidence
29 existing file contracts received targeted dispositions in `assurance/CANONICAL-IDENTITY-EVIDENCE-CLOSURE.md`. No new FC identifiers or admitted edges; 187 incomplete contracts retain status. Reference streaming comparisons passed 36/36; Rust qualification pending.

## Batch 124 — Individual interface signatures: numerical and monetary core

Scope: FC-001–041 only. Source evidence reused from Batch 122 money.rs and Batch 123 document_money.rs at pinned commit a8b5ac33941a5a008718c45c6771f0d78de503d3. No fresh repository fetch or Rust compilation. All signatures below are proposed except the existing Money::parse signature. Names are not verified exports. Preserve root Money identity; SignedAmount must be an alias or validated view, not another arithmetic engine. BigInt is a provisional integer abstraction, not an approved dependency. Ratio and Percentage must specify units and conversion exactly. WorkBudget is caller-owned, monotonically consumed, and must cover coefficient sizes, allocation and intermediate work; no partial authoritative result on exhaustion. Borrowed inputs do not escape calls; outputs own their data. Error enums must distinguish invalid input, zero denominator, currency mismatch, unsupported policy, inexactness and resource exhaustion. No implicit f64 monetary conversion. Comparison may require budget qualification for large scales; the proposed compare_money signature must be revisited if its implementation cannot bound work. Quantized results carry residual and policy identity. DivisionEvidence must distinguish exact rational from explicitly rounded output. Allocation uses stable unique recipient identities and exact integer quotas, no residual loop proportional to amount. Existing unbudgeted Money::parse is compatibility only; strict callers use parse_money_exact. No new edges admitted; all existing prerequisite statuses retained.

| Contract | Canonical path | Proposed signature |
|---|---|---|
| FC-001 | `src/numeric/decimal/representation.rs` | `Decimal::from_parts(coefficient: BigInt, scale: Scale, budget: &mut WorkBudget) -> Result<Decimal, NumericError>` |
| FC-002 | `src/numeric/decimal/parsing.rs` | `parse_decimal(text: &str, budget: &mut WorkBudget) -> Result<Decimal, NumericError>` |
| FC-003 | `src/numeric/decimal/comparison.rs` | `compare_decimal(a: &Decimal, b: &Decimal, budget: &mut WorkBudget) -> Result<Ordering, NumericError>` |
| FC-004 | `src/numeric/decimal/arithmetic.rs` | `add_decimal(a: &Decimal, b: &Decimal, budget: &mut WorkBudget) -> Result<Decimal, NumericError>` |
| FC-005 | `src/numeric/decimal/canonical.rs` | `canonical_decimal(value: &Decimal, edition: &EncodingEdition, budget: &mut WorkBudget) -> Result<String, NumericError>` |
| FC-006 | `src/numeric/integer/checked.rs` | `checked_add(a: &BigInt, b: &BigInt, budget: &mut WorkBudget) -> Result<BigInt, NumericError>` |
| FC-007 | `src/numeric/integer/conversion.rs` | `to_i64(value: &BigInt) -> Result<i64, NumericError>` |
| FC-008 | `src/numeric/fractions/rational.rs` | `Rational::new(numerator: BigInt, denominator: BigInt, budget: &mut WorkBudget) -> Result<Rational, NumericError>` |
| FC-009 | `src/numeric/fractions/ratio.rs` | `Ratio::new(value: Rational) -> Ratio` |
| FC-010 | `src/numeric/fractions/percentage.rs` | `Percentage::from_ratio(value: &Ratio, budget: &mut WorkBudget) -> Result<Percentage, NumericError>` |
| FC-011 | `src/numeric/precision/context.rs` | `PrecisionContext::validate(&self) -> Result<(), NumericError>` |
| FC-012 | `src/numeric/precision/exactness.rs` | `Exactness::is_exact(&self) -> bool` |
| FC-013 | `src/numeric/precision/representability.rs` | `is_representable(value: &Rational, scale: Scale, budget: &mut WorkBudget) -> Result<bool, NumericError>` |
| FC-014 | `src/numeric/precision/scale.rs` | `Scale::try_from_i64(value: i64) -> Result<Scale, NumericError>` |
| FC-015 | `src/numeric/rounding/modes.rs` | `RoundingMode::validate_for(&self, policy: &QuantizationPolicy) -> Result<(), NumericError>` |
| FC-016 | `src/numeric/rounding/quantization.rs` | `quantize(value: &Rational, policy: &QuantizationPolicy, budget: &mut WorkBudget) -> Result<Quantized<Decimal>, NumericError>` |
| FC-017 | `src/numeric/rounding/residual.rs` | `residual(original: &Rational, rounded: &Decimal, budget: &mut WorkBudget) -> Result<Rational, NumericError>` |
| FC-018 | `src/numeric/approximation/error_bounds.rs` | `Enclosure::new(lower: Decimal, upper: Decimal) -> Result<Enclosure, NumericError>` |
| FC-019 | `src/numeric/approximation/finite.rs` | `Finite::try_from_f64(value: f64) -> Result<Finite, NumericError>` |
| FC-020 | `src/numeric/approximation/tolerance.rs` | `Tolerance::validate(&self) -> Result<(), NumericError>` |
| FC-021 | `src/numeric/approximation/interpolation.rs` | `interpolate(points: &[Point], x: &Decimal, policy: &InterpolationPolicy, budget: &mut WorkBudget) -> Result<Enclosure, NumericError>` |
| FC-022 | `src/numeric/approximation/solvers.rs` | `solve_root<F: ScalarFunction>(f: &F, bracket: &Interval, policy: &SolverPolicy, budget: &mut WorkBudget) -> Result<RootEvidence, NumericError>` |
| FC-023 | `src/numeric/approximation/transcendental.rs` | `evaluate_transcendental(op: TranscendentalOp, x: &Decimal, ctx: &PrecisionContext, budget: &mut WorkBudget) -> Result<Enclosure, NumericError>` |
| FC-024 | `src/monetary/representation/amount.rs` | `Money::parse(text: &str) -> Result<Money, MoneyError>` |
| FC-025 | `src/monetary/representation/currency_amount.rs` | `CurrencyAmount::new(amount: Money, currency: CurrencyId) -> CurrencyAmount` |
| FC-026 | `src/monetary/representation/signed_amount.rs` | `SignedAmount::new(amount: Money) -> SignedAmount` |
| FC-027 | `src/monetary/arithmetic/addition.rs` | `add_money(a: &CurrencyAmount, b: &CurrencyAmount, budget: &mut WorkBudget) -> Result<CurrencyAmount, MoneyError>` |
| FC-028 | `src/monetary/arithmetic/subtraction.rs` | `subtract_money(a: &CurrencyAmount, b: &CurrencyAmount, budget: &mut WorkBudget) -> Result<CurrencyAmount, MoneyError>` |
| FC-029 | `src/monetary/arithmetic/comparison.rs` | `compare_money(a: &CurrencyAmount, b: &CurrencyAmount) -> Result<Ordering, MoneyError>` |
| FC-030 | `src/monetary/arithmetic/multiplication.rs` | `multiply_money(a: &Money, factor: &Decimal, budget: &mut WorkBudget) -> Result<Money, MoneyError>` |
| FC-031 | `src/monetary/arithmetic/division.rs` | `divide_checked(a: &Money, b: &Money, policy: &DivisionPolicy, budget: &mut WorkBudget) -> Result<DivisionEvidence, MoneyError>` |
| FC-032 | `src/monetary/conversion/exact.rs` | `parse_money_exact(text: &str, budget: &mut WorkBudget) -> Result<Money, MoneyError>` |
| FC-033 | `src/monetary/conversion/loss_detection.rs` | `detect_loss(original: &Decimal, converted: &Decimal, budget: &mut WorkBudget) -> Result<LossEvidence, MoneyError>` |
| FC-034 | `src/monetary/conversion/quantized.rs` | `quantize_money(value: &Money, policy: &QuantizationPolicy, budget: &mut WorkBudget) -> Result<Quantized<Money>, MoneyError>` |
| FC-035 | `src/monetary/allocation/proportional.rs` | `allocate_proportional(total: &Money, recipients: &[RecipientId], policy: &AllocationPolicy, budget: &mut WorkBudget) -> Result<AllocationResult, AllocationError>` |
| FC-036 | `src/monetary/allocation/weighted.rs` | `allocate_checked(total: &Money, shares: &[WeightedShare], policy: &AllocationPolicy, budget: &mut WorkBudget) -> Result<AllocationResult, AllocationError>` |
| FC-037 | `src/monetary/allocation/remainder.rs` | `rank_remainders(shares: &[ExactQuota], budget: &mut WorkBudget) -> Result<Vec<RecipientId>, AllocationError>` |
| FC-038 | `src/monetary/allocation/reconciliation.rs` | `reconcile_allocation(target: &Money, result: &AllocationResult, budget: &mut WorkBudget) -> Result<(), AllocationError>` |
| FC-039 | `src/monetary/validation/amount.rs` | `validate_amount(value: &Money, policy: &AmountPolicy) -> Result<(), MoneyError>` |
| FC-040 | `src/monetary/validation/currency_compatibility.rs` | `require_same_currency(a: &CurrencyId, b: &CurrencyId) -> Result<(), MoneyError>` |
| FC-041 | `src/monetary/validation/scale.rs` | `validate_scale(value: &Money, policy: &ScalePolicy) -> Result<(), MoneyError>` |

Acceptance: compile each signature against the actual provider and consumer, verify type identity and visibility, check all supported feature/target combinations, exercise typed failures and resource budgets, verify historical canonical bytes unchanged. Remaining FC-042–487 require subsequent signature review; no claim of full interface closure.

## Batch 125 — Foundational interface signature reconciliation

Scope FC-042–103 (62 paths); FC-104–156 compatibility and assembly deferred, specialist reference data FC-157 onward deferred. Archive-based review using prior ids.rs, clock.rs, dates.rs, hash.rs and money.rs evidence; no fresh source fetch. All names are proposed, not compiled exports. Generic type declarations and error conversion bindings remain to be specified. No new edges or status promotions.

| Contract | Canonical path | Proposed interface |
|---|---|---|
| FC-042 | `src/foundation/types.rs` | `validate_type_identity(value: &TypeDescriptor, expected: &TypeDescriptor) -> Result<(), CompatibilityError>` |
| FC-043 | `src/foundation/semantics.rs` | `validate_semantics(actual: &SemanticEdition, required: &SemanticEdition) -> Result<(), CompatibilityError>` |
| FC-044 | `src/foundation/invariants.rs` | `check_invariant(value: &InvariantEvidence) -> Result<(), ValidationError>` |
| FC-045 | `src/foundation/capabilities.rs` | `require_capability(set: &CapabilitySet, required: &CapabilityId) -> Result<(), CompatibilityError>` |
| FC-046 | `src/errors/arithmetic.rs` | `ArithmeticError enum: ZeroDenominator, Unrepresentable, BudgetExceeded` |
| FC-047 | `src/errors/compatibility.rs` | `CompatibilityError enum: IncompatibleEdition, CurrencyMismatch, UnsupportedCapability` |
| FC-048 | `src/errors/conversion.rs` | `ConversionError enum: Inexact, InvalidSource, Unrepresentable` |
| FC-049 | `src/errors/representation.rs` | `RepresentationError enum: Malformed, UnsupportedEncoding, NonCanonical` |
| FC-050 | `src/errors/resource.rs` | `ResourceError enum: BudgetExceeded, AllocationFailed, Cancelled` |
| FC-051 | `src/errors/temporal.rs` | `TemporalError enum: InvalidDate, InvalidOffset, OutOfRange, Ambiguous` |
| FC-052 | `src/errors/validation.rs` | `ValidationError enum: Missing, Malformed, Conflict, OutOfRange` |
| FC-053 | `src/primitives/identifiers/representation.rs` | `Identifier::from_parts(namespace: NamespaceId, local: LocalId) -> Result<Identifier, ValidationError>` |
| FC-054 | `src/primitives/identifiers/namespace.rs` | `NamespaceId::parse(text: &str, budget: &mut WorkBudget) -> Result<NamespaceId, ValidationError>` |
| FC-055 | `src/primitives/identifiers/parsing.rs` | `parse_identifier(text: &str, edition: &EncodingEdition, budget: &mut WorkBudget) -> Result<Identifier, ValidationError>` |
| FC-056 | `src/primitives/identifiers/validation.rs` | `validate_identifier(id: &Identifier, policy: &IdentifierPolicy) -> Result<(), ValidationError>` |
| FC-057 | `src/primitives/identifiers/generation.rs` | `generate_identifier(source: &mut impl IdentifierSource, namespace: &NamespaceId, budget: &mut WorkBudget) -> Result<Identifier, ResourceError>` |
| FC-058 | `src/primitives/versions/representation.rs` | `VersionId::parse(text: &str, budget: &mut WorkBudget) -> Result<VersionId, ValidationError>` |
| FC-059 | `src/primitives/versions/comparison.rs` | `compare_versions(a: &VersionId, b: &VersionId, policy: &VersionPolicy) -> Result<Ordering, CompatibilityError>` |
| FC-060 | `src/primitives/versions/progression.rs` | `next_version(current: &VersionId, policy: &VersionPolicy) -> Result<VersionId, ValidationError>` |
| FC-061 | `src/primitives/sequences/representation.rs` | `Sequence::new(value: u64) -> Sequence` |
| FC-062 | `src/primitives/sequences/progression.rs` | `Sequence::next(self) -> Result<Sequence, SequenceError>` |
| FC-063 | `src/primitives/sequences/exhaustion.rs` | `SequenceError enum: Exhausted` |
| FC-064 | `src/primitives/ranges/bounds.rs` | `Bounds::new(lower: Bound<T>, upper: Bound<T>) -> Result<Bounds<T>, ValidationError> where T: Ord` |
| FC-065 | `src/primitives/ranges/intervals.rs` | `Interval::new(start: T, end: T) -> Result<Interval<T>, ValidationError> where T: Ord` |
| FC-066 | `src/primitives/values/comparison.rs` | `compare_values(a: &TypedValue, b: &TypedValue, budget: &mut WorkBudget) -> Result<Ordering, CompatibilityError>` |
| FC-067 | `src/primitives/values/presence.rs` | `Presence<T> enum: Missing, Null, Present(T)` |
| FC-068 | `src/primitives/values/typed_value.rs` | `TypedValue::validate(&self, schema: &ValueSchema, budget: &mut WorkBudget) -> Result<(), ValidationError>` |
| FC-069 | `src/accumulation/sum.rs` | `sum_exact(values: impl Iterator<Item = Money>, budget: &mut WorkBudget) -> Result<Money, ArithmeticError>` |
| FC-070 | `src/accumulation/incremental.rs` | `Accumulator::push(&mut self, value: &Money, budget: &mut WorkBudget) -> Result<(), ArithmeticError>` |
| FC-071 | `src/accumulation/keyed.rs` | `KeyedAccumulator::push(&mut self, key: &Identifier, value: &Money, budget: &mut WorkBudget) -> Result<(), ArithmeticError>` |
| FC-072 | `src/accumulation/merge.rs` | `merge_accumulators(a: &Accumulator, b: &Accumulator, budget: &mut WorkBudget) -> Result<Accumulator, ArithmeticError>` |
| FC-073 | `src/accumulation/ordered.rs` | `accumulate_ordered(items: &[SequencedAmount], budget: &mut WorkBudget) -> Result<Money, ValidationError>` |
| FC-074 | `src/accumulation/signed_movement.rs` | `signed_movement(amount: &Money, direction: MovementDirection) -> Result<Money, ValidationError>` |
| FC-075 | `src/temporal/civil_date.rs` | `CivilDate::new(year: i64, month: u8, day: u8) -> Result<CivilDate, TemporalError>` |
| FC-076 | `src/temporal/instant.rs` | `Instant::from_parts(seconds: i64, nanos: u32) -> Result<Instant, TemporalError>` |
| FC-077 | `src/temporal/duration.rs` | `Duration::from_parts(seconds: i64, nanos: i32) -> Result<Duration, TemporalError>` |
| FC-078 | `src/temporal/offset.rs` | `Offset::from_seconds(seconds: i32) -> Result<Offset, TemporalError>` |
| FC-079 | `src/temporal/interval.rs` | `TemporalInterval::new(start: Instant, end: Instant) -> Result<TemporalInterval, TemporalError>` |
| FC-080 | `src/temporal/parsing.rs` | `parse_instant(text: &str, edition: &TemporalEdition, budget: &mut WorkBudget) -> Result<Instant, TemporalError>` |
| FC-081 | `src/temporal/clocks/contract.rs` | `trait Clock { fn now(&self) -> Result<Instant, TemporalError>; }` |
| FC-082 | `src/temporal/clocks/supplied.rs` | `SuppliedClock::new(instant: Instant) -> SuppliedClock` |
| FC-083 | `src/temporal/clocks/system.rs` | `SystemClock::now(&self) -> Result<Instant, TemporalError>` |
| FC-084 | `src/cryptography/digest/algorithm.rs` | `DigestAlgorithm::resolve(id: &AlgorithmId) -> Result<DigestAlgorithm, CompatibilityError>` |
| FC-085 | `src/cryptography/digest/representation.rs` | `Digest::new(algorithm: DigestAlgorithm, bytes: Vec<u8>) -> Result<Digest, ValidationError>` |
| FC-086 | `src/cryptography/digest/validation.rs` | `validate_digest(value: &Digest) -> Result<(), ValidationError>` |
| FC-087 | `src/cryptography/hashing/sha256.rs` | `sha256(bytes: &[u8], budget: &mut WorkBudget) -> Result<Digest, ResourceError>` |
| FC-088 | `src/cryptography/hashing/streaming.rs` | `trait DigestStream { fn update(&mut self, bytes: &[u8], budget: &mut WorkBudget) -> Result<(), ResourceError>; fn finish(self) -> Result<Digest, ResourceError>; }` |
| FC-089 | `src/cryptography/hashing/verification.rs` | `verify_digest(expected: &Digest, actual: &Digest) -> Result<bool, CompatibilityError>` |
| FC-090 | `src/encoding/binary/base64.rs` | `decode_base64(text: &str, edition: &EncodingEdition, budget: &mut WorkBudget) -> Result<Vec<u8>, RepresentationError>` |
| FC-091 | `src/encoding/binary/hexadecimal.rs` | `decode_hex(text: &str, budget: &mut WorkBudget) -> Result<Vec<u8>, RepresentationError>` |
| FC-092 | `src/encoding/canonical/decimal.rs` | `encode_decimal(value: &Decimal, edition: &EncodingEdition, budget: &mut WorkBudget) -> Result<String, RepresentationError>` |
| FC-093 | `src/encoding/canonical/integer.rs` | `encode_integer(value: &BigInt, edition: &EncodingEdition, budget: &mut WorkBudget) -> Result<String, RepresentationError>` |
| FC-094 | `src/encoding/canonical/ordering.rs` | `compare_canonical_keys(a: &str, b: &str, edition: &EncodingEdition) -> Result<Ordering, RepresentationError>` |
| FC-095 | `src/encoding/canonical/text.rs` | `encode_text(text: &str, edition: &EncodingEdition, budget: &mut WorkBudget) -> Result<Vec<u8>, RepresentationError>` |
| FC-096 | `src/encoding/structured/extraction.rs` | `extract_field<'a>(object: &'a StructuredValue, key: &str) -> Result<Presence<&'a StructuredValue>, ValidationError>` |
| FC-097 | `src/encoding/structured/presence.rs` | `require_present<T>(value: Presence<T>) -> Result<T, ValidationError>` |
| FC-098 | `src/encoding/structured/validation.rs` | `validate_structure(value: &StructuredValue, schema: &ValueSchema, budget: &mut WorkBudget) -> Result<(), ValidationError>` |
| FC-099 | `src/validation/numeric.rs` | `validate_numeric(value: &Decimal, policy: &NumericPolicy, budget: &mut WorkBudget) -> Result<(), ValidationError>` |
| FC-100 | `src/validation/presence.rs` | `validate_presence<T>(value: &Presence<T>, policy: &PresencePolicy) -> Result<(), ValidationError>` |
| FC-101 | `src/validation/range.rs` | `validate_range<T: Ord>(value: &T, bounds: &Bounds<T>) -> Result<(), ValidationError>` |
| FC-102 | `src/validation/resource_budget.rs` | `WorkBudget::charge(&mut self, cost: WorkCost) -> Result<(), ResourceError>` |
| FC-103 | `src/validation/text.rs` | `validate_text(text: &str, policy: &TextPolicy, budget: &mut WorkBudget) -> Result<(), ValidationError>` |

### Qualification rules
Identity generation consumes supplied entropy or authoritative identity source; no claim of uniqueness from local counters. Version comparison requires a declared scheme; sequence exhaustion never wraps. Bounds and intervals explicitly define endpoint inclusion; temporal intervals use half-open semantics and reject reversed endpoints. CivilDate validates month lengths and leap years; instant nanoseconds are normalized and checked; duration and offset policies need explicit ranges. SystemClock is a compatibility adapter, not a scheduling authority; wall clock is not monotonic. Accumulation accepts already qualified currency and movement semantics; no ledger replay or accounting policy. Merge must reject incompatible scopes and duplicate evidence where applicable. Digest equality is not authentication; Security owns signatures and trust. Streaming hashing must use reviewed implementation and reject updates after finalization. Canonical decimal encoding delegates to FC-005, not a second formatter; structured extraction borrows from its input only. Reject duplicate keys before map construction at Wire boundary. Missing/null/present are distinct; malformed is a typed error, not a fourth successful value. WorkBudget charges must be checked before allocation; no fixed business-size limits. Error enums above are illustrative minimum variants; all budgeted functions must preserve resource failure via explicit variants or a shared error wrapper. Generic comparison and validation need budget qualification for unbounded operands. No partial authoritative output on failure.

Acceptance: compile exact signatures and type identities, test exhaustion, malformed input, historical replay, duplicate identities, leap-day boundaries, digest chunk equivalence, and budget failures. No Rust tests executed. Cumulative detailed pass 103/487.

## Batch 126 — Compatibility and module assembly

Fresh complete lib.rs, pinned commit a8b5ac33941a5a008718c45c6771f0d78de503d3, blob 73ad8040a697df04af553b24bb660f5b624d1a4a. Twelve public modules and three root reexports observed. Root py_round/py_round2 are binary float parity helpers; favorable_adverse classifies zero as adverse; with_id overwrites existing id on objects and silently ignores nonobjects; secret_from_environment reads process environment, secret_from selects first nonblank trimmed VIMBAI_JWT_SECRET then JWT_SECRET. Proposed migration: presentation parity adapters only; variance policy belongs to consuming domain; structured stamping requires explicit collision policy; secret resolution belongs to Security/deployment integration, preserving compatibility until callers migrate. No current call sites verified.

| Contract | Canonical path | Proposed assembly or adapter contract |
|---|---|---|
| FC-104 | `src/compatibility/deprecated_exports.rs` | Inventory deprecated exports by exact old path and signature; retain only qualified aliases; attach migration edition and consumer evidence. |
| FC-105 | `src/compatibility/legacy_decimal.rs` | adapt_legacy_decimal(value: f64) -> Result<Lossy<Money>, ConversionError>; never recover claimed original precision. |
| FC-106 | `src/compatibility/legacy_decimal_text.rs` | parse_legacy_decimal_text(text: &str, budget: &mut WorkBudget) -> Result<Money, ConversionError>; preserve lexical evidence separately. |
| FC-107 | `src/compatibility/legacy_identifier.rs` | adapt_legacy_identifier(text: &str, namespace: &NamespaceId) -> Result<Identifier, ValidationError>; no uniqueness claim. |
| FC-108 | `src/compatibility/legacy_payload.rs` | extract_legacy_payload(value: &StructuredValue, key: &str) -> Result<Presence<&StructuredValue>, ValidationError>; explicit input lifetime on return. |
| FC-109 | `src/compatibility/legacy_rounding.rs` | legacy_round(value: f64, places: usize) -> f64; preserve only qualified presentation parity; authoritative rounding delegates to FC-016. |
| FC-110 | `src/compatibility/legacy_timestamp.rs` | adapt_legacy_timestamp(value: f64, policy: &TemporalEdition) -> Result<Lossy<Instant>, TemporalError>; reject nonfinite and out-of-range. |
| FC-111 | `src/accumulation/mod.rs` | Declare direct children: incremental, keyed, merge, ordered, signed_movement, sum. Reexport only qualified public types from their owning child; no calculations or duplicated type definitions; private implementation modules by default. |
| FC-112 | `src/compatibility/mod.rs` | Declare direct children: deprecated_exports, legacy_decimal, legacy_decimal_text, legacy_identifier, legacy_payload, legacy_rounding, legacy_timestamp. Reexport only qualified public types from their owning child; no calculations or duplicated type definitions; private implementation modules by default. |
| FC-113 | `src/cryptography/digest/mod.rs` | Declare direct children: algorithm, representation, validation. Reexport only qualified public types from their owning child; no calculations or duplicated type definitions; private implementation modules by default. |
| FC-114 | `src/cryptography/hashing/mod.rs` | Declare direct children: sha256, streaming, verification. Reexport only qualified public types from their owning child; no calculations or duplicated type definitions; private implementation modules by default. |
| FC-115 | `src/cryptography/mod.rs` | Declare direct children: digest, hashing. Reexport only qualified public types from their owning child; no calculations or duplicated type definitions; private implementation modules by default. |
| FC-116 | `src/encoding/binary/mod.rs` | Declare direct children: base64, hexadecimal. Reexport only qualified public types from their owning child; no calculations or duplicated type definitions; private implementation modules by default. |
| FC-117 | `src/encoding/canonical/mod.rs` | Declare direct children: decimal, integer, ordering, text. Reexport only qualified public types from their owning child; no calculations or duplicated type definitions; private implementation modules by default. |
| FC-118 | `src/encoding/mod.rs` | Declare direct children: binary, canonical, structured. Reexport only qualified public types from their owning child; no calculations or duplicated type definitions; private implementation modules by default. |
| FC-119 | `src/encoding/structured/mod.rs` | Declare direct children: extraction, presence, validation. Reexport only qualified public types from their owning child; no calculations or duplicated type definitions; private implementation modules by default. |
| FC-120 | `src/errors/mod.rs` | Declare direct children: arithmetic, compatibility, conversion, representation, resource, temporal, validation. Reexport only qualified public types from their owning child; no calculations or duplicated type definitions; private implementation modules by default. |
| FC-121 | `src/foundation/mod.rs` | Declare direct children: capabilities, invariants, semantics, types. Reexport only qualified public types from their owning child; no calculations or duplicated type definitions; private implementation modules by default. |
| FC-122 | `src/monetary/allocation/mod.rs` | Declare direct children: proportional, reconciliation, remainder, weighted. Reexport only qualified public types from their owning child; no calculations or duplicated type definitions; private implementation modules by default. |
| FC-123 | `src/monetary/arithmetic/mod.rs` | Declare direct children: addition, comparison, division, multiplication, subtraction. Reexport only qualified public types from their owning child; no calculations or duplicated type definitions; private implementation modules by default. |
| FC-124 | `src/monetary/conversion/mod.rs` | Declare direct children: exact, loss_detection, quantized. Reexport only qualified public types from their owning child; no calculations or duplicated type definitions; private implementation modules by default. |
| FC-125 | `src/monetary/mod.rs` | Declare direct children: allocation, arithmetic, conversion, representation, validation. Reexport only qualified public types from their owning child; no calculations or duplicated type definitions; private implementation modules by default. |
| FC-126 | `src/monetary/representation/mod.rs` | Declare direct children: amount, currency_amount, signed_amount. Reexport only qualified public types from their owning child; no calculations or duplicated type definitions; private implementation modules by default. |
| FC-127 | `src/monetary/validation/mod.rs` | Declare direct children: amount, currency_compatibility, scale. Reexport only qualified public types from their owning child; no calculations or duplicated type definitions; private implementation modules by default. |
| FC-128 | `src/numeric/approximation/mod.rs` | Declare direct children: error_bounds, finite, interpolation, solvers, tolerance, transcendental. Reexport only qualified public types from their owning child; no calculations or duplicated type definitions; private implementation modules by default. |
| FC-129 | `src/numeric/decimal/mod.rs` | Declare direct children: arithmetic, canonical, comparison, parsing, representation. Reexport only qualified public types from their owning child; no calculations or duplicated type definitions; private implementation modules by default. |
| FC-130 | `src/numeric/fractions/mod.rs` | Declare direct children: percentage, ratio, rational. Reexport only qualified public types from their owning child; no calculations or duplicated type definitions; private implementation modules by default. |
| FC-131 | `src/numeric/integer/mod.rs` | Declare direct children: checked, conversion. Reexport only qualified public types from their owning child; no calculations or duplicated type definitions; private implementation modules by default. |
| FC-132 | `src/numeric/mod.rs` | Declare direct children: approximation, decimal, fractions, integer, precision, rounding. Reexport only qualified public types from their owning child; no calculations or duplicated type definitions; private implementation modules by default. |
| FC-133 | `src/numeric/precision/mod.rs` | Declare direct children: context, exactness, representability, scale. Reexport only qualified public types from their owning child; no calculations or duplicated type definitions; private implementation modules by default. |
| FC-134 | `src/numeric/rounding/mod.rs` | Declare direct children: modes, quantization, residual. Reexport only qualified public types from their owning child; no calculations or duplicated type definitions; private implementation modules by default. |
| FC-135 | `src/primitives/identifiers/mod.rs` | Declare direct children: generation, namespace, parsing, representation, validation. Reexport only qualified public types from their owning child; no calculations or duplicated type definitions; private implementation modules by default. |
| FC-136 | `src/primitives/mod.rs` | Declare direct children: identifiers, ranges, sequences, values, versions. Reexport only qualified public types from their owning child; no calculations or duplicated type definitions; private implementation modules by default. |
| FC-137 | `src/primitives/ranges/mod.rs` | Declare direct children: bounds, intervals. Reexport only qualified public types from their owning child; no calculations or duplicated type definitions; private implementation modules by default. |
| FC-138 | `src/primitives/sequences/mod.rs` | Declare direct children: exhaustion, progression, representation. Reexport only qualified public types from their owning child; no calculations or duplicated type definitions; private implementation modules by default. |
| FC-139 | `src/primitives/values/mod.rs` | Declare direct children: comparison, presence, typed_value. Reexport only qualified public types from their owning child; no calculations or duplicated type definitions; private implementation modules by default. |
| FC-140 | `src/primitives/versions/mod.rs` | Declare direct children: comparison, progression, representation. Reexport only qualified public types from their owning child; no calculations or duplicated type definitions; private implementation modules by default. |
| FC-141 | `src/temporal/clocks/mod.rs` | Declare direct children: contract, supplied, system. Reexport only qualified public types from their owning child; no calculations or duplicated type definitions; private implementation modules by default. |
| FC-142 | `src/temporal/mod.rs` | Declare direct children: civil_date, clocks, duration, instant, interval, offset, parsing. Reexport only qualified public types from their owning child; no calculations or duplicated type definitions; private implementation modules by default. |
| FC-143 | `src/validation/mod.rs` | Declare direct children: numeric, presence, range, resource_budget, text. Reexport only qualified public types from their owning child; no calculations or duplicated type definitions; private implementation modules by default. |
| FC-144 | `src/clock.rs` | Preserve existing clock exports pending migration; delegate to qualified Clock (FC-081); distinguish clock failure from epoch. |
| FC-145 | `src/currencies.rs` | Preserve currency helpers as adapters to specialist currency registry; unknown code must not silently acquire denomination. |
| FC-146 | `src/iso_currencies.rs` | Retain ISO catalogue compatibility view; provenance and edition owned by Currency; no second registry. |
| FC-147 | `src/dates.rs` | Legacy date functions delegate to validated temporal/calendar primitives; reject impossible dates and invalid offsets. |
| FC-148 | `src/document_money.rs` | Retain document-money adapter; exact lexical decoding and presence semantics; positive rates; no new FX engine. |
| FC-149 | `src/fx.rs` | Legacy FX facade delegates to qualified currency and market-data providers; Accounting owns rate selection policy. |
| FC-150 | `src/hash.rs` | Legacy digest facade delegates to FC-084–089; preserve historical digest bytes; no Ledger Core chain logic. |
| FC-151 | `src/ids.rs` | Retain service_id compatibility export; qualify namespace and entropy before authoritative use; no distributed uniqueness claim. |
| FC-152 | `src/ledger.rs` | Legacy projection only; migrate exact amounts and explicit movement semantics; never authoritative ledger replay. |
| FC-153 | `src/money.rs` | Preserve Money and MoneyError identity at crate root; one implementation; migrate checked division and allocation under qualified contracts. |
| FC-154 | `src/normal.rs` | Route normal distribution functions to Statistics, option pricing to Valuation, payload extraction to encoding; preserve qualified aliases. |
| FC-155 | `src/numbers.rs` | Legacy float presentation only; route exact rounding to FC-016 and locale presentation to Internationalisation. |
| FC-156 | `src/lib.rs` | Keep forbid(unsafe_code), twelve legacy module paths and Money/MoneyError/service_id exports until consumer migration; no new business policy or secret lookup in Common. |

Acceptance: compile old import paths against migration fixtures; check public type identity, no duplicate algorithms, no reverse dependencies, feature combinations, exact historical replay, explicit loss and error propagation. Proposed signatures and assembly are not compiled. No source changes or dependency admissions. Detailed pass 156/487, including assembly contracts rather than artificial function signatures.


## Batch 127 — Reference foundation interfaces

FC-157–207 individually specified in `assurance/REFERENCE-FOUNDATION-SIGNATURE-RECONCILIATION.md`: 51 contracts, cumulative detailed pass 207/487. Fresh currency source evidence; remaining evidence inherited. Proposed signatures and assembly boundaries require compilation and dependency qualification; no status promotion.


## Batch 128 — specialist signature pass
FC-208–267: 60 individual proposals (29 functions, 31 assembly), cumulative 267/487. See `common/rust/crates/common/assurance/CLASSIFICATION-STANDARDS-LOCALE-COMMODITIES-SIGNATURE-RECONCILIATION.md`. Fresh numbers.rs evidence confirms legacy float and fixed two-place presentation; no authoritative use. All bindings and compilation pending; baseline 573 provisional edges and 187 incomplete contracts unchanged.


## Batch 129 — specialist signatures
FC-268–308: 41 contracts (23 functions, 18 assembly); cumulative 308/487. See `common/rust/crates/common/assurance/INSTRUMENT-CONTRACT-EVENT-SIGNATURE-RECONCILIATION.md`. Fresh ledger.rs evidence confirms lossy parsing and silent defaults. No new edges or readiness promotion; type binding and compilation pending.


## Batch 130 — specialist signatures
FC-309–362: 54 contracts (26 functions, 28 assembly); cumulative 362/487. See `common/rust/crates/common/assurance/FINANCIAL-STATISTICAL-ACTUARIAL-SIGNATURE-RECONCILIATION.md`. Prior-turn normal.rs evidence confirms tail cancellation risk and unchecked model inputs. No new edges or readiness promotion; type binding and compilation pending.


## Batch 131 — specialist signatures
FC-363–400: 38 contracts (20 functions, 18 assembly); cumulative 400/487. See `common/rust/crates/common/assurance/MARKET-VALUATION-SIGNATURE-RECONCILIATION.md`. Fresh fx.rs evidence confirms missing recorded cutoff and order-dependent ties. No new edges or readiness promotion; type binding and compilation pending.


## Batch 132 — supporting artifact qualification
FC-401–487 individually specified in `assurance/SUPPORTING-ARTIFACT-QUALIFICATION.md` (Common-relative). Cumulative detailed design coverage 487/487; no implementation or test execution. Fresh pinned Common manifest confirms three workspace dependencies. All seven readiness gates remain open; 573 provisional edges unchanged.


## Batch 133 — collective structural qualification
Detailed document path matches 487/487; baseline 573 edges, combined hypothetical 708 edges, blocked nodes 0. See assurance/COLLECTIVE-INTERFACE-DEPENDENCY-QUALIFICATION.md. No new edges or readiness promotion; semantic type binding and compilation remain open.


## Batch 134 — Numerical extension proposals

14 proposed paths individually specified in `assurance/NUMERICAL-EXTENSION-CONTRACT-QUALIFICATION.md` (11 function contracts, 3 assembly contracts). No canonical path collisions detected; no new IDs or edges admitted. Optimisation search-driver ownership remains open. Fresh root module evidence; no compilation or test execution. Canonical register remains 487.


## Batch 135 — Type binding inventory

246 extracted declaration rows, 359 distinct uppercase candidate tokens. All 487 canonical paths and 14 proposed paths reviewed by inventory; unparsed rows explicitly pending. See `assurance/COLLECTIVE-AUTHORITATIVE-TYPE-BINDING.md`. No semantic closure or compilation claimed.


## Batch 136 — Shared error propagation

Indexed 27 extracted error-family tokens with their referencing contracts and proposed ownership; see `assurance/SHARED-ERROR-PROPAGATION-QUALIFICATION.md`. Typed causes, explicit mathematical outcomes, resource exhaustion and compatibility mapping required. No semantic admission or compilation.


## Batch 137 — Precision and resource propagation

Indexed 15 candidate tokens from the lexical type inventory; proposed shared precision, enclosure, quantization and budget rules in `assurance/PRECISION-UNCERTAINTY-RESOURCE-PROPAGATION.md`. 18225 Python reference assertions passed; no Rust execution or readiness promotion.


## Batch 138 — Module visibility and exports

See `assurance/MODULE-VISIBILITY-EXPORT-QUALIFICATION.md` for all 487 file-level dispositions and fourteen pending extensions. Fresh root source verified; preserve legacy exports, selective facade reexports, private implementation defaults and validated construction. No compile or readiness promotion.


## Batch 139 — Candidate dependency admission review

All 135 additional pairs individually screened; see `assurance/CANDIDATE-DEPENDENCY-ADMISSION-REVIEW.md`. No admission pending exact symbol binding, semantic evidence and compilation. Baseline 573 edges unchanged.


## Batch 148 — Numerical type binding decisions

Sixteen binding groups and sixteen specialist consumption boundaries documented in `assurance/NUMERICAL-TYPE-BINDING-DECISIONS.md`. Fresh root export evidence. Scale proposed at FC-014; Enclosure preferred; Quantity and Probability assembly ownership blockers explicitly retained. No new IDs, edges, implementation or gate closure.


## Batch 150 — Shared error and resource contracts

Ten canonical anchors refined in `assurance/SHARED-ERROR-RESOURCE-CONTRACT-DECISIONS.md`; proposed single budget owner FC-102, checked reservations and joins, explicit cancellation and typed causes. Python integer model: 1771 conservation cases and 105 refusal predicate checks passed. No Rust or fresh source verification; no gate closure or new edges.


## Batch 173 — G3 binding routing

See `assurance/G3-COLLECTIVE-INTERFACE-BINDING-REGISTER.md`: all 312 original rows linked to unique individual assessment documents; canonical consumer and candidate provider paths checked. All remain open; no actual symbol or dependency admission.


## Batch 395 — collective interface route qualification

Archive-only verification: 487 distinct public contract IDs, 312 G3 rows, 126 specialist routes each matched uniquely to the full register by consumer and anchor. All assessment document paths exist; provider candidate IDs exist in the public register. Counts: {'provider candidate': 135, 'owner review': 67, 'external boundary': 1, 'design evidence': 58, 'verification artifact candidate': 51}. Specialist subset: 116 candidate providers, 10 owner reviews. All remain open. This is structural traceability, not symbol-level verification.

### Proposed disposition of the ten specialist ownership reviews

| Existing consumer | Candidate boundary (not an admitted edge) |
|---|---|
| FC-290 | FC-310 / FC-320 / FC-324 as applicable; instrument terms remain data; no calculation dependency merely to describe terms. |
| FC-177 | FC-016/017 quantisation and residual candidates; generic quantity allocation must not import Money semantics. Exact weighted allocation owner still needs qualification. |
| FC-382 | FC-310 present value; FC-311 curve interpolation only when method requires it. Valuation owns measurement assumptions. |
| FC-396 | FC-324 discounting where applicable; option model ownership stays Valuation. Generic numerical solver candidates remain unadmitted. |
| FC-400 | FC-320 sensitivity/derivatives candidate; valuation owns scenario interpretation. |
| FC-346 | FC-310/324 discounting candidates; actuarial owns contingent probabilities and payment timing. |
| FC-355 | FC-339 probability/weights candidate; life-table validation remains Actuarial. |
| FC-341 | FC-003 exact decimal comparison candidate; ranking and quantile semantics remain Statistics. |
| FC-343 | FC-330/331 distribution candidates only for explicitly selected sampling method; RNG reproducibility is distinct. |
| FC-344 | FC-330/331 distribution candidates only for interval method requiring them; uncertainty coverage semantics remain Statistics. |

These candidates are review directions only, not final signatures. Require exact leaf symbol, validated input/output type identity, precision and error semantics, feature predicate, caller budget propagation, visibility and positive/negative compiled evidence. Do not bind an assembly facade as an algorithm owner. No consumer-specific registration. Keep verification artifacts and design references separate from compile edges. No new FC IDs or graph edges. All seven implementation gates remain open; FZ-04 remains in progress.
