<!-- Preserve residue without automatically refunding; planned design only, no implementation claimed. -->

# Ownership

This file owns preserve residue without automatically refunding for CandidateExcess, qualified coverage and source receipt.

# Does not own

This file does not own cash execution, physical control, Accounting recognition or Ledger posting.

# Invariants

Unapplied money is an observation, not a transfer or future credit

# Integration

~~~text
Scoped CandidateExcess, qualified coverage and source receipt
   ↓
Preserve residue without automatically refunding
   ↓
Authorized overpayment view
~~~

# Scalability

Page scoped overpayment with explicit budget and fixed evidence cutoff.

# Determinism

Freeze exact identifiers, owner versions and original digest before comparing evidence.

# Resource safety

Require current authorization to dereference scoped records; avoid foreign disclosures.

# Errors

EvidenceMissing or RevisionConflict preserves prior overpayment and scoped history.

# Serialization

Versioned scope, CandidateExcess, qualified coverage and source receipt, observation provenance and explicit outcome status.

# Testing

**Proposed; NotRun.** Unmatched receipt keeps amounts unchanged until qualified.
