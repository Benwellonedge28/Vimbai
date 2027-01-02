<!-- Resolution for explicit managed profiles; planned design only, no implementation claimed. -->

# Ownership

This file owns resolution for explicit managed profiles for a named Book cut.

# Does not own

This file does not own money movement, financial effects, entitlement authority or personal permissions.

# Invariants

Match approved profile edition not commercial tier.

# Integration

~~~text
Scoped resolution for explicit managed profiles evidence
   ↓
Resolution for explicit managed profiles
   ↓
Book view restricted to resolution for explicit managed profiles
~~~

# Scalability

Load only the required keyed resolution for explicit managed profiles rows at the requested cutoff.

# Determinism

Pin scope and version for resolution for explicit managed profiles and retain old Book revisions.

# Resource safety

Do not expose resolution for explicit managed profiles rows from a foreign Book or act on missing evidence.

# Errors

MissingResolutionEvidence, WrongBook.

# Serialization

Version resolution for explicit managed profiles with Book ID, policy revision, evidence cut and typed unavailable state.

# Testing

**Proposed; NotRun.** A paid profile label alone does not resolve as Company.

## As built, 2027-01-02

Built in `resolution.rs`. Tested by `an_exact_profile_resolves_at_its_edition_and_a_future_edition_is_refused`.
