# Units original recovery 04 — B264

Source: rust/crates/common/units/UNITS-DESIGN.md, commit 20489782b237c1f0b01303cb5a7a3be3f03eb7d7, blob 9d90742eb0d3b764136a062c43311490ec6462e2. Inspected characters 39001–54000 of 98095; next 54001. Semantic digest, not verbatim recovery.

## Recovered contracts
- Standards: BIPM SI, ISO 80000, IEC 80000, UCUM, UNECE Rec20/21, QUDT, OM, OIML, JCGM VIM/GUM, CLDR, IEC binary prefixes and national metrology. Preserve editions, licensing, provenance and effective dates; map external identifiers to one canonical definition.
- UnitId, UnitDefinitionId, DimensionId, QuantityKindId, MeasurementSystemId, ConversionRuleId and RegistrySnapshotId are distinct. Extensible namespaces; gal ambiguous absent context.
- Candidate UnitDefinition fields: unit_id, definition_id, names, symbols, aliases, dimension, quantity_kind, systems, identifiers, reference_unit, conversion, precision, prefix_policy, jurisdictions, effective_period, status, provenance, extensions. No balances, prices, ownership or accounting data.
- Candidate Quantity fields: value, unit definition revision, kind, optional precision and uncertainty. Exact integer/decimal/rational, symbolic factors where supported, explicit approximation and intervals. Discrete, continuous, fractional, signed, nonnegative, measured, estimated, nominal, range, uncertain and derived representations. Consumer determines operational admissibility.
- Seven SI basis dimensions, validated rational exponents. Physical dimension equality insufficient: energy/torque, hertz/becquerel, shares/cattle, concentration/profit margin, radians/generic ratios. Shared numerical primitives; no six-decimal measurement limit.
- Linear, affine, nonlinear and contextual conversion. Absolute temperature differs from interval. Nonlinear domains, reference values, inverse and approximation policy explicit. Context includes density/conditions, package contents, work duration, calendar period, gas conditions, instrument lot and energy content. Missing or ambiguous context rejected.
- Exact paths agree; contradictory cycles rejected; deterministic resolution; approximate path policy explicit. Compound units dynamically constructed. Monetary numerator remains Money/Currency, denominator Units.
- Packaging fixed/variable/nested/mixed, actual specifications supplied externally. Barrel may be standard volume, container or historical measure. Gross = net + tare for compatible quantities; no warehouse stock ownership. Agricultural section begins but is incomplete in this segment.

## Proposed reconciliation checks (not executed)
5 kg + 500 g = 5.5 kg; kg + L rejected without contextual conversion; 5 m × 3 m = 15 m²; inch = 127/5000 m; absolute 10 Celsius = 283.15 K, interval 10 Celsius = 10 K. Exact graph path equivalence. No silent density default. No universal bag size. No consumer-specific branches. Final signatures, package placement and precedence pending; no new FC contracts or dependency edges; all seven gates open. Accounting and Ledger Core unchanged.
