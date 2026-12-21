<!-- Identify exact scoped acquisition line; planned design only, no implementation claimed. -->

# Ownership

This file owns Identify exact scoped acquisition line.

# Does not own

This file does not own The authorities behind qualified source line id, financial settlement, or ledger posting.

# Invariants

Equal invoice amount cannot identify target line

# Integration

~~~text
Qualified source line ID
   ↓
Identify exact scoped acquisition line
   ↓
Match comparator
~~~

# Scalability

Index or page only scoped line identifier records at the named cut

# Determinism

Pin producer evidence and version; replay the same original identity without an extra effect

# Resource safety

Recheck Book access before loading input detail and keep unknown outcomes read-only

# Errors

Distinguish missing line identifier evidence, scope rejection and stale version

# Serialization

Exact BookId, source ref and revision with typed status for line identifier

# Testing

**Proposed; NotRun.** Wrong-supplier USD25 never matches
