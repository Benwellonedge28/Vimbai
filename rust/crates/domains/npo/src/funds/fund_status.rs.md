<!-- Keep migration candidate distinct from active fund; planned design only, no implementation claimed. -->

# Ownership

This file owns keep migration candidate distinct from active fund for FundId, MigrationState and qualification receipt.

# Does not own

This file does not own rights issuance, cash execution, Ledger posting or access grants.

# Invariants

Equal counts cannot activate mismatched restrictions

# Integration

~~~text
Scoped FundId, MigrationState and qualification receipt
   ↓
Keep migration candidate distinct from active fund
   ↓
Authorized fund status review
~~~

# Scalability

Index scoped fund status at a fixed owner cut and use bounded, restorable pages.

# Determinism

Freeze stable scoped identifiers, evidence revisions and original operation digest.

# Resource safety

Verify Book and source authority before joining; do not disclose unrelated records.

# Errors

EvidenceMissing or RevisionConflict retains prior fund status unchanged.

# Serialization

Versioned scope, FundId, MigrationState and qualification receipt, recorded cut and explicit qualification outcome.

# Testing

**Proposed; NotRun.** Changed restriction leaves prior active fund unchanged.
