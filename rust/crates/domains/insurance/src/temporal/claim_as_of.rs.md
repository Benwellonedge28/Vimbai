<!-- Freeze claim-stage reporting at one cutoff; planned design only, no implementation claimed. -->

# Ownership

This file owns freeze claim-stage reporting at one cutoff for ClaimCut, approvals and receipt cutoff.

# Does not own

This file does not own rights issuance, payments, clinical activities, equipment control or Ledger posting.

# Invariants

Never mix later payment evidence into earlier outstanding

# Integration

~~~text
Scoped ClaimCut, approvals and receipt cutoff
   ↓
Freeze claim-stage reporting at one cutoff
   ↓
Authorized claim as of review
~~~

# Scalability

Index scoped claim as of at recorded owner cut with bounded cursor pages.

# Determinism

Freeze exact scope, evidence versions and original recorded sequence to reproduce view.

# Resource safety

Check authorization before retrieving owner evidence; hide foreign records.

# Errors

EvidenceMissing or ScopeConflict preserves existing claim as of and history.

# Serialization

Versioned scope, ClaimCut, approvals and receipt cutoff, evidence cut and explicit qualification status.

# Testing

**Proposed; NotRun.** Before receipt outstanding80; after30 observed outstanding50.
