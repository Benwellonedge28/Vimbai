<!-- Keep subject identity and policy scope paired; planned design only, no implementation claimed. -->

# Ownership

This file owns keep subject identity and policy scope paired for SubjectId and scoped policy link.

# Does not own

This file does not own service enactment, enforcement, payments, grants, Accounting recognition or Ledger posting.

# Invariants

Names cannot resolve foreign object

# Integration

~~~text
Scoped SubjectId and scoped policy link
   ↓
Keep subject identity and policy scope paired
   ↓
Authorized insured subject reference review
~~~

# Scalability

Page indexed insured subject reference records at a frozen owner cut within request budgets.

# Determinism

Freeze exact identifiers, original operation digest, and approved evidence revisions.

# Resource safety

Enforce current Book and reader purpose before dereferencing; disclose only allowed evidence.

# Errors

EvidenceMissing or ScopeConflict preserves prior insured subject reference status and immutable history.

# Serialization

Versioned scope, SubjectId and scoped policy link, recorded cut and independent qualification flags.

# Testing

**Proposed; NotRun.** Foreign ref not disclosed.
