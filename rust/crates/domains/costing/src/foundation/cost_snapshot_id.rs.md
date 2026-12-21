<!-- Cost snapshot continuity across pages; planned design only, no implementation claimed. -->

# Ownership

This file owns scope-bound immutable query cut identity.

# Does not own

This file does not own write authority or cache freshness guarantees.

# Invariants

Cursor can advance only within original stable cut. New captures affect later cuts and not paged totals.

# Integration

~~~text
Cost store snapshot
   ↓
Cost snapshot continuity across pages
   ↓
Paged costing history
~~~

# Scalability

Read bounded pages without rescanning prior pages.

# Determinism

Pin cut, scope and sort order.

# Resource safety

Stop as incomplete if cut expires or cancellation occurs.

# Errors

CutExpired, CursorMismatch.

# Serialization

Emit snapshot ID, completion state and continuation token.

# Testing

**Proposed; NotRun.** New costs arriving between pages don't alter original results; incomplete cannot be labelled complete.
