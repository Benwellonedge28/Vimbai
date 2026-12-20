<!-- Forward scoped accounting evidence only; planned design only, no implementation claimed. -->

# Ownership

This file owns forward scoped accounting evidence only for ReceiptEvidenceRef, ScopeRef and original AccountingOpId.

# Does not own

This file does not own rights issuance, cash execution, Ledger posting or access grants.

# Invariants

Receipt observation does not become posted by forwarding

# Integration

~~~text
Scoped ReceiptEvidenceRef, ScopeRef and original AccountingOpId
   ↓
Forward scoped accounting evidence only
   ↓
Authorized accounting provider review
~~~

# Scalability

Index scoped accounting provider at a fixed owner cut and use bounded, restorable pages.

# Determinism

Freeze stable scoped identifiers, evidence revisions and original operation digest.

# Resource safety

Verify Book and source authority before joining; do not disclose unrelated records.

# Errors

EvidenceMissing or RevisionConflict retains prior accounting provider unchanged.

# Serialization

Versioned scope, ReceiptEvidenceRef, ScopeRef and original AccountingOpId, recorded cut and explicit qualification outcome.

# Testing

**Proposed; NotRun.** Unknown posting resolves original owner operation, not a retry with fresh ID.
