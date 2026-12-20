<!-- Discount term-structure assumption; planned design only, no implementation claimed. -->

# Ownership

This file owns qualifying declared discount basis and its approved tenor coverage.

# Does not own

This file does not own creating yield estimates or invoking posting.

# Invariants

Each required cashflow tenor must independently qualify. Missing point stays unknown unless exact interpolation policy is approved.

# Integration

~~~text
Approved model and candidate term structure
   ↓
Discount term-structure assumption
   ↓
Discount evaluation precheck
~~~

# Scalability

Stream required flow dates/time fractions.

# Determinism

Pin curve, valuation time and interpolation approval.

# Resource safety

Reject missing data before claiming qualified total.

# Errors

TenorUncovered and InterpolationUnauthorized differ.

# Serialization

Store scope, assumption/curve edition and eligible tenor coverage.

# Testing

**Proposed; NotRun.** A missing tenor without explicit policy returns incomplete, never an invented discount rate.
