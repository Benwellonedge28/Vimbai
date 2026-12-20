<!-- Read risk with policy edition valid at requested cut; planned design only, no implementation claimed. -->

# Ownership

This file owns read risk with policy edition valid at requested cut for Book, risk scope and cutoff.

# Does not own

This file does not own rights issuance, payments, clinical activities, equipment control or Ledger posting.

# Invariants

Policy not chosen by display label or latest cross-Book default

# Integration

~~~text
Scoped Book, risk scope and cutoff
   ↓
Read risk with policy edition valid at requested cut
   ↓
Authorized risk as of review
~~~

# Scalability

Index scoped risk as of at recorded owner cut with bounded cursor pages.

# Determinism

Freeze exact scope, evidence versions and original recorded sequence to reproduce view.

# Resource safety

Check authorization before retrieving owner evidence; hide foreign records.

# Errors

EvidenceMissing or ScopeConflict preserves existing risk as of and history.

# Serialization

Versioned scope, Book, risk scope and cutoff, evidence cut and explicit qualification status.

# Testing

**Proposed; NotRun.** Both thresholds remain separately reproducible.
