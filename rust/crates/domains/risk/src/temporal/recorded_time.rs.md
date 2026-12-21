<!-- Freeze authoritative recorded cutoff; planned design only, no implementation claimed. -->

# Ownership

This file owns freeze authoritative recorded cutoff for RecordedVersion, owner scope and event reference.

# Does not own

This file does not own rights issuance, payments, clinical activities, equipment control or Ledger posting.

# Invariants

Do not use device clock to rewrite historical evidence

# Integration

~~~text
Scoped RecordedVersion, owner scope and event reference
   ↓
Freeze authoritative recorded cutoff
   ↓
Authorized recorded time review
~~~

# Scalability

Index scoped recorded time at recorded owner cut with bounded cursor pages.

# Determinism

Freeze exact scope, evidence versions and original recorded sequence to reproduce view.

# Resource safety

Check authorization before retrieving owner evidence; hide foreign records.

# Errors

EvidenceMissing or ScopeConflict preserves existing recorded time and history.

# Serialization

Versioned scope, RecordedVersion, owner scope and event reference, evidence cut and explicit qualification status.

# Testing

**Proposed; NotRun.** Changed source links fail mapping at same cut.
