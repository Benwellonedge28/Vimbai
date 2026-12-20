<!-- Describe precise mismatched identities; planned design only, no implementation claimed. -->

# Ownership

This file owns describe precise mismatched identities for ExpectedMap, observed map and discrepancy code.

# Does not own

This file does not own payment execution, physical control, Accounting recognition or Ledger posting.

# Invariants

Report same-total mismatch as material lineage failure

# Integration

~~~text
Scoped ExpectedMap, observed map and discrepancy code
   ↓
Describe precise mismatched identities
   ↓
Authorized discrepancy view
~~~

# Scalability

Use bounded pages and a scoped discrepancy index pinned to the requested cutoff.

# Determinism

Freeze exact identities, authority and source editions; preserve original operation semantics.

# Resource safety

Check current reader authorization and each evidence scope before dereferencing.

# Errors

EvidenceMissing or RevisionConflict retains original discrepancy unchanged.

# Serialization

Versioned scope, ExpectedMap, observed map and discrepancy code, provenance and disjoint qualification status.

# Testing

**Proposed; NotRun.** Component swap identified separately from amount discrepancy.
