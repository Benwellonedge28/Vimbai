<!-- Show employer obligation separately from receipt; planned design only, no implementation claimed. -->

# Ownership

This file owns show employer obligation separately from receipt for EmployerDue and qualified fund receipt refs.

# Does not own

This file does not own service enactment, enforcement, payments, grants, Accounting recognition or Ledger posting.

# Invariants

Do not consider deduction paid by default

# Integration

~~~text
Scoped EmployerDue and qualified fund receipt refs
   ↓
Show employer obligation separately from receipt
   ↓
Authorized contribution obligation review
~~~

# Scalability

Page indexed contribution obligation records at a frozen owner cut within request budgets.

# Determinism

Freeze exact identifiers, original operation digest, and approved evidence revisions.

# Resource safety

Enforce current Book and reader purpose before dereferencing; disclose only allowed evidence.

# Errors

EvidenceMissing or ScopeConflict preserves prior contribution obligation status and immutable history.

# Serialization

Versioned scope, EmployerDue and qualified fund receipt refs, recorded cut and independent qualification flags.

# Testing

**Proposed; NotRun.** 100 due and80 observed remains20.
