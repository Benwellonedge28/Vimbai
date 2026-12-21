<!-- Pin raw measurement denomination; planned design only, no implementation claimed. -->

# Ownership

This file owns pin raw measurement denomination for SourceId and observed CurrencyRef.

# Does not own

This file does not own service enactment, enforcement, payments, grants, Accounting recognition or Ledger posting.

# Invariants

Do not recast original in display unit silently

# Integration

~~~text
Scoped SourceId and observed CurrencyRef
   ↓
Pin raw measurement denomination
   ↓
Authorized exposure source review
~~~

# Scalability

Page indexed exposure source records at a frozen owner cut within request budgets.

# Determinism

Freeze exact identifiers, original operation digest, and approved evidence revisions.

# Resource safety

Enforce current Book and reader purpose before dereferencing; disclose only allowed evidence.

# Errors

EvidenceMissing or ScopeConflict preserves prior exposure source status and immutable history.

# Serialization

Versioned scope, SourceId and observed CurrencyRef, recorded cut and independent qualification flags.

# Testing

**Proposed; NotRun.** Source EUR remains EUR.
