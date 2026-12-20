<!-- Represent verified draw separately from capacity; planned design only, no implementation claimed. -->

# Ownership

This file owns Financing scenario inputs.

# Does not own

This file does not own Approving credit or moving funds.

# Invariants

An approved limit and observed draw are different facts.

# Integration

~~~text
Lender observation
   ↓
Represent verified draw separately from capacity
   ↓
Cash models
~~~

# Scalability

Page by instrument.

# Determinism

Pin observation cut.

# Resource safety

No infer new draw.

# Errors

SourceUnverified.

# Serialization

Limit draw and eligibility references.

# Testing

**Proposed; NotRun.** 1000 limit, 200 draw, 800 not cash.
