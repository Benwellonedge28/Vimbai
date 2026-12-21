<!-- Qualify versioned classification selection; planned design only, no implementation claimed. -->

# Ownership

This file owns qualify versioned classification selection for RuleRef, AssetCut and classification result.

# Does not own

This file does not own physical handling, cash execution, Accounting recognition, or Ledger posting.

# Invariants

Only matching Book and policy may assign a candidate

# Integration

~~~text
Scoped RuleRef, AssetCut and classification result
   ↓
Qualify versioned classification selection
   ↓
Authorized classification rules view
~~~

# Scalability

Index scoped classification rules and use bounded cursor pages at a fixed owner cut.

# Determinism

Freeze exact scoped identity, source edition, and original operation digest.

# Resource safety

Recheck Book authority before dereferencing sources; disclose only qualified evidence.

# Errors

EvidenceMissing or RevisionConflict leaves previous classification rules unchanged.

# Serialization

Versioned scope, RuleRef, AssetCut and classification result, recorded cut and independently qualified outcome status.

# Testing

**Proposed; NotRun.** Same serial with different qualified use evidence can resolve different classifications.
