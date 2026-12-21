<!-- Retain observed timestamp and unavailable time separately; planned design only, no implementation claimed. -->

# Ownership

This file owns retain observed timestamp and unavailable time separately for ObservationRef, occurrence window and recorded cut.

# Does not own

This file does not own rights issuance, payments, clinical activities, equipment control or Ledger posting.

# Invariants

Publication time not substitute for survey observation

# Integration

~~~text
Scoped ObservationRef, occurrence window and recorded cut
   ↓
Retain observed timestamp and unavailable time separately
   ↓
Authorized observation time review
~~~

# Scalability

Index scoped observation time at recorded owner cut with bounded cursor pages.

# Determinism

Freeze exact scope, evidence versions and original recorded sequence to reproduce view.

# Resource safety

Check authorization before retrieving owner evidence; hide foreign records.

# Errors

EvidenceMissing or ScopeConflict preserves existing observation time and history.

# Serialization

Versioned scope, ObservationRef, occurrence window and recorded cut, evidence cut and explicit qualification status.

# Testing

**Proposed; NotRun.** Missing responses still incomplete at cut.
