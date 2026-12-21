<!-- Keep due and received distinct at cut; planned design only, no implementation claimed. -->

# Ownership

This file owns keep due and received distinct at cut for PledgeCut, due dates and verified receipt owner ref.

# Does not own

This file does not own rights enactment, cash execution, Accounting recognition or Ledger posting.

# Invariants

Due date alone cannot issue receipt

# Integration

~~~text
Scoped PledgeCut, due dates and verified receipt owner ref
   ↓
Keep due and received distinct at cut
   ↓
Authorized pledge report review
~~~

# Scalability

Index scoped pledge report by immutable cut and bound page size by caller budget.

# Determinism

Freeze canonical identities and owner evidence revisions; keep historical scope stable.

# Resource safety

Check disclosure scope before dereferencing sources; no foreign record details in refusal.

# Errors

EvidenceMissing or ScopeConflict retains previous pledge report state.

# Serialization

Versioned scope, PledgeCut, due dates and verified receipt owner ref, observed cut and independent qualification status.

# Testing

**Proposed; NotRun.** Due USD100 with no receipt shows USD0 verified.
