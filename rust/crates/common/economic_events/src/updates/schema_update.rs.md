<!-- Registry edition activation requires complete source mapping; planned design only, no implementation claimed. -->

# Ownership

This file owns schema successor compatibility and staged evaluation.

# Does not own

This file does not own changing event ownership or marking financial effects committed.

# Invariants

Stage successor with exact required meanings and mapping to owner-specified source schemas; matching item count does not prove meanings preserved. Unknown required semantics block active pointer. Decoding earlier events remains bound to their original schema and effect receipt compatibility.

# Integration

~~~text
Scoped registry cut and approved mapping
   ↓
Registry edition activation requires complete source mapping
   ↓
Fact readers and owner activation gate
~~~

# Scalability

Compare mappings in stable pages with explicit unresolved requirements.

# Determinism

Pin predecessor, semantic schema edition and original activation operation.

# Resource safety

Conditional promotion only and no automatic reinterpretation.

# Errors

RequiredMappingMissing, ActivationUnknown, SchemaEditionConflict.

# Serialization

Registry editions, exact meaning IDs and original decision result.

# Testing

**Proposed; NotRun.** Same number of definitions with one required map missing remains staged; corrected version can activate once, original event replay unchanged.
