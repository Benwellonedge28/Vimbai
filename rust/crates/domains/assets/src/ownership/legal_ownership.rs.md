<!-- Keep documentary title evidence separate; planned design only, no implementation claimed. -->

# Ownership

This file owns keep documentary title evidence separate for AssetId, TitleDocumentRef and edition.

# Does not own

This file does not own title execution, physical operation, payments, Accounting recognition or Ledger posting.

# Invariants

No legal conclusion from name or serial alone

# Integration

~~~text
Scoped AssetId, TitleDocumentRef and edition
   ↓
Keep documentary title evidence separate
   ↓
Authorized legal ownership review
~~~

# Scalability

Page scoped legal ownership under a stable evidence cut within request budgets.

# Determinism

Freeze scoped evidence IDs and source editions; preserve original effective and recorded history.

# Resource safety

Check Book and recipient authority before dereferencing sources; reveal only authorized evidence.

# Errors

MissingEvidence or RevisionConflict preserves previous legal ownership unchanged.

# Serialization

Versioned scope, AssetId, TitleDocumentRef and edition, recorded cut, and distinct qualification status.

# Testing

**Proposed; NotRun.** Owned and leased same serial distinguished without inferred transfer.
