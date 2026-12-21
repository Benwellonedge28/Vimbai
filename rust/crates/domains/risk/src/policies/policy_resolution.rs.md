<!-- Resolve only one current scoped approved threshold; planned design only, no implementation claimed. -->

# Ownership

This file owns resolve only one current scoped approved threshold for Book, policy scope and effective cut.

# Does not own

This file does not own rights issuance, payments, clinical activities, equipment control or Ledger posting.

# Invariants

Ambiguous policy never silently replaced by nearest

# Integration

~~~text
Scoped Book, policy scope and effective cut
   ↓
Resolve only one current scoped approved threshold
   ↓
Authorized policy resolution review
~~~

# Scalability

Index scoped policy resolution at recorded owner cut with bounded cursor pages.

# Determinism

Freeze exact scope, evidence versions and original recorded sequence to reproduce view.

# Resource safety

Check authorization before retrieving owner evidence; hide foreign records.

# Errors

EvidenceMissing or ScopeConflict preserves existing policy resolution and history.

# Serialization

Versioned scope, Book, policy scope and effective cut, evidence cut and explicit qualification status.

# Testing

**Proposed; NotRun.** Other Book's valid policy does not establish local threshold.
