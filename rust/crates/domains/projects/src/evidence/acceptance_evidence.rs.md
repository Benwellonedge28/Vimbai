<!-- Revision-bound manifest evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns qualification of evidence references for acceptance.

# Does not own

This file does not own financial posting or artifact distribution.

# Invariants

Manifest count equality cannot substitute correct deliverable revision or durable financial receipt.

# Integration

~~~text
Receipt and exact versioned manifest
   ↓
Revision-bound manifest evidence
   ↓
Acceptance owner
~~~

# Scalability

Stream allowed manifest entries.

# Determinism

Stable versioned identity per entry.

# Resource safety

Redact protected values from mismatch output.

# Errors

ManifestScopeMismatch and PostingUnverified.

# Serialization

Store qualified order/revision of references and explicit absence.

# Testing

**Proposed; NotRun.** Equal manifest counts with different revision cannot qualify.
