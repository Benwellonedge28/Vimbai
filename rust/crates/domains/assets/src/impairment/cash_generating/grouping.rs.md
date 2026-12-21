<!-- Retain prior group associations; planned design only, no implementation claimed. -->

# Ownership

This file owns retain prior group associations for GroupCut, scoped records and authorized ChangeRef.

# Does not own

This file does not own physical operations, transactions, title enactment, Accounting recognition or Ledger posting.

# Invariants

New group revision does not rewrite historic links

# Integration

~~~text
Scoped GroupCut, scoped records and authorized ChangeRef
   ↓
Retain prior group associations
   ↓
Authorized grouping review
~~~

# Scalability

Use scoped grouping indexes and bounded pages at a frozen evidence cutoff.

# Determinism

Freeze exact identifiers and qualified model or policy editions before comparisons.

# Resource safety

Verify authorized purpose and scope before accessing independent records.

# Errors

EvidenceMissing or ScopeConflict preserves previous grouping status.

# Serialization

Versioned scope, GroupCut, scoped records and authorized ChangeRef, evidence cutoff and distinct qualification state.

# Testing

**Proposed; NotRun.** Equal totals with swapped groups cannot verify migration.
