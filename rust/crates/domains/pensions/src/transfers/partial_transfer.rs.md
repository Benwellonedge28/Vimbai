<!-- Protect exact partial transfer evidence state; planned design only, no implementation claimed. -->

# Ownership

This file owns protect exact partial transfer evidence state for ProposedExtent and independently qualified outcome.

# Does not own

This file does not own rights issuance, payments, clinical activities, equipment control or Ledger posting.

# Invariants

Approval of part does not imply settlement for all

# Integration

~~~text
Scoped ProposedExtent and independently qualified outcome
   ↓
Protect exact partial transfer evidence state
   ↓
Authorized partial transfer review
~~~

# Scalability

Index scoped partial transfer at recorded owner cut with bounded cursor pages.

# Determinism

Freeze exact scope, evidence versions and original recorded sequence to reproduce view.

# Resource safety

Check authorization before retrieving owner evidence; hide foreign records.

# Errors

EvidenceMissing or ScopeConflict preserves existing partial transfer and history.

# Serialization

Versioned scope, ProposedExtent and independently qualified outcome, evidence cut and explicit qualification status.

# Testing

**Proposed; NotRun.** Acknowledged partial USD500 remains not settled.
