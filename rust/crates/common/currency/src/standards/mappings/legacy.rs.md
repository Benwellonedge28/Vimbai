<!-- Legacy currency mapping without default equivalence; planned design only, no implementation claimed. -->

# Ownership

This file owns preserving original aliases and approved explicit replacement relations.

# Does not own

This file does not own mandating conversion rate or settling fixed balances.

# Invariants

A shared old/current code name establishes no currency equivalence. Unsupported mappings keep original entries legible.

# Integration

~~~text
Historical code and qualified crosswalk
   ↓
Legacy currency mapping without default equivalence
   ↓
Compatibility adapter
~~~

# Scalability

Page mappings by original issuer and effective interval.

# Determinism

Freeze original code and selected crosswalk edition.

# Resource safety

Historical reads are not migrated automatically by a label match.

# Errors

MappingUnavailable and AmbiguousReplacement differ.

# Serialization

Keep original lexical code and qualified relationship ref separately.

# Testing

**Proposed; NotRun.** Old and replacement names coincide but no map exists; block conversion while preserving original.
