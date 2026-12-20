<!-- Exact single crosswalk weight; planned design only, no implementation claimed. -->

# Ownership

This file owns a supplied exact rational weight or tagged absence per mapping leg.

# Does not own

This file does not own weight-set completeness or financial allocation.

# Invariants

Missing is distinct from zero; check the exact supported weight interval and denominator.

# Integration

~~~text
Versioned mapping leg
   ↓
Exact single crosswalk weight
   ↓
Weight-set qualification
~~~

# Scalability

Stream independent legs.

# Determinism

Canonicalize equivalent rational inputs.

# Resource safety

Checked exact denominator and resource budget.

# Errors

Missing, OutOfRange and InvalidDenominator differ.

# Serialization

Store rational numerator/denominator or absent tag.

# Testing

**Proposed; NotRun.** Two missing leg weights never become numeric zero or enable rollup.
