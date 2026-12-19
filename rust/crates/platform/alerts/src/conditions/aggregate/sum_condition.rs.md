# Ownership

This file owns the signed exact total of additive measurements in one declared unit. Proposed, not implemented. Target is listed at line 653 of the [pinned Alerts design](../../../ALERTS-DESIGN.md).

# Does not own

This file does not own the [shared eligibility rules](aggregate_evaluation.rs.md), alert admission or delivery.

# Invariants

Sum eligible additive observations exactly. Require one declared dimension/unit and currency when applicable, with no implied conversion. Refuse unknown values and non-additive snapshots. A complete empty set yields zero only in a declared result unit.

# Integration

~~~text
Qualified aggregate snapshot
   ↓
sum condition
   ↓
Like-unit comparator and occurrence owner
~~~

# Scalability

Accumulate exact checked partials in bounded pages; incomplete partials cannot qualify a threshold.

# Determinism

Do not round internal values. Any conversion must already be qualified by the semantic owner and evidenced on the observations.

# Resource safety

Use exact checked arithmetic and bounded accumulator growth; never saturate or truncate silently.

# Errors

IncompatibleUnit, NonAdditiveMetric, ValueUnknown, CoverageUnknown, BudgetExceeded.

# Serialization

Exact sum_value, declared unit/currency, measurement kind and contributing count.

# Testing

**NotRun.** USD 10.25 plus USD -2.10 yields USD 8.15 exactly. Adding an EUR observation refuses evaluation; an explicit missing value does not become zero.
