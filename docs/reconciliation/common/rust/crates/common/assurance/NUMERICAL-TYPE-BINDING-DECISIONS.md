# Batch 148 — Numerical type binding decisions (proposed)

Fresh complete common/src/lib.rs at pinned commit a8b5ac33941a5a008718c45c6771f0d78de503d3, blob 73ad8040a697df04af553b24bb660f5b624d1a4a. Twelve legacy public modules and root Money, MoneyError, service_id exports; no numeric module declared. This is not evidence of absence elsewhere. Existing Money(BigDecimal) definition inherited from Batch 144. No compilation.

| Type | Canonical anchor and path | Proposed binding | Acceptance obligation |
|---|---|---|---|
| Money | FC-024 `src/monetary/representation/amount.rs` | Existing src/money.rs is sole definition; FC-024 facade, not new struct | Preserve root export and historical serialization; checked arithmetic delegates to numeric foundation |
| Decimal | FC-001 `src/numeric/decimal/representation.rs` | Exact decimal abstraction; reuse BigDecimal backend initially | No implicit Money conversion or second arithmetic backend |
| BigInt | FC-006 `src/numeric/integer/checked.rs` | Checked integer provider; backend selection pending | Checked scale and allocation; no fixed magnitude cap |
| Rational | FC-008 `src/numeric/fractions/rational.rs` | Reduced exact numerator/positive denominator | Reject zero denominator; canonical zero 0/1 |
| Scale | FC-014 `src/numeric/precision/scale.rs` | Validated scale; FC-001 consumes it | Separate signed decimal exponent from nonnegative currency quantum policy |
| PrecisionContext | FC-011 `src/numeric/precision/context.rs` | Explicit immutable precision and rounding policy | No implicit global defaults; separate mutable WorkBudget |
| Enclosure<T> | FC-018 `src/numeric/approximation/error_bounds.rs` | Single certified bounds abstraction; Bounded<T> compatibility alias only if equivalent | Reject reversed bounds; propagate outward rounding; no claim of exactness |
| Quantized<T> | FC-016 `src/numeric/rounding/quantization.rs` | Value and signed residual; FC-017 residual operations | Original = quantized + residual in same units |
| CurrencyId | FC-166 `src/currency/identity/registry.rs` | Registry-qualified identity | Unknown text cannot construct validated identity |
| CurrencyAmount | FC-025 `src/monetary/representation/currency_amount.rs` | Composition of Money and CurrencyId; FC-160–162 consume | Reject mixed currency arithmetic without explicit conversion |
| SignedAmount | FC-026 `src/monetary/representation/signed_amount.rs` | Alias/view of Money, not second arithmetic type | Preserve sign including zero normalization |
| Quantity | FC-178 `src/units/quantities/mod.rs` | Proposed quantities module owner; existing assembly contract requires amendment before definition | Compose scalar and unit identity; reject incompatible dimensions |
| Probability | FC-338 `src/statistics/probability/mod.rs` | Proposed probability module owner; assembly contract requires amendment before definition | Validate [0,1]; distinguish point probability from interval |
| ExchangeRate | FC-160 `src/currency/conversion/rates.rs` | Directional positive rate; FC-367 owns observation selection not rate arithmetic | Source/target identity, edition and direction explicit; no implicit inverse |
| ScalarFunction | FC-022 `src/numeric/approximation/solvers.rs` | Shared solver function trait candidate; differentiation consumes | Explicit domain and evaluation failure; no duplicate trait |
| BoundedVector / BoundedMatrix | FC-018 `src/numeric/approximation/error_bounds.rs` | Compose enclosure with proposed shape/matrix contracts; no new scalar bounds | Validate shape and preserve coordinate ordering |

## Specialist consumption boundaries

- Currency: Money, CurrencyId and positive directional rate.
- Units: Quantity and exact rational conversion.
- Calendar: Checked integer duration and rational day count.
- Jurisdiction: Validated identity and exact threshold.
- Classification: Validated identity; no numeric encoding of categories.
- Standards: Edition identity and exact threshold.
- Internationalisation: Decimal presentation only; no mutation of amount.
- Commodities: Quantity and contextual basis evidence.
- Contracts: CurrencyAmount and exact obligation terms.
- Financial instruments: Money and qualified payoff enclosures.
- Economic events: Exact quantities and occurrence identity.
- Financial mathematics: Decimal, Rational, PrecisionContext and Enclosure.
- Statistics: Probability, Decimal and Enclosure.
- Actuarial: Probability and Money with explicit uncertainty.
- Market data: Directional rates and observation provenance.
- Valuation: CurrencyAmount and measurement uncertainty.

## Admission and compatibility

These are proposed design choices, not compiled types. FC-178 and FC-338 are currently assembly paths; do not silently add definitions to them: qualify a direct-child owner or explicitly amend the contract before admission. Scale ownership is proposed at FC-014 rather than the earlier FC-001 candidate. Enclosure is preferred over Bounded; an alias is permissible only if invariants coincide. Preserve Money and MoneyError exports and existing backend until consumer qualification. CurrencyAmount belongs at FC-025 in monetary representation with CurrencyId from currency; avoid reverse dependency from currency identity to monetary composition. No new edges admitted. Verify exact arithmetic, type identity, Rust visibility, trait coherence, serialization, resource limits and all consumers before closure.
