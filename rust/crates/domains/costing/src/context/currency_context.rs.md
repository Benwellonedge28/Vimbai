<!-- Native cost valuation context; planned design only, no implementation claimed. -->

# Ownership

This file owns exact original currency basket and optional presentation basis.

# Does not own

This file does not own FX quote creation or posting.

# Invariants

Consolidate only with same-cut approved orientation and currency pair; preserve exact original amounts

# Integration

~~~text
Approved quote owner and native cost legs
   ↓
Native cost valuation context
   ↓
Cost reporting
~~~

# Scalability

page native legs against a single cut

# Determinism

pin pair, quote revision, cutoff and rounding

# Resource safety

reject implicit parity and nonpositive quote

# Errors

QuoteMissing, PairMismatch

# Serialization

native legs plus typed valuation with quote reference

# Testing

**Proposed; NotRun.** USD100 plus EUR100 remains a basket; approved 1.20 yields USD220 presentation only.
