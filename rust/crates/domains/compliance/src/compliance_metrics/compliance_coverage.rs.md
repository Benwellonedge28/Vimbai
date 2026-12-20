<!-- Compliance dashboard coverage; planned design only, no implementation claimed. -->

# Ownership

This file owns classifying available qualified source evidence against expected controls.

# Does not own

This file does not own certifying regulatory acceptance or remedying controls.

# Invariants

Unloaded sources mean incomplete evaluation. Empty is not complete coverage or pass.

# Integration

~~~text
Scoped expected controls and source evidence
   ↓
Compliance dashboard coverage
   ↓
Compliance view
~~~

# Scalability

Aggregate exact counters by scoped control group.

# Determinism

Pin framework and evidence cutoffs.

# Resource safety

Hide protected identities in coverage summaries.

# Errors

SourceUnavailable, CoverageIncomplete and CompleteZero differ.

# Serialization

Store expected, evaluated and unresolved counts with source refs.

# Testing

**Proposed; NotRun.** Empty dashboard from missing source coverage remains incomplete.
