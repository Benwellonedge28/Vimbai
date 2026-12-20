<!-- Retain review adjudication history; planned design only, no implementation claimed. -->

# Ownership

This file owns retain review adjudication history for ComplaintOpId, source resolution and receipt.

# Does not own

This file does not own rights issuance, payments, clinical activities, equipment control or Ledger posting.

# Invariants

Replay identifies prior result and never duplicates review

# Integration

~~~text
Scoped ComplaintOpId, source resolution and receipt
   ↓
Retain review adjudication history
   ↓
Authorized complaint resolution review
~~~

# Scalability

Index scoped complaint resolution at recorded owner cut with bounded cursor pages.

# Determinism

Freeze exact scope, evidence versions and original recorded sequence to reproduce view.

# Resource safety

Check authorization before retrieving owner evidence; hide foreign records.

# Errors

EvidenceMissing or ScopeConflict preserves existing complaint resolution and history.

# Serialization

Versioned scope, ComplaintOpId, source resolution and receipt, evidence cut and explicit qualification status.

# Testing

**Proposed; NotRun.** Lost response yields same original outcome.
