<!-- Retain service overlap qualification before considering vesting; planned design only, no implementation claimed. -->

# Ownership

This file owns retain service overlap qualification before considering vesting for VestingTermsRef, credits and unresolved intervals.

# Does not own

This file does not own rights issuance, payments, clinical activities, equipment control or Ledger posting.

# Invariants

Overlapping inputs not silently counted

# Integration

~~~text
Scoped VestingTermsRef, credits and unresolved intervals
   ↓
Retain service overlap qualification before considering vesting
   ↓
Authorized vesting review
~~~

# Scalability

Index scoped vesting at recorded owner cut with bounded cursor pages.

# Determinism

Freeze exact scope, evidence versions and original recorded sequence to reproduce view.

# Resource safety

Check authorization before retrieving owner evidence; hide foreign records.

# Errors

EvidenceMissing or ScopeConflict preserves existing vesting and history.

# Serialization

Versioned scope, VestingTermsRef, credits and unresolved intervals, evidence cut and explicit qualification status.

# Testing

**Proposed; NotRun.** Amendment requires overlap review before new award.
