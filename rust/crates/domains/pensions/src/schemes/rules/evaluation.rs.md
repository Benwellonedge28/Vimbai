<!-- Evaluate candidate service independently of awards; planned design only, no implementation claimed. -->

# Ownership

This file owns evaluate candidate service independently of awards for RuleRev, qualified periods and overlap findings.

# Does not own

This file does not own rights issuance, payments, clinical activities, equipment control or Ledger posting.

# Invariants

A candidate is not a committed benefit

# Integration

~~~text
Scoped RuleRev, qualified periods and overlap findings
   ↓
Evaluate candidate service independently of awards
   ↓
Authorized evaluation review
~~~

# Scalability

Index scoped evaluation at recorded owner cut with bounded cursor pages.

# Determinism

Freeze exact scope, evidence versions and original recorded sequence to reproduce view.

# Resource safety

Check authorization before retrieving owner evidence; hide foreign records.

# Errors

EvidenceMissing or ScopeConflict preserves existing evaluation and history.

# Serialization

Versioned scope, RuleRev, qualified periods and overlap findings, evidence cut and explicit qualification status.

# Testing

**Proposed; NotRun.** Corrected overlap remains separate and does not double.
