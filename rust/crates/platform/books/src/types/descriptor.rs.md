<!-- Profile labels and schema identity; planned design only, no implementation claimed. -->

# Ownership

This file owns profile labels and schema identity for a named Book cut.

# Does not own

This file does not own money movement, financial effects, entitlement authority or personal permissions.

# Invariants

Keep Personal and Household IDs distinct from localized names.

# Integration

~~~text
Scoped profile labels and schema identity evidence
   ↓
Profile labels and schema identity
   ↓
Book view restricted to profile labels and schema identity
~~~

# Scalability

Load only the required keyed profile labels and schema identity rows at the requested cutoff.

# Determinism

Pin scope and version for profile labels and schema identity and retain old Book revisions.

# Resource safety

Do not expose profile labels and schema identity rows from a foreign Book or act on missing evidence.

# Errors

MissingDescriptorEvidence, WrongBook.

# Serialization

Version profile labels and schema identity with Book ID, policy revision, evidence cut and typed unavailable state.

# Testing

**Proposed; NotRun.** A locale rename preserves the old profile ID.

## As built, 2027-01-02

Built in `descriptor.rs`. Tested by `personal_and_household_keep_their_ids_whatever_they_are_called`.
