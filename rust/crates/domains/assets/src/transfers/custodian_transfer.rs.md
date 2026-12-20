<!-- Read custody change apart from ownership; planned design only, no implementation claimed. -->

# Ownership

This file owns read custody change apart from ownership for CustodianRefs and AssetScope.

# Does not own

This file does not own title execution, physical operation, payments, Accounting recognition or Ledger posting.

# Invariants

Custodian evidence is not a title transfer

# Integration

~~~text
Scoped CustodianRefs and AssetScope
   ↓
Read custody change apart from ownership
   ↓
Authorized custodian transfer review
~~~

# Scalability

Page scoped custodian transfer under a stable evidence cut within request budgets.

# Determinism

Freeze scoped evidence IDs and source editions; preserve original effective and recorded history.

# Resource safety

Check Book and recipient authority before dereferencing sources; reveal only authorized evidence.

# Errors

MissingEvidence or RevisionConflict preserves previous custodian transfer unchanged.

# Serialization

Versioned scope, CustodianRefs and AssetScope, recorded cut, and distinct qualification status.

# Testing

**Proposed; NotRun.** Leased and owned same serial retain separate title facts.
