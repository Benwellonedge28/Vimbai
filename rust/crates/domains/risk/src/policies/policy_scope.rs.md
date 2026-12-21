<!-- Match exact intended policy context; planned design only, no implementation claimed. -->

# Ownership

This file owns match exact intended policy context for ScopeKey, PolicyRef and grant proof.

# Does not own

This file does not own rights issuance, payments, clinical activities, equipment control or Ledger posting.

# Invariants

Scope mismatch stays blocked even equal risk count

# Integration

~~~text
Scoped ScopeKey, PolicyRef and grant proof
   ↓
Match exact intended policy context
   ↓
Authorized policy scope review
~~~

# Scalability

Index scoped policy scope at recorded owner cut with bounded cursor pages.

# Determinism

Freeze exact scope, evidence versions and original recorded sequence to reproduce view.

# Resource safety

Check authorization before retrieving owner evidence; hide foreign records.

# Errors

EvidenceMissing or ScopeConflict preserves existing policy scope and history.

# Serialization

Versioned scope, ScopeKey, PolicyRef and grant proof, evidence cut and explicit qualification status.

# Testing

**Proposed; NotRun.** One Book's scope cannot qualify another.
