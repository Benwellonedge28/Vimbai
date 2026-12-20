<!-- Link historical communication without sending; planned design only, no implementation claimed. -->

# Ownership

This file owns link historical communication without sending for CommunicationRef, recipient grant and report proof.

# Does not own

This file does not own rights issuance, payments, clinical activities, equipment control or Ledger posting.

# Invariants

Prior record is not approval to contact or release

# Integration

~~~text
Scoped CommunicationRef, recipient grant and report proof
   ↓
Link historical communication without sending
   ↓
Authorized communication reference review
~~~

# Scalability

Index scoped communication reference at recorded owner cut with bounded cursor pages.

# Determinism

Freeze exact scope, evidence versions and original recorded sequence to reproduce view.

# Resource safety

Check authorization before retrieving owner evidence; hide foreign records.

# Errors

EvidenceMissing or ScopeConflict preserves existing communication reference and history.

# Serialization

Versioned scope, CommunicationRef, recipient grant and report proof, evidence cut and explicit qualification status.

# Testing

**Proposed; NotRun.** Unapproved report request exposes neither artifact nor send state.
