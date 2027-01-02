## As built, 2026-12-28

This section describes the current code. Everything below it is the earlier design; where it says no Rust file exists, it is out of date.

There is no Rust file for this page. What it would hold is `ConceptMapping` in `mappings/mapping.rs`, with its evidence and its source and target editions.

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
