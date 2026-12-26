# Dimensional algebra

Status: proposed normative design; not source verification or approved API. Governing Common ownership and exact numerical specifications apply.

A unit definition binds stable identity, dimension vector, semantic quantity kind, exact scale, optional affine offset, validity and provenance. Dimension vectors are finite maps of base dimension IDs to checked integer exponents; remove zero exponents and order by stable identity. Multiplication adds exponents, division subtracts them. Addition requires compatible dimension and kind. Dimensionless count, angle and ratio need not be semantically interchangeable.

For linear units with canonical scale s, conversion from A to B is x*sA/sB. For absolute affine values use canonical y=sA*x+oA and target (y-oB)/sB; differences omit offsets. Factors are nonzero exact rationals; physical restrictions on sign are explicit definition rules. Cross-dimension conversion requires contextual evidence, such as density with applicable conditions, validity and provenance. No implicit mass-volume equivalence. Approximate constants must carry explicit error bounds and may not masquerade as exact.

Allocation requires compatible quantities and nonnegative weights with positive total. Use shared exact arithmetic, deterministic tie ordering and explicit quantum if needed; shares plus residual conserve the original quantity. Units owns dimensional validation, not stock movement, monetary valuation or ledger commitment. Do not introduce a second numerical solver or Money representation.

Conformance: metre-centimetre round trip, area exponents, incompatible length/time addition, Celsius absolute and difference conversions, distinct gallon identities, missing density rejection, allocation conservation and checked exponent exhaustion. Historical unit editions must reproduce results offline; malformed or ambiguous definitions fail without defaulting.


## Batch 67 — Reference lifecycle reconciliation

Conversion definitions pin exact factors and edition; incompatible dimensions fail before conversion.

See `assurance/REFERENCE-DATA-LIFECYCLE-QUALIFICATION.md` under Common for RD-01–12 and release gates.


## Batch 105 — Currency and dimensional semantics

See `common/rust/crates/common/assurance/CURRENCY-DIMENSIONAL-SEMANTICS-CLOSURE.md`. FC-157–178 individually refined; exact conversion, edition identity, explicit quantum, contextual evidence and shared allocation required. Reference algebra checks passed; no Rust conformance or status promotion.
