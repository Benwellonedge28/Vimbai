<!-- Preserve member identity independently of balance; planned design only, no implementation claimed. -->

# Ownership

This file owns preserve member identity independently of balance for MemberKey, scheme edition and source mapping.

# Does not own

This file does not own rights grants, payment execution, physical operation, Accounting recognition or Ledger posting.

# Invariants

Equal totals insufficient to qualify identity migration

# Integration

~~~text
Scoped MemberKey, scheme edition and source mapping
   ↓
Preserve member identity independently of balance
   ↓
Authorized member review
~~~

# Scalability

Use indexed scoped member reads with bounded page resources at a frozen cut.

# Determinism

Freeze effect scope and canonical source edition; original inputs reproduce present result.

# Resource safety

Check audience grant before cross-record retrieval and suppress foreign record details.

# Errors

EvidenceMissing or RevisionConflict preserves prior member and history.

# Serialization

Versioned scope, MemberKey, scheme edition and source mapping, evidence cut and explicit qualification state.

# Testing

**Proposed; NotRun.** Two swapped balances block activation.
