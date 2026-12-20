<!-- Supply qualified completed-service fact as separate evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns Supply qualified completed-service fact as separate evidence.

# Does not own

This file does not own Physical operations, equipment control, legal clearance, posting or financial settlement.

# Invariants

Invoice issuance cannot derive from predicted counts

# Integration

~~~text
Qualified service record and owner source cut
   ↓
Supply qualified completed-service fact as separate evidence
   ↓
Invoicing inputs view
~~~

# Scalability

Index scoped completed service fact references and paginate under one verified cut and bounded working set

# Determinism

Pin owner issuance, exact edition and original operation before comparing completed service fact evidence

# Resource safety

Validate scope and current access before exposing any completed service fact metadata; Safe Rust only

# Errors

Missing, stale or mismatched completed service fact proof is explicit and cannot produce a verified outcome

# Serialization

Typed Book, independent owner and scoped completed service fact reference plus exact evidence cut

# Testing

**Proposed; NotRun.** Seven completed and three outstanding, no bill implied
