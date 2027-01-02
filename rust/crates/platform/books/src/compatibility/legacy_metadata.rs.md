<!-- Unresolved legacy Book metadata; planned design only, no implementation claimed. -->

# Ownership

This file owns preserving original metadata and explicitly qualified profile mapping.

# Does not own

This file does not own changing ownership or assuming launch profile.

# Invariants

Matching counts cannot establish correct owner associations; unknown tier remains unresolved.

# Integration

~~~text
Legacy manifest and approved crosswalk
   ↓
Unresolved legacy Book metadata
   ↓
Cutover verifier
~~~

# Scalability

Stream scoped aliases and evidence.

# Determinism

Pin source identities and mapping version.

# Resource safety

Do not leak unrelated Book metadata.

# Errors

OwnerMismatch and UnknownLegacyTier differ.

# Serialization

Record original tier and version-bound qualified projection separately.

# Testing

**Proposed; NotRun.** With same count but swapped owner IDs, refuse cutover and preserve original.

## As built, 2027-01-02

Built in `legacy_metadata.rs`. Tested by `two_rows_on_the_wrong_books_do_not_pass_as_the_same_two_rows`.
