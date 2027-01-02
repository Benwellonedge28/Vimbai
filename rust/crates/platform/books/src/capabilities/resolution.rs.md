<!-- Effective capability decision; planned design only, no implementation claimed. -->

# Ownership

This file owns effective capability decision for a named Book cut.

# Does not own

This file does not own money movement, financial effects, entitlement authority or personal permissions.

# Invariants

Require independently qualified role and entitlement plus supported mode.

# Integration

~~~text
Scoped effective capability decision evidence
   ↓
Effective capability decision
   ↓
Book view restricted to effective capability decision
~~~

# Scalability

Load only the required keyed effective capability decision rows at the requested cutoff.

# Determinism

Pin scope and version for effective capability decision and retain old Book revisions.

# Resource safety

Do not expose effective capability decision rows from a foreign Book or act on missing evidence.

# Errors

MissingResolutionEvidence, WrongBook.

# Serialization

Version effective capability decision with Book ID, policy revision, evidence cut and typed unavailable state.

# Testing

**Proposed; NotRun.** Hustle or Sole Trader title alone grants no new feature.

## As built, 2027-01-02

Built in `resolution.rs`. Tested by `each_yes_is_needed_and_each_no_is_named`.
