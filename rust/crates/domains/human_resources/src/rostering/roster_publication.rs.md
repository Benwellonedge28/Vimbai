<!-- Roster authorization at disclosure; planned design only, no implementation claimed. -->

# Ownership

This file owns revalidate current recipient scope before releasing approved snapshot.

# Does not own

This file does not own sending output or broadening grants.

# Invariants

Staged export with revoked viewer cannot return names, counts or links.

# Integration

~~~text
Frozen roster output edition and live disclosure policy
   ↓
Roster authorization at disclosure
   ↓
Approved roster preview
~~~

# Scalability

Enforce scoping before paging.

# Determinism

Bind audience and mask to pinned result.

# Resource safety

Revocation prevents existence clues.

# Errors

RecipientRevoked.

# Serialization

Keep safe approval state and confidential artifacts separate.

# Testing

**Proposed; NotRun.** Revoke after preparation then deny access without metadata.
