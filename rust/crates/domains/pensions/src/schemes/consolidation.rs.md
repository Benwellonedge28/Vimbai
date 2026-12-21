<!-- Evaluate source mapping individually before consolidation; planned design only, no implementation claimed. -->

# Ownership

This file owns evaluate source mapping individually before consolidation for SchemeCuts and exact MemberIdentityMap.

# Does not own

This file does not own rights issuance, payments, clinical activities, equipment control or Ledger posting.

# Invariants

Same totals not evidence of same member links

# Integration

~~~text
Scoped SchemeCuts and exact MemberIdentityMap
   ↓
Evaluate source mapping individually before consolidation
   ↓
Authorized consolidation review
~~~

# Scalability

Index scoped consolidation at recorded owner cut with bounded cursor pages.

# Determinism

Freeze exact scope, evidence versions and original recorded sequence to reproduce view.

# Resource safety

Check authorization before retrieving owner evidence; hide foreign records.

# Errors

EvidenceMissing or ScopeConflict preserves existing consolidation and history.

# Serialization

Versioned scope, SchemeCuts and exact MemberIdentityMap, evidence cut and explicit qualification status.

# Testing

**Proposed; NotRun.** Swapped member balances prevent candidate consolidation.
