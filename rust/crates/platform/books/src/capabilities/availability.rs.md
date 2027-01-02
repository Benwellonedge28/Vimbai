<!-- Runtime versus permission presentation; planned design only, no implementation claimed. -->

# Ownership

This file owns runtime versus permission presentation for a named Book cut.

# Does not own

This file does not own money movement, financial effects, entitlement authority or personal permissions.

# Invariants

Distinguish unavailable service from unsupported or unauthorized feature.

# Integration

~~~text
Scoped runtime versus permission presentation evidence
   ↓
Runtime versus permission presentation
   ↓
Book view restricted to runtime versus permission presentation
~~~

# Scalability

Load only the required keyed runtime versus permission presentation rows at the requested cutoff.

# Determinism

Pin scope and version for runtime versus permission presentation and retain old Book revisions.

# Resource safety

Do not expose runtime versus permission presentation rows from a foreign Book or act on missing evidence.

# Errors

MissingAvailabilityEvidence, WrongBook.

# Serialization

Version runtime versus permission presentation with Book ID, policy revision, evidence cut and typed unavailable state.

# Testing

**Proposed; NotRun.** Offline enabled local Personal records do not imply cloud service.

## As built, 2027-01-02

Built in `availability.rs`. Tested by `an_outage_reads_differently_from_a_refusal`.
