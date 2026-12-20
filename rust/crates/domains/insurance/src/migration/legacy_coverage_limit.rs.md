<!-- Legacy limit migration; planned design only, no implementation claimed. -->

# Ownership

This file owns scoped mapping of original coverage-limit representations.

# Does not own

This file does not own recalculating coverage or underwriting.

# Invariants

Explicit zero remains zero; unresolved cannot qualify coverage. Quote and bound records remain separate.

# Integration

~~~text
Original policy snapshot
   ↓
Legacy limit migration
   ↓
Migration validation
~~~

# Scalability

Page by policy and edition.

# Determinism

Pin legacy schema and effective policy, not current defaults.

# Resource safety

Quarantine ambiguous mappings without changing originals.

# Errors

Missing, Malformed and ExplicitZero differ.

# Serialization

Represent tagged amount, unit, policy edition and source mapping.

# Testing

**Proposed; NotRun.** Repricing does not change a migrated USD100 quote; explicit zero remains zero.
