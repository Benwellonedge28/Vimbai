<!-- Resolve precedence between qualified programme terms; planned design only, no implementation claimed. -->

# Ownership

This file owns resolve precedence between qualified programme terms for PolicyRuleSet, programme pair and scope.

# Does not own

This file does not own rights issuance, payments, clinical activities, equipment control or Ledger posting.

# Invariants

Unresolved overlap cannot default to summing both

# Integration

~~~text
Scoped PolicyRuleSet, programme pair and scope
   ↓
Resolve precedence between qualified programme terms
   ↓
Authorized precedence review
~~~

# Scalability

Index scoped precedence at recorded owner cut with bounded cursor pages.

# Determinism

Freeze exact scope, evidence versions and original recorded sequence to reproduce view.

# Resource safety

Check authorization before retrieving owner evidence; hide foreign records.

# Errors

EvidenceMissing or ScopeConflict preserves existing precedence and history.

# Serialization

Versioned scope, PolicyRuleSet, programme pair and scope, evidence cut and explicit qualification status.

# Testing

**Proposed; NotRun.** Two six-month sources not twelve without authority.
