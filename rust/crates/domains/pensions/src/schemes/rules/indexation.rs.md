<!-- Version benefit adjustment basis independently; planned design only, no implementation claimed. -->

# Ownership

This file owns version benefit adjustment basis independently for IndexationRevision, reported basis and prior award.

# Does not own

This file does not own rights issuance, payments, clinical activities, equipment control or Ledger posting.

# Invariants

Projection not approved or settled amount

# Integration

~~~text
Scoped IndexationRevision, reported basis and prior award
   ↓
Version benefit adjustment basis independently
   ↓
Authorized indexation review
~~~

# Scalability

Index scoped indexation at recorded owner cut with bounded cursor pages.

# Determinism

Freeze exact scope, evidence versions and original recorded sequence to reproduce view.

# Resource safety

Check authorization before retrieving owner evidence; hide foreign records.

# Errors

EvidenceMissing or ScopeConflict preserves existing indexation and history.

# Serialization

Versioned scope, IndexationRevision, reported basis and prior award, evidence cut and explicit qualification status.

# Testing

**Proposed; NotRun.** Existing60 award not implicitly paid when model changes.
