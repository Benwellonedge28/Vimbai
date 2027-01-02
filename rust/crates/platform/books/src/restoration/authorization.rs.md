<!-- Restoration / authorization; planned design only, no implementation claimed. -->

# Ownership

This file owns authorization for Books.

# Does not own

This file does not own institutional membership, legal ownership, commercial entitlements or financial effects. No protected action is initiated by this companion.

# Invariants

Require current eligible actor and defined scope for stage and a separate decision for live activation. This boundary only supplies internal administrative metadata or evidence; recovery does not confer current authority or enable sync, posting, or writer promotion.

# Integration

~~~text
qualified Book request or snapshot evidence
   ↓
Restoration / authorization
   ↓
authorised Book, client or restore coordinator
~~~

# Scalability

No semantic limit is imposed on qualified Books, memberships or retained history. Page by stable scope and enforce explicit memory and work budgets.

# Determinism

Freeze scope, generation cut, versions, owner evidence and stable ordering. Use exact amounts and versioned rounding or conversion policy.

# Resource safety

Safe Rust only. Use checked resources and bounded pages. Cancellation must preserve prior authoritative effects and their receipts.

# Errors

Distinguish validation, unauthorized scope, conflict, insufficient capacity, unsupported and unknown outcome. Do not expose protected details or infer success from missing evidence.

# Serialization

Version persisted or exchanged evidence. Bind scope, Book/organisation identity, evidence type, revision and original operation reference. Do not serialize credentials; transient state has no independent wire format.

# Testing

**Proposed; NotRun.** Exercise a qualifying fixture and one counterexample at this boundary: Require current eligible actor and defined scope for stage and a separate decision for live activation. The latter must retain prior qualified state and cannot grant authority.

## As built, 2027-01-02

Built in `authorization.rs`. Tested by `staging_does_not_make_it_live`.
