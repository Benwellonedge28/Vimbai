<!-- Qualify discounts; planned design only, no implementation claimed. -->

# Ownership

This file owns Track discount provenance and allocated basis without double counting.

# Does not own

This file does not own Commercial issuer or settlement authority.

# Invariants

No inferred discount from unrelated-currency price residual

# Integration

~~~text
Approved pricing evidence
   ↓
Qualify discounts
   ↓
Purchase reconciliation
~~~

# Scalability

Compare line-based discount refs within bounded group

# Determinism

Pin pricing and discount policy revisions

# Resource safety

Avoid disclosing private prices outside authorized scope

# Errors

Missing discount approval leaves unqualified

# Serialization

Exact discount and source revision

# Testing

**Proposed; NotRun.** Repeat authorized component and ensure once-only basis
