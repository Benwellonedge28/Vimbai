<!-- Expose unassigned contribution receipts; planned design only, no implementation claimed. -->

# Ownership

This file owns expose unassigned contribution receipts for ReceiptRef and candidate matches.

# Does not own

This file does not own rights grants, payment execution, physical operation, Accounting recognition or Ledger posting.

# Invariants

Ambiguity blocks automatic application

# Integration

~~~text
Scoped ReceiptRef and candidate matches
   ↓
Expose unassigned contribution receipts
   ↓
Authorized unmatched review
~~~

# Scalability

Use indexed scoped unmatched reads with bounded page resources at a frozen cut.

# Determinism

Freeze effect scope and canonical source edition; original inputs reproduce present result.

# Resource safety

Check audience grant before cross-record retrieval and suppress foreign record details.

# Errors

EvidenceMissing or RevisionConflict preserves prior unmatched and history.

# Serialization

Versioned scope, ReceiptRef and candidate matches, evidence cut and explicit qualification state.

# Testing

**Proposed; NotRun.** USD80 confirmed can remain unallocated until source qualification.
