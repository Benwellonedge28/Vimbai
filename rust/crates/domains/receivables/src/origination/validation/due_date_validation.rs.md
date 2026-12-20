<!-- Classify actual due-date proof by cutoff; planned design only, no implementation claimed. -->

# Ownership

This file owns Valid/undated/unqualified result.

# Does not own

This file does not own Credentials or external network operations, funds execution, and journal mutation.

# Invariants

Missing date cannot silently become no overdue balance.

# Integration

~~~text
Original date record and policy
   ↓
Classify actual due-date proof by cutoff
   ↓
Authorized administrative and historical consumers
~~~

# Scalability

Page protected records under stable owner scope and cursor.

# Determinism

Pin original stable ids, native quantity or currency and policy/version cuts.

# Resource safety

No action or scope expansion inferred from changed or incomplete evidence.

# Errors

ScopeDenied, EvidenceIncomplete, OutcomeUnknown.

# Serialization

Carry exact underlying reference and clearly separate proof stages.

# Testing

**Proposed; NotRun.** Read 501 eligible items over scoped pages. A partial response cannot claim completeness or show zero outstanding; late movements enter a new snapshot.
