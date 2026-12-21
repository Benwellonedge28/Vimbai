<!-- Calculate holdings fractions only on qualified denominator; planned design only, no implementation claimed. -->

# Ownership

This file owns exact rational holder fraction over frozen eligible float.

# Does not own

This file does not own ownership title or voting rights inference.

# Invariants

Numerator and denominator must share class, cut and quantity basis

# Integration

~~~text
Qualified holder position and class total
   ↓
Calculate holdings fractions only on qualified denominator
   ↓
Scoped report
~~~

# Scalability

Use compact numerator/denominator with resource budget

# Determinism

Canonical rational reduction and fixed cut

# Resource safety

No unverified denominator substitution

# Errors

DenominatorUnavailable or ZeroDenominator

# Serialization

Exact numerator, denominator and ClassCut

# Testing

**Proposed; NotRun.** Equal total with swapped holders cannot qualify each fraction's lineage.
