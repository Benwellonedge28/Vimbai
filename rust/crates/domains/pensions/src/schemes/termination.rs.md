<!-- Keep scheme lifecycle and settled benefits separate; planned design only, no implementation claimed. -->

# Ownership

This file owns keep scheme lifecycle and settled benefits separate for TerminationRef, approved benefit balance and observed receipts.

# Does not own

This file does not own rights issuance, payments, clinical activities, equipment control or Ledger posting.

# Invariants

Terminated does not prove benefit paid

# Integration

~~~text
Scoped TerminationRef, approved benefit balance and observed receipts
   ↓
Keep scheme lifecycle and settled benefits separate
   ↓
Authorized termination review
~~~

# Scalability

Index scoped termination at recorded owner cut with bounded cursor pages.

# Determinism

Freeze exact scope, evidence versions and original recorded sequence to reproduce view.

# Resource safety

Check authorization before retrieving owner evidence; hide foreign records.

# Errors

EvidenceMissing or ScopeConflict preserves existing termination and history.

# Serialization

Versioned scope, TerminationRef, approved benefit balance and observed receipts, evidence cut and explicit qualification status.

# Testing

**Proposed; NotRun.** 60 approved with 40 observed leaves20.
