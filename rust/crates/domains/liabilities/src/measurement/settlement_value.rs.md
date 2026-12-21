<!-- Distinguish proposed settlement measurement from cash; planned design only, no implementation claimed. -->

# Ownership

This file owns distinguish proposed settlement measurement from cash for SettlementBasis, receipt scope and allocation status.

# Does not own

This file does not own cash execution, physical control, Accounting recognition or Ledger posting.

# Invariants

Pricing estimate cannot confirm external payment

# Integration

~~~text
Scoped SettlementBasis, receipt scope and allocation status
   ↓
Distinguish proposed settlement measurement from cash
   ↓
Authorized settlement value view
~~~

# Scalability

Page scoped settlement value with explicit budget and fixed evidence cutoff.

# Determinism

Freeze exact identifiers, owner versions and original digest before comparing evidence.

# Resource safety

Require current authorization to dereference scoped records; avoid foreign disclosures.

# Errors

EvidenceMissing or RevisionConflict preserves prior settlement value and scoped history.

# Serialization

Versioned scope, SettlementBasis, receipt scope and allocation status, observation provenance and explicit outcome status.

# Testing

**Proposed; NotRun.** USD240 observed with no qualified allocation leaves components unapplied.
