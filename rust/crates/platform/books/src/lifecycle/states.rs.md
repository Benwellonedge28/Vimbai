<!-- Administrative lifecycle state display; planned design only, no implementation claimed. -->

# Ownership

This file owns administrative lifecycle state display for a named Book cut.

# Does not own

This file does not own money movement, financial effects, entitlement authority or personal permissions.

# Invariants

Restored state must not imply authority, sync or posting.

# Integration

~~~text
Scoped administrative lifecycle state display evidence
   ↓
Administrative lifecycle state display
   ↓
Book view restricted to administrative lifecycle state display
~~~

# Scalability

Load only the required keyed administrative lifecycle state display rows at the requested cutoff.

# Determinism

Pin scope and version for administrative lifecycle state display and retain old Book revisions.

# Resource safety

Do not expose administrative lifecycle state display rows from a foreign Book or act on missing evidence.

# Errors

MissingStatesEvidence, WrongBook.

# Serialization

Version administrative lifecycle state display with Book ID, policy revision, evidence cut and typed unavailable state.

# Testing

**Proposed; NotRun.** Historical archive loads read-only after revocation without reactivation.

## As built, 2027-01-02

Built in `states.rs`. Tested by `only_an_active_book_writes_syncs_or_posts`.
