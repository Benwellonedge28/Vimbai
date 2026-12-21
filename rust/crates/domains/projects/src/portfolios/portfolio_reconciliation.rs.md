<!-- Membership paths versus fact totals; planned design only, no implementation claimed. -->

# Ownership

This file owns compare projected totals against original fact coverage.

# Does not own

This file does not own rewriting programme membership.

# Invariants

Same fact may have multiple approved paths; reconcile exact fact set, not row count.

# Integration

~~~text
Portfolio membership and accepted project facts
   ↓
Membership paths versus fact totals
   ↓
Portfolio review
~~~

# Scalability

Stream tuples by independent fact keys.

# Determinism

Pin exact reporting period.

# Resource safety

Duplicate path doesn't justify extra numerator.

# Errors

PortfolioEvidenceMismatch.

# Serialization

Store distinct paths and one original fact.

# Testing

**Proposed; NotRun.** Repeat fact through programme and direct link; total unchanged.
