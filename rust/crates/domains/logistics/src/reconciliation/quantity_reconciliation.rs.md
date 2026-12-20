<!-- Disjoint quantity evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns reconcile dispatched, custody and inspected counts.

# Does not own

This file does not own posting or changing owner quantities.

# Invariants

10 dispatched, 8 received, 7 accepted yields 2 unconfirmed custody and 1 held, not 3 of either class.

# Integration

~~~text
Carrier, warehouse and acceptance evidence
   ↓
Disjoint quantity evidence
   ↓
Variance review
~~~

# Scalability

Compare disjoint ordered slices with scoped pages.

# Determinism

Freeze cross-owner cut and unit map.

# Resource safety

Do not net conflicting scopes or classes.

# Errors

QuantityScopeMismatch, CoverageGap.

# Serialization

Retain full measures and typed residuals.

# Testing

**Proposed; NotRun.** Assert 10/8/7 produces two distinct residuals.
