<!-- Freeze report input associations; planned design only, no implementation claimed. -->

# Ownership

This file owns Reconstructible snapshot fingerprint.

# Does not own

This file does not own Fund movement, loan execution, external communications and journal mutation.

# Invariants

Totals matching with differing original associations fail.

# Integration

~~~text
Currency, fiscal year and original owner IDs
   ↓
Freeze report input associations
   ↓
Authorized advisory and evidence review consumers
~~~

# Scalability

Bound scope and time windows; page original facts with fixed cursor coverage.

# Determinism

Pin source revision, native denomination and the effective cut.

# Resource safety

Do not elevate partial or stale observations into qualified actions.

# Errors

ScopeMismatch, EvidenceIncomplete, OutcomeUnknown.

# Serialization

Retain exact source refs, separate proof state and version.

# Testing

**Proposed; NotRun.** Equal totals with different currency and fiscal-year associations fail qualification. Existing readers remain active until reviewed scoped mappings reconcile.
