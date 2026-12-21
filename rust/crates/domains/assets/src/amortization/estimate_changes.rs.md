<!-- Append approved revised estimate evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns append approved revised estimate evidence for ChangeId, prior life and new qualifying cut.

# Does not own

This file does not own physical control, payment execution, Accounting recognition or Ledger posting.

# Invariants

Prior schedules remain accessible

# Integration

~~~text
Scoped ChangeId, prior life and new qualifying cut
   ↓
Append approved revised estimate evidence
   ↓
Authorized estimate changes review
~~~

# Scalability

Index scoped estimate changes at fixed cutoff and return bounded cursor pages.

# Determinism

Freeze exact identities and qualified evidence revisions for reproducible readback.

# Resource safety

Check current authorization to dereference owner records and omit unrelated evidence.

# Errors

EvidenceMissing or RevisionConflict preserves prior estimate changes and history.

# Serialization

Versioned scope, ChangeId, prior life and new qualifying cut, evidence cut and separate qualification status.

# Testing

**Proposed; NotRun.** Revised estimate does not mutate historical USD100 floor.
