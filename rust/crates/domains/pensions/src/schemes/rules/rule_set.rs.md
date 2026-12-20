<!-- Freeze applicable eligibility terms per assessment; planned design only, no implementation claimed. -->

# Ownership

This file owns freeze applicable eligibility terms per assessment for RuleSetEdition, ServiceCut and qualified source refs.

# Does not own

This file does not own rights issuance, payments, clinical activities, equipment control or Ledger posting.

# Invariants

Overlapping time requires separate authorized coordination

# Integration

~~~text
Scoped RuleSetEdition, ServiceCut and qualified source refs
   ↓
Freeze applicable eligibility terms per assessment
   ↓
Authorized rule set review
~~~

# Scalability

Index scoped rule set at recorded owner cut with bounded cursor pages.

# Determinism

Freeze exact scope, evidence versions and original recorded sequence to reproduce view.

# Resource safety

Check authorization before retrieving owner evidence; hide foreign records.

# Errors

EvidenceMissing or ScopeConflict preserves existing rule set and history.

# Serialization

Versioned scope, RuleSetEdition, ServiceCut and qualified source refs, evidence cut and explicit qualification status.

# Testing

**Proposed; NotRun.** Employment correction does not silently double service.
