<!-- Apply named evidence edition only; planned design only, no implementation claimed. -->

# Ownership

This file owns apply named evidence edition only for AccountingPolicyRef, EvidenceSet and probability status.

# Does not own

This file does not own cash execution, physical control, Accounting recognition or Ledger posting.

# Invariants

Unknown evidence cannot silently default to true

# Integration

~~~text
Scoped AccountingPolicyRef, EvidenceSet and probability status
   ↓
Apply named evidence edition only
   ↓
Authorized policy application view
~~~

# Scalability

Page scoped policy application with explicit budget and fixed evidence cutoff.

# Determinism

Freeze exact identifiers, owner versions and original digest before comparing evidence.

# Resource safety

Require current authorization to dereference scoped records; avoid foreign disclosures.

# Errors

EvidenceMissing or RevisionConflict preserves prior policy application and scoped history.

# Serialization

Versioned scope, AccountingPolicyRef, EvidenceSet and probability status, observation provenance and explicit outcome status.

# Testing

**Proposed; NotRun.** Omitted probability keeps qualification blocked independently of legacy.
