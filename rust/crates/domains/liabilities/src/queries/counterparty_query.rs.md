<!-- Resolve scoped counterparty independently of payables; planned design only, no implementation claimed. -->

# Ownership

This file owns resolve scoped counterparty independently of payables for SupplierId, permitted Book and snapshot.

# Does not own

This file does not own title execution, physical operation, payments, Accounting recognition or Ledger posting.

# Invariants

No matching alias substitution

# Integration

~~~text
Scoped SupplierId, permitted Book and snapshot
   ↓
Resolve scoped counterparty independently of payables
   ↓
Authorized counterparty query review
~~~

# Scalability

Page scoped counterparty query under a stable evidence cut within request budgets.

# Determinism

Freeze scoped evidence IDs and source editions; preserve original effective and recorded history.

# Resource safety

Check Book and recipient authority before dereferencing sources; reveal only authorized evidence.

# Errors

MissingEvidence or RevisionConflict preserves previous counterparty query unchanged.

# Serialization

Versioned scope, SupplierId, permitted Book and snapshot, recorded cut, and distinct qualification status.

# Testing

**Proposed; NotRun.** Different suppliers with equal balances remain separately keyed.
