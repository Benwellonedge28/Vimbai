<!-- Approximation evidence for quantile sketches; planned design only, no implementation claimed. -->

# Ownership

This file owns qualifying a named quantile sketch compatibility and stated accuracy bounds.

# Does not own

This file does not own reporting exact quantiles or resolving source authority.

# Invariants

Sketch accuracy, merge compatibility and partition coverage are separate evidence. Unknown coverage invalidates full-sample claims.

# Integration

~~~text
Qualified typed partitions and named approximation configuration
   ↓
Approximation evidence for quantile sketches
   ↓
Approximate metric reader
~~~

# Scalability

Bound memory by explicit accuracy/configuration budget.

# Determinism

Pin algorithm edition, partition identity and merge order where required.

# Resource safety

Do not read unqualified partitions or fabricate accuracy on pressure.

# Errors

SketchIncompatible, CoverageIncomplete and BudgetExceeded differ.

# Serialization

Store approximation family, stated accuracy, source coverage and estimate.

# Testing

**Proposed; NotRun.** Replay P1 does not alter coverage or result; incompatible sketch or gap cannot claim complete qualification.
