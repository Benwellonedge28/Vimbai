<!-- Store qualified actual acquisition time; planned design only, no implementation claimed. -->

# Ownership

This file owns Store qualified actual acquisition time.

# Does not own

This file does not own The authorities behind qualified actual source, financial settlement, or ledger posting.

# Invariants

Expected date isn't accepted acquisition

# Integration

~~~text
Qualified actual source
   ↓
Store qualified actual acquisition time
   ↓
Purchase timeline
~~~

# Scalability

Index or page only scoped acquisition date records at the named cut

# Determinism

Pin producer evidence and version; replay the same original identity without an extra effect

# Resource safety

Recheck Book access before loading input detail and keep unknown outcomes read-only

# Errors

Distinguish missing acquisition date evidence, scope rejection and stale version

# Serialization

Exact BookId, source ref and revision with typed status for acquisition date

# Testing

**Proposed; NotRun.** Missing third occurrence has no actual acquisition date
