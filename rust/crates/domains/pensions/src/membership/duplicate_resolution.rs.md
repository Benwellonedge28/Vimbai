<!-- Review same-name duplicate candidates; planned design only, no implementation claimed. -->

# Ownership

This file owns review same-name duplicate candidates for Scoped stable member IDs and source evidence.

# Does not own

This file does not own rights grants, payment execution, physical operation, Accounting recognition or Ledger posting.

# Invariants

Do not auto-merge because amounts match

# Integration

~~~text
Scoped Scoped stable member IDs and source evidence
   ↓
Review same-name duplicate candidates
   ↓
Authorized duplicate resolution review
~~~

# Scalability

Use indexed scoped duplicate resolution reads with bounded page resources at a frozen cut.

# Determinism

Freeze effect scope and canonical source edition; original inputs reproduce present result.

# Resource safety

Check audience grant before cross-record retrieval and suppress foreign record details.

# Errors

EvidenceMissing or RevisionConflict preserves prior duplicate resolution and history.

# Serialization

Versioned scope, Scoped stable member IDs and source evidence, evidence cut and explicit qualification state.

# Testing

**Proposed; NotRun.** Swapped underlying balance lineage refuses resolution.
