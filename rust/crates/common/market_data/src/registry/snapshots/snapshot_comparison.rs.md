<!-- Snapshot comparison preserves original lineage; planned design only, no implementation claimed. -->

# Ownership

This file owns comparing scoped market snapshots for exact changed editions.

# Does not own

This file does not own altering snapshots or recomputing downstream valuations.

# Invariants

Equal prices do not imply equal evidence. Corrections must report old and new observation references, even if amount unchanged.

# Integration

~~~text
Two frozen snapshot manifests
   ↓
Snapshot comparison preserves original lineage
   ↓
Independent review
~~~

# Scalability

Merge ordered manifest streams within budgets.

# Determinism

Compare stable scoped identity then exact edition.

# Resource safety

Unauthorized editions cannot be expanded in diffs.

# Errors

ScopeIncompatible and IncompleteComparison differ.

# Serialization

Store both snapshot IDs and permitted changed references.

# Testing

**Proposed; NotRun.** Later cutoff adds correction; Jan 31 remains unchanged and comparison reports replacement link.
