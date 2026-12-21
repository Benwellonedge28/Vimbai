<!-- Render qualified document status separately; planned design only, no implementation claimed. -->

# Ownership

This file owns render qualified document status separately for CertificateRef and independently verified binding.

# Does not own

This file does not own payment execution, rights grants, Ledger posting or physical operations.

# Invariants

Document rendering does not confer coverage

# Integration

~~~text
Scoped CertificateRef and independently verified binding
   ↓
Render qualified document status separately
   ↓
Authorized certificate review
~~~

# Scalability

Index scoped certificate at fixed evidence cut with bounded cursor reads.

# Determinism

Freeze exact scoped identifiers and source editions before deciding qualification.

# Resource safety

Verify current authorized purpose and redact foreign scope details.

# Errors

MissingEvidence or ScopeConflict leaves original certificate state unchanged.

# Serialization

Versioned scope, CertificateRef and independently verified binding, evidence cut and disjoint qualification status.

# Testing

**Proposed; NotRun.** Draft certificate remains draft with quoted USD100.
