<!-- Preserve before/after report mapping; planned design only, no implementation claimed. -->

# Ownership

This file owns render historic reports under original department identifiers.

# Does not own

This file does not own rewriting postings or ownership.

# Invariants

Merger successor maps only approved scope; old dated aliases and postings stay under original IDs.

# Integration

~~~text
Historical mappings and covered reporting cuts
   ↓
Preserve before/after report mapping
   ↓
Department historical reports
~~~

# Scalability

Page original mapping revisions.

# Determinism

Use actual historic edition, not present alias.

# Resource safety

Unresolved mappings remain typed no fallback.

# Errors

HistoricalCoverageGap.

# Serialization

Store old/new view links separately.

# Testing

**Proposed; NotRun.** Same totals with shifted historical owner fails reconciliation.
