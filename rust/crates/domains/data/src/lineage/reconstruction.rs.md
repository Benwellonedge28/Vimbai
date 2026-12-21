<!-- Historical lineage reconstruction; planned design only, no implementation claimed. -->

# Ownership

This file owns historical lineage reconstruction for a specified read cut.

# Does not own

This file does not own source mutation, protected data disclosure, sending, or financial effects.

# Invariants

Never reconstruct missing tenant ownership from label or aggregate.

# Integration

~~~text
Scoped data evidence owner
   ↓
Historical lineage reconstruction
   ↓
Authorized projection, provenance or verification reader
~~~

# Scalability

Resolve relevant indexed reconstruction records in bounded pages for current subject.

# Determinism

Keep exact source IDs, units, rule revision and named evidence cut stable when repeating historical lineage reconstruction.

# Resource safety

Do not backfill missing authority from display state, numerical agreement or repeated metadata.

# Errors

IncompleteReconstructionEvidence, ScopeMismatch.

# Serialization

Serialize scope, immutable versions, observation cut, typed evidence and incomplete states independently.

# Testing

**Proposed; NotRun.** Synthetic: Never reconstruct missing tenant ownership from label or aggregate. Verify no external send or source mutation.
