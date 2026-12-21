<!-- Mapping evidence qualification; planned design only, no implementation claimed. -->

# Ownership

This file owns binding correspondence to its particular source and target editions.

# Does not own

This file does not own claiming full conformance or setting mapping policy.

# Invariants

Matching names cannot certify an edge whose source provenance is unverified. Retain independent evidence state.

# Integration

~~~text
Scoped candidate crosswalk and exact source proofs
   ↓
Mapping evidence qualification
   ↓
Mapping validator
~~~

# Scalability

Lookup exact reviewed versions with bounded requests.

# Determinism

Pin evidence edition and mapping direction.

# Resource safety

Store minimal references, not unapproved catalogue text.

# Errors

SourceUnverified, TargetMismatch and MissingProof differ.

# Serialization

Store mapping refs, source/target editions and proof tags.

# Testing

**Proposed; NotRun.** Retain a valid code and proof ref under unverified source but reject qualification.
