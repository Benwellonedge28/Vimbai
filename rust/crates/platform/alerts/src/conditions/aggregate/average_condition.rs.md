# Ownership

This file owns the unweighted arithmetic mean over eligible numeric samples. Proposed, not implemented. Target is listed at line 654 of the [pinned Alerts design](../../../ALERTS-DESIGN.md).

# Does not own

This file does not own the [shared eligibility rules](aggregate_evaluation.rs.md), alert admission or delivery.

# Invariants

Use exact sample sum divided by exact numeric count, with equal weights. Include verified zero. Unknown eligible values are unresolved; a complete window with no samples is undefined, not zero. Reject pre-aggregated or weighted inputs for this kind.

# Integration

~~~text
Qualified aggregate snapshot
   ↓
average condition
   ↓
Like-unit comparator and occurrence owner
~~~

# Scalability

Maintain sum and count over bounded iteration. An incomplete scan cannot produce a threshold result.

# Determinism

Compare exact numerator/positive denominator against the threshold through qualified exact numeric interfaces; presentation rounding has no effect on the verdict.

# Resource safety

Check denominators and units and retain provenance. Never guess a denominator or switch to binary floating point.

# Errors

NoSamples, ValueUnknown, IncompatibleUnit, NonSampleMetric, BudgetExceeded.

# Serialization

Exact sample_sum, sample_count, declared unit, and optional display value.

# Testing

**NotRun.** Samples 0, 1, 1 have exact mean 2/3, strictly above 0.66. The result must not drop the zero observation or rely on displayed rounding. An empty complete window is undefined.
