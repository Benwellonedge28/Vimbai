<!-- Reconstruct approved restructure history; planned design only, no implementation claimed. -->

# Ownership

This file owns read legacy/current mappings without restaging writes.

# Does not own

This file does not own rolling back or repeating cutover.

# Invariants

Earlier IDs, aliases and postings preserved after approved merge; unresolved obligations unchanged.

# Integration

~~~text
Scoped historic drafts, approval and one committed effect
   ↓
Reconstruct approved restructure history
   ↓
Governance audit view
~~~

# Scalability

Page frozen timeline and live visibility.

# Determinism

Pin effective vs recorded dates.

# Resource safety

No exposure of unresolved private mappings beyond grant.

# Errors

HistoryPartial, ScopeDenied.

# Serialization

Retain original receipts and separate successor links.

# Testing

**Proposed; NotRun.** Lost reply/replay leaves one effect in history.
