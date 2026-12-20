<!-- Collection evidence distinct from application; planned design only, no implementation claimed. -->

# Ownership

This file owns binding independently observed cash collection to a public-revenue record.

# Does not own

This file does not own reducing receivable or writing a journal.

# Invariants

Collection observation and payment application have independent authority, timestamps and evidence. Unapplied funds leave assessed receivable unchanged.

# Integration

~~~text
Revenue assessment and observed collection reference
   ↓
Collection evidence distinct from application
   ↓
Reconciliation and allocation review
~~~

# Scalability

Index by assessment and receipt scopes.

# Determinism

Pin exact amounts and original scoped reference.

# Resource safety

Do not write allocations from a read projection.

# Errors

Unapplied, WrongAssessment and ReceiptUnknown differ.

# Serialization

Persist assessment, observed collection and optional qualified application.

# Testing

**Proposed; NotRun.** USD100 assessment and USD30 received remain distinct; balance changes only on qualified application.
