<!-- Navigation availability status; planned design only, no implementation claimed. -->

# Ownership

This file owns navigation availability status for a named Book cut.

# Does not own

This file does not own money movement, financial effects, entitlement authority or personal permissions.

# Invariants

Stale UI snapshot does not qualify execution.

# Integration

~~~text
Scoped navigation availability status evidence
   ↓
Navigation availability status
   ↓
Book view restricted to navigation availability status
~~~

# Scalability

Load only the required keyed navigation availability status rows at the requested cutoff.

# Determinism

Pin scope and version for navigation availability status and retain old Book revisions.

# Resource safety

Do not expose navigation availability status rows from a foreign Book or act on missing evidence.

# Errors

MissingAvailabilityEvidence, WrongBook.

# Serialization

Version navigation availability status with Book ID, policy revision, evidence cut and typed unavailable state.

# Testing

**Proposed; NotRun.** Show offline unsupported Company cloud action without activating it.

## As built, 2027-01-02

Built in `availability.rs`. Tested by `an_old_screen_does_not_authorise`.
