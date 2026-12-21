<!-- Variance zero-denominator policy; planned design only, no implementation claimed. -->

# Ownership

This file owns explicit absolute sign convention and undefined relative status.

# Does not own

This file does not own verified actual provenance or postings.

# Invariants

Invalid or unknown basis never falls through to numeric zero; budget zero preserves absolute result while relative result is undefined.

# Integration

~~~text
Approved configuration
   ↓
Variance zero-denominator policy
   ↓
Budget variance report
~~~

# Scalability

Resolve one revision per page set.

# Determinism

Pin formula convention and edition before reviewing amounts.

# Resource safety

Check exact money and refuse cross-currency subtraction.

# Errors

MixedCurrency, UndefinedRelative.

# Serialization

Emit configuration ID and enum for relative result rather than magic 0.

# Testing

**Proposed; NotRun.** Budget USD0 vs USD15 verified actual gives USD15 and UndefinedRelative.
