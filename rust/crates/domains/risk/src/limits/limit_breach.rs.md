<!-- Treat breach observation as review evidence only; planned design only, no implementation claimed. -->

# Ownership

This file owns treat breach observation as review evidence only for ObservedExposure, comparison scope and owner result.

# Does not own

This file does not own rights issuance, payments, clinical activities, equipment control or Ledger posting.

# Invariants

Reviewed signal not qualified treatment or permanent penalty

# Integration

~~~text
Scoped ObservedExposure, comparison scope and owner result
   ↓
Treat breach observation as review evidence only
   ↓
Authorized limit breach review
~~~

# Scalability

Index scoped limit breach at recorded owner cut with bounded cursor pages.

# Determinism

Freeze exact scope, evidence versions and original recorded sequence to reproduce view.

# Resource safety

Check authorization before retrieving owner evidence; hide foreign records.

# Errors

EvidenceMissing or ScopeConflict preserves existing limit breach and history.

# Serialization

Versioned scope, ObservedExposure, comparison scope and owner result, evidence cut and explicit qualification status.

# Testing

**Proposed; NotRun.** No owner decision leaves case open.
