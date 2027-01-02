<!-- Migration qualification view; planned design only, no implementation claimed. -->

# Ownership

This file owns migration qualification view at a qualified scoped cut.

# Does not own

This file does not own owner effects, provider execution, financial operations, policy changes, or external publication.

# Invariants

Same count but different stable IDs remains blocked.

# Integration

~~~text
Versioned books owner evidence
   ↓
Migration qualification view
   ↓
Authorized administrative view or compatibility check
~~~

# Scalability

Read only the relevant verification evidence in stable scoped pages.

# Determinism

Bind original owner, effective cut, mapping revision and migration qualification view evidence before reading.

# Resource safety

Reject unavailable or unauthorized evidence rather than broadening access or rewriting history.

# Errors

IncompleteVerificationEvidence, WrongScope.

# Serialization

Serialize scope, immutable revision, evidence cut and status separately from display metadata.

# Testing

**Proposed; NotRun.** Synthetic: Same count but different stable IDs remains blocked. Verify no new execution or external publication.

## As built, 2027-01-02

Built in `verification.rs`. Tested by `two_books_for_two_books_with_other_ids_is_blocked`.
