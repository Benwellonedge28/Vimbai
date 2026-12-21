<!-- Expose balanced and properly linked separately; planned design only, no implementation claimed. -->

# Ownership

This file owns expose balanced and properly linked separately for JournalRefs and account evidence.

# Does not own

This file does not own service enactment, enforcement, payments, grants, Accounting recognition or Ledger posting.

# Invariants

Matching amounts do not prove mapping

# Integration

~~~text
Scoped JournalRefs and account evidence
   ↓
Expose balanced and properly linked separately
   ↓
Authorized result review
~~~

# Scalability

Page indexed result records at a frozen owner cut within request budgets.

# Determinism

Freeze exact identifiers, original operation digest, and approved evidence revisions.

# Resource safety

Enforce current Book and reader purpose before dereferencing; disclose only allowed evidence.

# Errors

EvidenceMissing or ScopeConflict preserves prior result status and immutable history.

# Serialization

Versioned scope, JournalRefs and account evidence, recorded cut and independent qualification flags.

# Testing

**Proposed; NotRun.** Swapped references fail despite same USD100 totals.
