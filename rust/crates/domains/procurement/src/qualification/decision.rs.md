<!-- Record authoritative scoped result reference; planned design only, no implementation claimed. -->

# Ownership

This file owns Record authoritative scoped result reference.

# Does not own

This file does not own The authorities behind competent decision and exact case version, financial settlement, or ledger posting.

# Invariants

Decision evidence can't serve changed supplier

# Integration

~~~text
Competent decision and exact case version
   ↓
Record authoritative scoped result reference
   ↓
Qualification read model
~~~

# Scalability

Index or page only scoped decision records at the named cut

# Determinism

Pin producer evidence and version; replay the same original identity without an extra effect

# Resource safety

Recheck Book access before loading input detail and keep unknown outcomes read-only

# Errors

Distinguish missing decision evidence, scope rejection and stale version

# Serialization

Exact BookId, source ref and revision with typed status for decision

# Testing

**Proposed; NotRun.** Lost reply recovers original and never substitutes another supplier
