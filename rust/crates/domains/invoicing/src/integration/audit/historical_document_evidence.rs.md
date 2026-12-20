<!-- Preserve original document scope in audit history; planned design only, no implementation claimed. -->

# Ownership

This file owns Current authorized projection or redacted state.

# Does not own

This file does not own External funds movement, payments execution, delivery or authoritative journal mutation.

# Invariants

Revoked user cannot discover stale metadata.

# Integration

~~~text
Eligible historical version and current grant
   ↓
Preserve original document scope in audit history
   ↓
Authorized accounting evidence and administrative consumers
~~~

# Scalability

Page protected scope under fixed revisions and tracked source coverage.

# Determinism

Pin original identity, native Money and effective/recorded editions.

# Resource safety

No mutation or disclosure from incomplete proof.

# Errors

ScopeDenied, EvidenceIncomplete, OutcomeUnknown.

# Serialization

Retain exact underlying reference and separate evidence roles.

# Testing

**Proposed; NotRun.** Migrate two equal-value invoice rows with different customer IDs; swapped evidence blocks cutover. Revoked users cannot reveal invoice metadata from cached results.
