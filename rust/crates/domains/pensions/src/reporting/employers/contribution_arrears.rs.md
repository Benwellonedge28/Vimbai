<!-- Derive exact outstanding by period and receipt; planned design only, no implementation claimed. -->

# Ownership

This file owns derive exact outstanding by period and receipt for DueCut and matched verified contributions.

# Does not own

This file does not own service enactment, enforcement, payments, grants, Accounting recognition or Ledger posting.

# Invariants

No collection or joining across unrelated employer scopes

# Integration

~~~text
Scoped DueCut and matched verified contributions
   ↓
Derive exact outstanding by period and receipt
   ↓
Authorized contribution arrears review
~~~

# Scalability

Page indexed contribution arrears records at a frozen owner cut within request budgets.

# Determinism

Freeze exact identifiers, original operation digest, and approved evidence revisions.

# Resource safety

Enforce current Book and reader purpose before dereferencing; disclose only allowed evidence.

# Errors

EvidenceMissing or ScopeConflict preserves prior contribution arrears status and immutable history.

# Serialization

Versioned scope, DueCut and matched verified contributions, recorded cut and independent qualification flags.

# Testing

**Proposed; NotRun.** 100 due less80 verified equals20.
