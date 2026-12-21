<!-- Track conflicting occurrence dates explicitly; planned design only, no implementation claimed. -->

# Ownership

This file owns track conflicting occurrence dates explicitly for OccurrenceRef, source timeline and resolution status.

# Does not own

This file does not own rights issuance, payments, clinical activities, equipment control or Ledger posting.

# Invariants

Do not choose unsupported source by arrival order

# Integration

~~~text
Scoped OccurrenceRef, source timeline and resolution status
   ↓
Track conflicting occurrence dates explicitly
   ↓
Authorized occurrence time review
~~~

# Scalability

Index scoped occurrence time at recorded owner cut with bounded cursor pages.

# Determinism

Freeze exact scope, evidence versions and original recorded sequence to reproduce view.

# Resource safety

Check authorization before retrieving owner evidence; hide foreign records.

# Errors

EvidenceMissing or ScopeConflict preserves existing occurrence time and history.

# Serialization

Versioned scope, OccurrenceRef, source timeline and resolution status, evidence cut and explicit qualification status.

# Testing

**Proposed; NotRun.** Opposite trigger observations retain named times.
