<!-- Show missing impact distinctly from zero; planned design only, no implementation claimed. -->

# Ownership

This file owns show missing impact distinctly from zero for ObservationCut, IndicatorRef and available metrics.

# Does not own

This file does not own rights enactment, cash execution, Accounting recognition or Ledger posting.

# Invariants

Approval alone cannot assert metric achieved or donor accepted

# Integration

~~~text
Scoped ObservationCut, IndicatorRef and available metrics
   ↓
Show missing impact distinctly from zero
   ↓
Authorized impact report review
~~~

# Scalability

Index scoped impact report by immutable cut and bound page size by caller budget.

# Determinism

Freeze canonical identities and owner evidence revisions; keep historical scope stable.

# Resource safety

Check disclosure scope before dereferencing sources; no foreign record details in refusal.

# Errors

EvidenceMissing or ScopeConflict retains previous impact report state.

# Serialization

Versioned scope, ObservationCut, IndicatorRef and available metrics, observed cut and independent qualification status.

# Testing

**Proposed; NotRun.** Empty observation list does not render zero impact.
