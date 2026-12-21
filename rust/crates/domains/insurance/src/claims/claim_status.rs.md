<!-- Distinguish approved from received; planned design only, no implementation claimed. -->

# Ownership

This file owns distinguish approved from received for ClaimState and owner evidence cut.

# Does not own

This file does not own rights grants, payment execution, physical operation, Accounting recognition or Ledger posting.

# Invariants

Qualified cash evidence required for observed status

# Integration

~~~text
Scoped ClaimState and owner evidence cut
   ↓
Distinguish approved from received
   ↓
Authorized claim status review
~~~

# Scalability

Use indexed scoped claim status reads with bounded page resources at a frozen cut.

# Determinism

Freeze effect scope and canonical source edition; original inputs reproduce present result.

# Resource safety

Check audience grant before cross-record retrieval and suppress foreign record details.

# Errors

EvidenceMissing or RevisionConflict preserves prior claim status and history.

# Serialization

Versioned scope, ClaimState and owner evidence cut, evidence cut and explicit qualification state.

# Testing

**Proposed; NotRun.** Approved USD80 alone shows zero verified received.
