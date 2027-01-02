<!-- Legacy profile classification; planned design only, no implementation claimed. -->

# Ownership

This file owns legacy profile classification for a named Book cut.

# Does not own

This file does not own money movement, financial effects, entitlement authority or personal permissions.

# Invariants

Legacy Business cannot silently become Company.

# Integration

~~~text
Scoped legacy profile classification evidence
   ↓
Legacy profile classification
   ↓
Book view restricted to legacy profile classification
~~~

# Scalability

Load only the required keyed legacy profile classification rows at the requested cutoff.

# Determinism

Pin scope and version for legacy profile classification and retain old Book revisions.

# Resource safety

Do not expose legacy profile classification rows from a foreign Book or act on missing evidence.

# Errors

MissingCompatibilityEvidence, WrongBook.

# Serialization

Version legacy profile classification with Book ID, policy revision, evidence cut and typed unavailable state.

# Testing

**Proposed; NotRun.** Unmapped Business remains unresolved while Nonprofit is retained.

## As built, 2027-01-02

Built in `compatibility.rs`. Tested by `business_is_never_one_profile_on_its_own_and_a_mapping_must_be_a_candidate`.
