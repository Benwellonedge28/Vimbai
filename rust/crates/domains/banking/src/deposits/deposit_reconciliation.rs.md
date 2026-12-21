<!-- Verify exact historical deposit association; planned design only, no implementation claimed. -->

# Ownership

This file owns Aligned or unresolved discrepancy.

# Does not own

This file does not own Credentials or external network operations, funds execution, and journal mutation.

# Invariants

Matching numeric value alone no proof.

# Integration

~~~text
Independent deposit evidence and historic owner record
   ↓
Verify exact historical deposit association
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

**Proposed; NotRun.** Two historical feeds total the same amount but map to different accounts. Cutover blocks on original identity mismatch, while legacy reads stay unchanged.
