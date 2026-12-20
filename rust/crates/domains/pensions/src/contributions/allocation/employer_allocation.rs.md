<!-- Distinguish sponsor from participant allocation; planned design only, no implementation claimed. -->

# Ownership

This file owns distinguish sponsor from participant allocation for EmployerRef, receipt evidence and exact attributed amount.

# Does not own

This file does not own rights grants, payment execution, physical operation, Accounting recognition or Ledger posting.

# Invariants

Do not use employer name to assign member cash

# Integration

~~~text
Scoped EmployerRef, receipt evidence and exact attributed amount
   ↓
Distinguish sponsor from participant allocation
   ↓
Authorized employer allocation review
~~~

# Scalability

Use indexed scoped employer allocation reads with bounded page resources at a frozen cut.

# Determinism

Freeze effect scope and canonical source edition; original inputs reproduce present result.

# Resource safety

Check audience grant before cross-record retrieval and suppress foreign record details.

# Errors

EvidenceMissing or RevisionConflict preserves prior employer allocation and history.

# Serialization

Versioned scope, EmployerRef, receipt evidence and exact attributed amount, evidence cut and explicit qualification state.

# Testing

**Proposed; NotRun.** USD80 confirmed cannot be assigned wholesale to unrelated member.
