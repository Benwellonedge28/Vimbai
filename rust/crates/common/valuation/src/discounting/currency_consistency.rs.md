<!-- Valuation unit and currency compatibility; planned design only, no implementation claimed. -->

# Ownership

This file owns matching qualified measurement and discount inputs to their declared denominations.

# Does not own

This file does not own FX quote production or commodity unit conversion.

# Invariants

Measurement unit and currency must be independently compatible; display normalization is not a conversion. Delegate any explicit conversion to its owner before qualification.

# Integration

~~~text
Qualified flows and market references
   ↓
Valuation unit and currency compatibility
   ↓
Valuation measurement
~~~

# Scalability

Check each entry independently and retain scoped rejection evidence.

# Determinism

Use pinned unit and currency editions, not display symbols.

# Resource safety

Keep prior qualified measurement untouched upon rejected carryover.

# Errors

UnitMismatch and MissingConversionBasis are distinct.

# Serialization

Record both input denominations and owner conversion reference, if applied.

# Testing

**Proposed; NotRun.** Reject valuation carryover when stock is tagged by lot and the quote is per kilogram with no approved relation.
