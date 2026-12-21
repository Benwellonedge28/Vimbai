<!-- Versioned quantile method selection; planned design only, no implementation claimed. -->

# Ownership

This file owns binding an explicitly requested supported quantile rule.

# Does not own

This file does not own selecting business thresholds or claiming exactness of sketches.

# Invariants

Bind endpoint behavior and interpolation method under a declared quantile edition. An approximate answer cannot inherit exact status.

# Integration

~~~text
Quantile request and registered method
   ↓
Versioned quantile method selection
   ↓
Descriptive quantile evaluator
~~~

# Scalability

Resolve bounded method metadata without scanning raw observations.

# Determinism

Freeze parameters and interpolation edition.

# Resource safety

Refuse unsupported quantile domain before reading protected data.

# Errors

UnsupportedMethod and InvalidProbability differ.

# Serialization

Serialize exact requested probability, method ref and result family.

# Testing

**Proposed; NotRun.** Known sample [1,3,5] with median-rank rule gives 3; invalid level is rejected.
