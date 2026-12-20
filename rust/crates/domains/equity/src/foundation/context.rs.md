<!-- Separate register workflow from access grant; planned design only, no implementation claimed. -->

# Ownership

This file owns separate register workflow from access grant for BookId, IssuerRef and role proof.

# Does not own

This file does not own rights issuance, cash execution, Ledger posting or access grants.

# Invariants

A draft equity context must not bind a membership grant

# Integration

~~~text
Scoped BookId, IssuerRef and role proof
   ↓
Separate register workflow from access grant
   ↓
Authorized context review
~~~

# Scalability

Index scoped context at a fixed owner cut and use bounded, restorable pages.

# Determinism

Freeze stable scoped identifiers, evidence revisions and original operation digest.

# Resource safety

Verify Book and source authority before joining; do not disclose unrelated records.

# Errors

EvidenceMissing or RevisionConflict retains prior context unchanged.

# Serialization

Versioned scope, BookId, IssuerRef and role proof, recorded cut and explicit qualification outcome.

# Testing

**Proposed; NotRun.** Proposed holder change remains unqualified without access change.
