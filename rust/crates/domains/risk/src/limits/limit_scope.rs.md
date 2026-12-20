<!-- Book-specific risk limit scope; planned design only, no implementation claimed. -->

# Ownership

This file owns qualifying one threshold by scope, measure and owner approval.

# Does not own

This file does not own issuing approvals or imposing end-user penalties.

# Invariants

Equal exposure in two Books cannot use the other Book’s threshold, exception or authority reference.

# Integration

~~~text
Scoped exposure and approved limits
   ↓
Book-specific risk limit scope
   ↓
Risk limit evaluator
~~~

# Scalability

Index by Book, measure and policy revision.

# Determinism

Freeze effective date and limit edition.

# Resource safety

Do not disclose unqualified thresholds to other Books.

# Errors

LimitMissing and ScopeMismatch do not become under-limit.

# Serialization

Store scope, limit and evidence refs separately from exposure.

# Testing

**Proposed; NotRun.** Same exposure with different limits gives qualified results under respective Books only.
