<!-- Qualify liability import in scoped batches; planned design only, no implementation claimed. -->

# Ownership

This file owns qualify liability import in scoped batches for ImportOp, supplier mapping and checkpoint.

# Does not own

This file does not own physical handling, cash execution, Accounting recognition, or Ledger posting.

# Invariants

Each source needs identity-level acceptance before publication

# Integration

~~~text
Scoped ImportOp, supplier mapping and checkpoint
   ↓
Qualify liability import in scoped batches
   ↓
Authorized bulk registration view
~~~

# Scalability

Index scoped bulk registration and use bounded cursor pages at a fixed owner cut.

# Determinism

Freeze exact scoped identity, source edition, and original operation digest.

# Resource safety

Recheck Book authority before dereferencing sources; disclose only qualified evidence.

# Errors

EvidenceMissing or RevisionConflict leaves previous bulk registration unchanged.

# Serialization

Versioned scope, ImportOp, supplier mapping and checkpoint, recorded cut and independently qualified outcome status.

# Testing

**Proposed; NotRun.** Equal totals cannot qualify swapped supplier bindings.
