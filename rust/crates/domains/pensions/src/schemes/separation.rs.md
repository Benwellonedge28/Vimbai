<!-- Retain independently attributed balances in candidate mapping; planned design only, no implementation claimed. -->

# Ownership

This file owns retain independently attributed balances in candidate mapping for SourceScheme, target member references and proof cut.

# Does not own

This file does not own rights issuance, payments, clinical activities, equipment control or Ledger posting.

# Invariants

No default equal distribution of unsourced positions

# Integration

~~~text
Scoped SourceScheme, target member references and proof cut
   ↓
Retain independently attributed balances in candidate mapping
   ↓
Authorized separation review
~~~

# Scalability

Index scoped separation at recorded owner cut with bounded cursor pages.

# Determinism

Freeze exact scope, evidence versions and original recorded sequence to reproduce view.

# Resource safety

Check authorization before retrieving owner evidence; hide foreign records.

# Errors

EvidenceMissing or ScopeConflict preserves existing separation and history.

# Serialization

Versioned scope, SourceScheme, target member references and proof cut, evidence cut and explicit qualification status.

# Testing

**Proposed; NotRun.** Same total with ambiguous member links held unresolved.
