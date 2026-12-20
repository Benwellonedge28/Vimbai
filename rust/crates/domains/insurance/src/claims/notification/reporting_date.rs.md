<!-- Record source reporting cutoff; planned design only, no implementation claimed. -->

# Ownership

This file owns record source reporting cutoff for ReceiptClock, ClaimId and recorded cut.

# Does not own

This file does not own rights grants, payment execution, physical operation, Accounting recognition or Ledger posting.

# Invariants

Replay cannot rewrite original reporting date

# Integration

~~~text
Scoped ReceiptClock, ClaimId and recorded cut
   ↓
Record source reporting cutoff
   ↓
Authorized reporting date review
~~~

# Scalability

Use indexed scoped reporting date reads with bounded page resources at a frozen cut.

# Determinism

Freeze effect scope and canonical source edition; original inputs reproduce present result.

# Resource safety

Check audience grant before cross-record retrieval and suppress foreign record details.

# Errors

EvidenceMissing or RevisionConflict preserves prior reporting date and history.

# Serialization

Versioned scope, ReceiptClock, ClaimId and recorded cut, evidence cut and explicit qualification state.

# Testing

**Proposed; NotRun.** Lost admission response recovers first recorded cut.
