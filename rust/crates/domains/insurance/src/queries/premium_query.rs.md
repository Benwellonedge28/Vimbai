<!-- Retrieve selected version without applying repricing; planned design only, no implementation claimed. -->

# Ownership

This file owns retrieve selected version without applying repricing for QuoteId, QuoteVersion and scope.

# Does not own

This file does not own rights issuance, payments, clinical activities, equipment control or Ledger posting.

# Invariants

Selecting latest requires new cutoff, not mutating old

# Integration

~~~text
Scoped QuoteId, QuoteVersion and scope
   ↓
Retrieve selected version without applying repricing
   ↓
Authorized premium query review
~~~

# Scalability

Index scoped premium query at recorded owner cut with bounded cursor pages.

# Determinism

Freeze exact scope, evidence versions and original recorded sequence to reproduce view.

# Resource safety

Check authorization before retrieving owner evidence; hide foreign records.

# Errors

EvidenceMissing or ScopeConflict preserves existing premium query and history.

# Serialization

Versioned scope, QuoteId, QuoteVersion and scope, evidence cut and explicit qualification status.

# Testing

**Proposed; NotRun.** Original100 preserved.
