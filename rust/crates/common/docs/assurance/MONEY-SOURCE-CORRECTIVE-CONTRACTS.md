# Batch 144 — Fresh Money source audit and corrective implementation contracts

Complete `rust/crates/common/src/money.rs` fetched at pinned commit `a8b5ac33941a5a008718c45c6771f0d78de503d3`, blob `b16044469561c837cd6dde8ab67bf3f6600dca05`. Source inspection only; no Rust execution. Existing `Money(BigDecimal)` remains authoritative. Preserve public identity and historical serialization; do not introduce Money V2. This audit refines existing findings without renumbering or admitting dependencies.

## Individual corrective contracts

### allocate

Canonical references: FC-035 `src/monetary/allocation/proportional.rs`, FC-036 `src/monetary/allocation/weighted.rs`, FC-037 `src/monetary/allocation/remainder.rs`, FC-038 `src/monetary/allocation/reconciliation.rs`.

Observed: Rounded shares can exceed target; negative residual decreases forever.

Required correction: Use absolute integer target, exact rational quotas, floor and bounded largest remainder; restore sign.

Acceptance (proposed): 2 minor units / three equal weights -> [1,1,0]; -2 -> [-1,-1,0].

### split_evenly

Canonical references: FC-035 `src/monetary/allocation/proportional.rs`, FC-037 `src/monetary/allocation/remainder.rs`, FC-038 `src/monetary/allocation/reconciliation.rs`.

Observed: 3 units / 2 rounds base to 2, spare -1; loop adds twice, yielding 6.

Required correction: Use integer quotient and remainder; explicit all-zero policy.

Acceptance (proposed): 3 / 2 -> [2,1] when even policy selected.

### from_json

Canonical references: FC-032 `src/monetary/conversion/exact.rs`, FC-033 `src/monetary/conversion/loss_detection.rs`, FC-039 `src/monetary/validation/amount.rs`.

Observed: Number as_f64 fallback zero; null zero.

Required correction: Strict decimal strings or preserved numeric lexemes; reject null for required amount.

Acceptance (proposed): 9007199254740993 must remain exact or be rejected.

### amount_of

Canonical references: FC-032 `src/monetary/conversion/exact.rs`, FC-039 `src/monetary/validation/amount.rs`.

Observed: Missing/null zero and numeric f64 bridge.

Required correction: Distinguish missing/null/invalid/zero; optionality belongs to schema.

Acceptance (proposed): None, null, malformed, zero distinct.

### over; ratio_pct; Div

Canonical references: FC-031 `src/monetary/arithmetic/division.rs`, FC-009 `src/numeric/fractions/ratio.rs`, FC-010 `src/numeric/fractions/percentage.rs`, FC-011 `src/numeric/precision/context.rs`.

Observed: Zero guards return zero; Div delegates unchecked; over rounds to 34 decimal places.

Required correction: Checked division with explicit precision or exact rational result; legacy callers migrate before retirement.

Acceptance (proposed): 5/0 and 0/0 typed errors; 1/3 exact rational or qualified approximation.

### round; to_fixed; pow10

Canonical references: FC-014 `src/numeric/precision/scale.rs`, FC-015 `src/numeric/rounding/modes.rs`, FC-016 `src/numeric/rounding/quantization.rs`, FC-017 `src/numeric/rounding/residual.rs`, FC-041 `src/monetary/validation/scale.rs`.

Observed: Negative scale clamped; unchecked formatting and linear scale loop.

Required correction: Explicit scale policy; checked conversions and caller budget before allocation.

Acceptance (proposed): Negative scale rejected or explicitly supported; exhaustion typed.

### MoneyError; parse

Canonical references: FC-002 `src/numeric/decimal/parsing.rs`, FC-024 `src/monetary/representation/amount.rs`, FC-039 `src/monetary/validation/amount.rs`.

Observed: String error includes raw input.

Required correction: Typed cause with sanitized diagnostic; preserve legacy adapter.

Acceptance (proposed): Malformed input error without raw sensitive payload in default display.

### Deserialize; Serialize

Canonical references: FC-005 `src/numeric/decimal/canonical.rs`, FC-032 `src/monetary/conversion/exact.rs`, FC-033 `src/monetary/conversion/loss_detection.rs`.

Observed: Numeric deserialization uses Number.to_string unlike from_json; strings serialized via Display.

Required correction: Unify strict decoding; preserve historical encoding until versioned canonical format qualified.

Acceptance (proposed): Exact large integer across supported paths; historical bytes unchanged.

### to_f64_lossy; from_f64_shortest

Canonical references: FC-019 `src/numeric/approximation/finite.rs`, FC-032 `src/monetary/conversion/exact.rs`, FC-033 `src/monetary/conversion/loss_detection.rs`.

Observed: Lossy bridge can return nonfinite; shortest float cannot restore original lexeme.

Required correction: Explicit approximate boundary and checked finite conversion; prohibit authoritative use.

Acceptance (proposed): 1e400 returns typed out-of-range in checked bridge.

### plus; minus; times; pow; sum

Canonical references: FC-024 `src/monetary/representation/amount.rs`, FC-027 `src/monetary/arithmetic/addition.rs`, FC-028 `src/monetary/arithmetic/subtraction.rs`, FC-030 `src/monetary/arithmetic/multiplication.rs`.

Observed: BigDecimal operations preserve decimal arithmetic subject to representation/resources; pow has no budget.

Required correction: Preserve Money identity; qualify checked scale and budget for expensive operations.

Acceptance (proposed): Large exact sum; exponent work exhaustion without partial result.

### allocate input policy

Canonical references: FC-035 `src/monetary/allocation/proportional.rs`, FC-036 `src/monetary/allocation/weighted.rs`, FC-039 `src/monetary/validation/amount.rs`, FC-041 `src/monetary/validation/scale.rs`.

Observed: Empty weights return empty; negative weights clamped.

Required correction: Strict API rejects negative and empty nonzero targets; explicit legacy policy adapter.

Acceptance (proposed): Nonzero target with empty recipients rejected; negative weight rejected.

## Implementation boundary and order

1. Capture current fixtures and actual callers, including ledger commitment bytes and wire schemas. Add bounded regression harnesses; never run known nonterminating cases without timeout.
2. Implement exact allocation internally in existing Money authority; qualify signed conservation and deterministic tie policy. Existing positional tie policy is preserved for legacy adapters; stable recipient IDs require explicit new contract.
3. Add checked division and strict parsing interfaces with typed failures; do not silently change legacy infallible signatures. Migrate consumers before retiring compatibility wrappers. No duplicate Money type.
4. Qualify precision, resource and scale policies. Arbitrary precision is not infinite physical capacity; check representability and budget before expensive operations.
5. Verify Rust tests, independent oracle, serialization fixtures, consumer builds and historical replay. Do not promote G2 until evidence exists. Ledger Core owns postings, not Common. No source changes authorised here.

## Existing test gaps

Embedded tests cover positive allocation, selected all-zero splits, legacy negative-weight clamping, zero ratio fallback, string roundtrip and large values. They do not establish signed conservation for all inputs, negative residual termination, strict missingness, exact numeric lexeme parsing or resource exhaustion. Existing tests asserting legacy fallback must be retained as compatibility evidence, not adopted as normative strict semantics. The existing large allocation fixture should be executed under timeout before claiming it passes.
