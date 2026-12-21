<!-- Pin historical inputs and original effects; planned design only, no implementation claimed. -->

# Ownership

This file owns pin historical inputs and original effects for ImportCut, owner source map and operation receipt.

# Does not own

This file does not own payment execution, physical control, Accounting recognition or Ledger posting.

# Invariants

Replay source record once; don't create successor effects

# Integration

~~~text
Scoped ImportCut, owner source map and operation receipt
   ↓
Pin historical inputs and original effects
   ↓
Authorized historical import view
~~~

# Scalability

Use bounded pages and a scoped historical import index pinned to the requested cutoff.

# Determinism

Freeze exact identities, authority and source editions; preserve original operation semantics.

# Resource safety

Check current reader authorization and each evidence scope before dereferencing.

# Errors

EvidenceMissing or RevisionConflict retains original historical import unchanged.

# Serialization

Versioned scope, ImportCut, owner source map and operation receipt, provenance and disjoint qualification status.

# Testing

**Proposed; NotRun.** Original IDs and component edges preserved exactly.
