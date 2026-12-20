<!-- Preserve current visibility gating on dormant history; planned design only, no implementation claimed. -->

# Ownership

This file owns Authorized dormant projection or no disclosure.

# Does not own

This file does not own Credentials or external network operations, funds execution, and journal mutation.

# Invariants

Old authorized cache cannot reveal account details.

# Integration

~~~text
Qualified dormant status and current reader admission
   ↓
Preserve current visibility gating on dormant history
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

**Proposed; NotRun.** A feed scope formerly authorized is revoked before a staged import resumes. Reject data retrieval and disclosure without revealing account details from the stale scope.
