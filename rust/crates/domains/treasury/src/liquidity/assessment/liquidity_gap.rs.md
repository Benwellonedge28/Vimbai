<!-- Preserve currency-specific gaps; planned design only, no implementation claimed. -->

# Ownership

This file owns Per-currency advisory comparison.

# Does not own

This file does not own Conversion or hedging.

# Invariants

Translate only in explicitly qualified reporting view, with rate source and denomination.

# Integration

~~~text
Projected resources and needs
   ↓
Preserve currency-specific gaps
   ↓
Planning
~~~

# Scalability

Page dates and currency.

# Determinism

Pin rate edition.

# Resource safety

No silent 1 or netting.

# Errors

RateUnavailable.

# Serialization

Native legs and view basis.

# Testing

**Proposed; NotRun.** 100 USD plus 100 EUR with verified 1.20 gives view220 only.
