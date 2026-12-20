<!-- Verify issuer eligibility reference independently; planned design only, no implementation claimed. -->

# Ownership

This file owns Original eligibility reference or unknown.

# Does not own

This file does not own Credentials or external network operations, funds execution, and journal mutation.

# Invariants

Reference alone never admits financial product access.

# Integration

~~~text
Scoped publisher and stable product/profile IDs
   ↓
Verify issuer eligibility reference independently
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

**Proposed; NotRun.** Two Books contain the same masked display account and provider name. Neither mapping can resolve through the other Book; account rename preserves prior linkage.
