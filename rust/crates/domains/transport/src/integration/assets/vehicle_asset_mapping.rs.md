<!-- Qualify exact composite identity mapping and versions; planned design only, no implementation claimed. -->

# Ownership

This file owns Qualify exact composite identity mapping and versions.

# Does not own

This file does not own Physical operations, equipment control, legal clearance, posting or financial settlement.

# Invariants

Concurrent reassignment cannot overwrite first valid proof

# Integration

~~~text
Independent vehicle and Assets registry IDs
   ↓
Qualify exact composite identity mapping and versions
   ↓
Allocation read model
~~~

# Scalability

Index scoped vehicle asset mapping references and paginate under one verified cut and bounded working set

# Determinism

Pin owner issuance, exact edition and original operation before comparing vehicle asset mapping evidence

# Resource safety

Validate scope and current access before exposing any vehicle asset mapping metadata; Safe Rust only

# Errors

Missing, stale or mismatched vehicle asset mapping proof is explicit and cannot produce a verified outcome

# Serialization

Typed Book, independent owner and scoped vehicle asset mapping reference plus exact evidence cut

# Testing

**Proposed; NotRun.** Two same-label vehicles hold distinct source refs
