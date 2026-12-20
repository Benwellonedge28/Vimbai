<!-- Reconstruct applicable scope using original rule edition; planned design only, no implementation claimed. -->

# Ownership

This file owns reconstruct applicable scope using original rule edition for ProgrammeCut and RuleEditionRef.

# Does not own

This file does not own rights issuance, payments, clinical activities, equipment control or Ledger posting.

# Invariants

Do not swap to latest coordinating rule silently

# Integration

~~~text
Scoped ProgrammeCut and RuleEditionRef
   ↓
Reconstruct applicable scope using original rule edition
   ↓
Authorized historical rules review
~~~

# Scalability

Index scoped historical rules at recorded owner cut with bounded cursor pages.

# Determinism

Freeze exact scope, evidence versions and original recorded sequence to reproduce view.

# Resource safety

Check authorization before retrieving owner evidence; hide foreign records.

# Errors

EvidenceMissing or ScopeConflict preserves existing historical rules and history.

# Serialization

Versioned scope, ProgrammeCut and RuleEditionRef, evidence cut and explicit qualification status.

# Testing

**Proposed; NotRun.** Historical two sourced intervals remain unchanged.
