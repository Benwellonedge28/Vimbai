<!-- Imported grade relationship validation; planned design only, no implementation claimed. -->

# Ownership

This file owns checking imported grade links against pinned identities.

# Does not own

This file does not own activating imports or inspecting physical goods.

# Invariants

Equal counts cannot excuse any wrong-grade link

# Integration

~~~text
Candidate mapping and grade identity source
   ↓
Imported grade relationship validation
   ↓
Import activation gate
~~~

# Scalability

Stream comparisons and keep exact mismatch location

# Determinism

Pin source and target snapshots

# Resource safety

Stage separately and preserve current metadata on failure

# Errors

DanglingGrade, DifferentGrade and MappingConflict differ

# Serialization

Expected and candidate references with source provenance

# Testing

**Proposed; NotRun.** Identical row counts with one wrong-grade link block activation.
