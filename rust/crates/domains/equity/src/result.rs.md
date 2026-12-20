<!-- Expose independent reported states; planned design only, no implementation claimed. -->

# Ownership

This file owns expose independent reported states for ActionRef, DecisionStatus and receipt refs.

# Does not own

This file does not own rights enactment, cash execution, Accounting recognition or Ledger posting.

# Invariants

Prepared, approved, posted and settled are separate statuses

# Integration

~~~text
Scoped ActionRef, DecisionStatus and receipt refs
   ↓
Expose independent reported states
   ↓
Authorized result review
~~~

# Scalability

Index scoped result by immutable cut and bound page size by caller budget.

# Determinism

Freeze canonical identities and owner evidence revisions; keep historical scope stable.

# Resource safety

Check disclosure scope before dereferencing sources; no foreign record details in refusal.

# Errors

EvidenceMissing or ScopeConflict retains previous result state.

# Serialization

Versioned scope, ActionRef, DecisionStatus and receipt refs, observed cut and independent qualification status.

# Testing

**Proposed; NotRun.** Report approval without posting receipt does not equal posted.
