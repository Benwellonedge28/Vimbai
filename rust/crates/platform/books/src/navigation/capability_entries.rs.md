<!-- Visible Book actions list; planned design only, no implementation claimed. -->

# Ownership

This file owns visible book actions list for a named Book cut.

# Does not own

This file does not own money movement, financial effects, entitlement authority or personal permissions.

# Invariants

Only advertise applicable qualified actions in current Book.

# Integration

~~~text
Scoped visible book actions list evidence
   ↓
Visible Book actions list
   ↓
Book view restricted to visible book actions list
~~~

# Scalability

Load only the required keyed visible book actions list rows at the requested cutoff.

# Determinism

Pin scope and version for visible book actions list and retain old Book revisions.

# Resource safety

Do not expose visible book actions list rows from a foreign Book or act on missing evidence.

# Errors

MissingCapabilityEntriesEvidence, WrongBook.

# Serialization

Version visible book actions list with Book ID, policy revision, evidence cut and typed unavailable state.

# Testing

**Proposed; NotRun.** No budgeting or cloud action offered in Personal Basic.

## As built, 2027-01-02

Built in `capability_entries.rs`. Tested by `an_unavailable_action_is_not_offered`.
