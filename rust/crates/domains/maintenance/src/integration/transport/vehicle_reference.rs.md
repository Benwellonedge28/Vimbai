<!-- Bind exact scoped vehicle identity as read-only record; planned design only, no implementation claimed. -->

# Ownership

This file owns Bind exact scoped vehicle identity as read-only record.

# Does not own

This file does not own Physical operations, equipment control, legal clearance, posting or financial settlement.

# Invariants

Matching labels across Books don't link distinct resources

# Integration

~~~text
Qualified Transport issuer and Book scope
   ↓
Bind exact scoped vehicle identity as read-only record
   ↓
Work admin view
~~~

# Scalability

Index scoped vehicle reference references and paginate under one verified cut and bounded working set

# Determinism

Pin owner issuance, exact edition and original operation before comparing vehicle reference evidence

# Resource safety

Validate scope and current access before exposing any vehicle reference metadata; Safe Rust only

# Errors

Missing, stale or mismatched vehicle reference proof is explicit and cannot produce a verified outcome

# Serialization

Typed Book, independent owner and scoped vehicle reference reference plus exact evidence cut

# Testing

**Proposed; NotRun.** Vehicle same label and wrong Book rejected
