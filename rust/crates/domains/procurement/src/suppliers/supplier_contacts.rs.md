<!-- Expose contact refs privately; planned design only, no implementation claimed. -->

# Ownership

This file owns Expose contact refs privately.

# Does not own

This file does not own The authorities behind access policy and contact references, financial settlement, or ledger posting.

# Invariants

Revocation after export preparation blocks release

# Integration

~~~text
Access policy and contact references
   ↓
Expose contact refs privately
   ↓
Buyer directory
~~~

# Scalability

Index or page only scoped supplier contacts records at the named cut

# Determinism

Pin producer evidence and version; replay the same original identity without an extra effect

# Resource safety

Recheck Book access before loading input detail and keep unknown outcomes read-only

# Errors

Distinguish missing supplier contacts evidence, scope rejection and stale version

# Serialization

Exact BookId, source ref and revision with typed status for supplier contacts

# Testing

**Proposed; NotRun.** Prepared export reveals no phone after revocation
