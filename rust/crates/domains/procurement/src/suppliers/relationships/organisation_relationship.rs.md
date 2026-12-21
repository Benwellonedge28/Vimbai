<!-- Bind vendor affiliation evidence; planned design only, no implementation claimed. -->

# Ownership

This file owns Bind vendor affiliation evidence.

# Does not own

This file does not own The authorities behind scoped organization and supplier relationship evidence, financial settlement, or ledger posting.

# Invariants

Organization name cannot prove identity

# Integration

~~~text
Scoped organization and supplier relationship evidence
   ↓
Bind vendor affiliation evidence
   ↓
Vendor migration review
~~~

# Scalability

Index or page only scoped organisation relationship records at the named cut

# Determinism

Pin producer evidence and version; replay the same original identity without an extra effect

# Resource safety

Recheck Book access before loading input detail and keep unknown outcomes read-only

# Errors

Distinguish missing organisation relationship evidence, scope rejection and stale version

# Serialization

Exact BookId, source ref and revision with typed status for organisation relationship

# Testing

**Proposed; NotRun.** Same-amount replacement vendor with alias refused
