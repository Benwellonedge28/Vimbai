<!-- Keep occurrence and capture time distinct; planned design only, no implementation claimed. -->

# Ownership

This file owns keep occurrence and capture time distinct for OccurrenceDate, observed sequence and zone edition.

# Does not own

This file does not own rights grants, payment execution, physical operation, Accounting recognition or Ledger posting.

# Invariants

Uncertain occurrence date cannot be resolved by whichever source arrived last

# Integration

~~~text
Scoped OccurrenceDate, observed sequence and zone edition
   ↓
Keep occurrence and capture time distinct
   ↓
Authorized incident date review
~~~

# Scalability

Use indexed scoped incident date reads with bounded page resources at a frozen cut.

# Determinism

Freeze effect scope and canonical source edition; original inputs reproduce present result.

# Resource safety

Check audience grant before cross-record retrieval and suppress foreign record details.

# Errors

EvidenceMissing or RevisionConflict preserves prior incident date and history.

# Serialization

Versioned scope, OccurrenceDate, observed sequence and zone edition, evidence cut and explicit qualification state.

# Testing

**Proposed; NotRun.** Conflicting timing evidence remains unresolved.
