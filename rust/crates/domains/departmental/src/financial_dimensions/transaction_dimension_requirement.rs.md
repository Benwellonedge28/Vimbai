<!-- Dimension proof prerequisite; planned design only, no implementation claimed. -->

# Ownership

This file owns require valid exact scope for new financial proposal.

# Does not own

This file does not own posting or supplying guessed dimension.

# Invariants

New request blocks on unknown mapping while historic journal untouched.

# Integration

~~~text
Transaction scope and approved dimension proof
   ↓
Dimension proof prerequisite
   ↓
Financial request validation
~~~

# Scalability

Check scoped proof slots in bounded set.

# Determinism

Use effective date and original department identity.

# Resource safety

No current alias-based default dimension.

# Errors

DimensionEvidenceMissing.

# Serialization

Persist named missing proof independently of financial data.

# Testing

**Proposed; NotRun.** No recent mapping plus renamed department yields blocked request.
