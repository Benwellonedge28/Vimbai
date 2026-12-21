<!-- Reconstruct debt history at recorded cutoff; planned design only, no implementation claimed. -->

# Ownership

This file owns reconstruct debt history at recorded cutoff for DebtId, event sequence and selected historical cut.

# Does not own

This file does not own cash execution, physical control, Accounting recognition or Ledger posting.

# Invariants

New corrections never change prior recorded report

# Integration

~~~text
Scoped DebtId, event sequence and selected historical cut
   ↓
Reconstruct debt history at recorded cutoff
   ↓
Authorized debt history view
~~~

# Scalability

Page scoped debt history with explicit budget and fixed evidence cutoff.

# Determinism

Freeze exact identifiers, owner versions and original digest before comparing evidence.

# Resource safety

Require current authorization to dereference scoped records; avoid foreign disclosures.

# Errors

EvidenceMissing or RevisionConflict preserves prior debt history and scoped history.

# Serialization

Versioned scope, DebtId, event sequence and selected historical cut, observation provenance and explicit outcome status.

# Testing

**Proposed; NotRun.** Late correction appears only in successor view.
