<!-- Retain acquisition source provenance; planned design only, no implementation claimed. -->

# Ownership

This file owns Retain acquisition source provenance.

# Does not own

This file does not own The authorities behind document provenance and verified issuer, financial settlement, or ledger posting.

# Invariants

Same document label cannot qualify different issuer

# Integration

~~~text
Document provenance and verified issuer
   ↓
Retain acquisition source provenance
   ↓
Purchases preflight
~~~

# Scalability

Index or page only scoped purchase source records at the named cut

# Determinism

Pin producer evidence and version; replay the same original identity without an extra effect

# Resource safety

Recheck Book access before loading input detail and keep unknown outcomes read-only

# Errors

Distinguish missing purchase source evidence, scope rejection and stale version

# Serialization

Exact BookId, source ref and revision with typed status for purchase source

# Testing

**Proposed; NotRun.** Equal supplier labels and source numbers never merge
