<!-- Pair-qualified correlation matrix; planned design only, no implementation claimed. -->

# Ownership

This file owns projecting pairwise dependence and separate coverage for each cell.

# Does not own

This file does not own certifying causation or filling missing paired values.

# Invariants

A cell requires actual scoped pairs and declared pairing method. One unavailable counterpart changes coverage, and no cell can claim causal evidence.

# Integration

~~~text
Qualified paired observations and pinned method
   ↓
Pair-qualified correlation matrix
   ↓
Statistical evidence view
~~~

# Scalability

Page cells without imposing variable-count cap.

# Determinism

Pin stable keys, tie method and cutoff per cell.

# Resource safety

Do not expose raw restricted observations in coverage proof.

# Errors

TooFewPairs, ZeroSpread and MissingCoverage differ.

# Serialization

Store pair refs, eligible denominator, method and typed uncertainty.

# Testing

**Proposed; NotRun.** With three complete pairs out of four keep coverage 3/4 and do not claim a causal effect.
