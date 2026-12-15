# Remaining Common specialist authority — batch 010

Pinned repository commit: `2d52888d0b9532e0b9586e251aad44dc9bfca575`. Evidence: characters 1–1800 of each design below; no Rust source read. These are target design boundaries, not verified APIs.

## actuarial

Source: `rust/crates/common/actuarial/ACTUARIAL-DESIGN.md`; blob `123943ac36d3c75931b5ebe23c74d00effa22137`.

- Upstream authority: Actuarial models.
- Accounting boundary: Recognise obligations using authorised model outputs; preserve assumptions and uncertainty.
- Acceptance: Pension or insurance measurement with missing assumptions must remain unresolved.
- Status: preliminary design evidence; full contract review and API availability pending. No fallback implementation authorised.

## valuation

Source: `rust/crates/common/valuation/VALUATION-DESIGN.md`; blob `3b1e0352940bf0e44552fb998ffdd1cf564eca36`.

- Upstream authority: Economic valuation.
- Accounting boundary: Select accounting measurement basis and consume valuation evidence.
- Acceptance: Different policy bases must not overwrite historical valuations.
- Status: preliminary design evidence; full contract review and API availability pending. No fallback implementation authorised.

## contracts

Source: `rust/crates/common/contracts/CONTRACTS-DESIGN.md`; blob `295e61934bf3f6b7f895f89fda4acac56a06d970`.

- Upstream authority: Contract rights and obligations.
- Accounting boundary: Recognise performance and obligations from versioned contract and event references.
- Acceptance: Contract modification retains original evidence.
- Status: preliminary design evidence; full contract review and API availability pending. No fallback implementation authorised.

## financial_instruments

Source: `rust/crates/common/financial_instruments/FINANCIAL-INSTRUMENTS.md`; blob `e72ed406ace20b4fbe4012841a8c694b2fe944f4`.

- Upstream authority: Instrument identity and characteristics.
- Accounting boundary: Determine accounting classification and treatment without redefining instrument types.
- Acceptance: Unknown instrument is explicit unresolved treatment.
- Status: preliminary design evidence; full contract review and API availability pending. No fallback implementation authorised.

## units

Source: `rust/crates/common/units/UNITS-DESIGN.md`; blob `9d90742eb0d3b764136a062c43311490ec6462e2`.

- Upstream authority: Quantity and unit conversion.
- Accounting boundary: Use authoritative quantities and dimensions in treatments.
- Acceptance: Incompatible units are rejected.
- Status: preliminary design evidence; full contract review and API availability pending. No fallback implementation authorised.

## market_data

Source: `rust/crates/common/market_data/MARKET-DATA-DESIGN.md`; blob `bae53cddb130fea9e866167b79fc828ba6ac73ac`.

- Upstream authority: Market observations and provenance.
- Accounting boundary: Select observations under policy and retain source/time evidence.
- Acceptance: Missing or stale observations do not silently become zero.
- Status: preliminary design evidence; full contract review and API availability pending. No fallback implementation authorised.

## jurisdiction

Source: `rust/crates/common/jurisdiction/JURISDICTION-DESIGN.md`; blob `0d6c56d878649ac717061b1866a3c49567cf1ccf`.

- Upstream authority: Jurisdiction identity and relationships.
- Accounting boundary: Use applicable jurisdiction references and regulatory requirements.
- Acceptance: Historical jurisdiction versions remain reproducible.
- Status: preliminary design evidence; full contract review and API availability pending. No fallback implementation authorised.

## statistics

Source: `rust/crates/common/statistics/STATISTICS-DESIGN.md`; blob `d6f6ec08794d816bc2df50b6aaa7f3f7174bb1b3`.

- Upstream authority: Statistical mathematics.
- Accounting boundary: Apply approved estimates and uncertainty evidence without implementing statistical models.
- Acceptance: Identical model inputs and versions reproduce results under declared conditions.
- Status: preliminary design evidence; full contract review and API availability pending. No fallback implementation authorised.

## commodities

Source: `rust/crates/common/commodities/COMMODITIES-DESIGN.md`; blob `bac9922ef3e7a2ba951c4ace305a9728e8c6d32f`.

- Upstream authority: Commodity reference definitions.
- Accounting boundary: Recognise commodity transactions using authoritative identities and valuations.
- Acceptance: New commodity does not require consumer dispatch changes.
- Status: preliminary design evidence; full contract review and API availability pending. No fallback implementation authorised.

## internationalisation

Source: `rust/crates/common/internationalisation/INTERNATIONALISATION-DESIGN.md`; blob `027a0a043adc0c03874e80f8c0e63d54b5bc2bbc`.

- Upstream authority: Language and regional conventions.
- Accounting boundary: Keep canonical accounting semantics independent of display locale.
- Acceptance: Locale change cannot alter amount, identity or posting state.
- Status: preliminary design evidence; full contract review and API availability pending. No fallback implementation authorised.
