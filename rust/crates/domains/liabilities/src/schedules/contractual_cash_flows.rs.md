<!-- Present scheduled amounts distinct from actual flows; planned design only, no implementation claimed. -->

# Ownership

This file owns present scheduled amounts distinct from actual flows for TermRef, scheduled flow set and economic scope.

# Does not own

This file does not own payment execution, physical control, Accounting recognition or Ledger posting.

# Invariants

Expected cash flow cannot prove executed payment

# Integration

~~~text
Scoped TermRef, scheduled flow set and economic scope
   ↓
Present scheduled amounts distinct from actual flows
   ↓
Authorized contractual cash flows view
~~~

# Scalability

Use bounded pages and a scoped contractual cash flows index pinned to the requested cutoff.

# Determinism

Freeze exact identities, authority and source editions; preserve original operation semantics.

# Resource safety

Check current reader authorization and each evidence scope before dereferencing.

# Errors

EvidenceMissing or RevisionConflict retains original contractual cash flows unchanged.

# Serialization

Versioned scope, TermRef, scheduled flow set and economic scope, provenance and disjoint qualification status.

# Testing

**Proposed; NotRun.** Three installment amounts are shown as scheduled only.
