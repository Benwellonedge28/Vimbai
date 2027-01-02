<!-- Historical editions lookup; planned design only, no implementation claimed. -->

# Ownership

This file owns historical editions lookup for a named Book cut.

# Does not own

This file does not own money movement, financial effects, entitlement authority or personal permissions.

# Invariants

Do not reinterpret previous editions after profile change.

# Integration

~~~text
Scoped historical editions lookup evidence
   ↓
Historical editions lookup
   ↓
Book view restricted to historical editions lookup
~~~

# Scalability

Load only the required keyed historical editions lookup rows at the requested cutoff.

# Determinism

Pin scope and version for historical editions lookup and retain old Book revisions.

# Resource safety

Do not expose historical editions lookup rows from a foreign Book or act on missing evidence.

# Errors

MissingHistoricalEvidence, WrongBook.

# Serialization

Version historical editions lookup with Book ID, policy revision, evidence cut and typed unavailable state.

# Testing

**Proposed; NotRun.** Hustle history stays readable after authorized same-owner transition.

## As built, 2027-01-02

Built in `historical.rs`. Tested by `an_old_snapshot_keeps_its_own_type`.
