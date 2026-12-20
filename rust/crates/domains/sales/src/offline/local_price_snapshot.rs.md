<!-- Sales local price snapshot contract; planned design only, no implementation claimed. -->

# Ownership

This file owns local price snapshot for Sales.

# Does not own

This file does not own Catalogue definitions, inventory transactions, discount arithmetic, custody or posting; no live communications, procurement execution, transfer of funds, physical controls or stock/financial effects.

# Invariants

Freeze displayed and accepted price separately; old price can persist in history but new protected commitment requires applicable authority

# Integration

~~~text
scoped buyer, seller or qualified commercial evidence producer
   ↓
Sales local price snapshot contract
   ↓
fulfilled order and authorised domain evidence consumers
~~~

# Scalability

No semantic limit is imposed on offering counts, retained revisions or commercial operation volume. Page by stable seek position and enforce configurable budgets with explicit resumable failure

# Determinism

Use pinned scope, effective and recorded cuts, evidence revision and stable ordering. Replays cannot depend on arrival time or wall clock without an explicit captured policy input

# Resource safety

Use Safe Rust only. Stream bounded pages, use checked sizes and release handles on cancellation; committed data and original evidence survive aborted attempts

# Errors

Distinguish unsupported, invalid scope, conflict, budget exhaustion, unavailable and unknown commitment. Do not infer success from absent evidence or disclose records through errors

# Serialization

For persisted or transmitted evidence, bind record kind and format version, tenant and Book, immutable operation ID, applicable item or commercial revision, and owner evidence reference. Store secrets by protected reference only. For transient state, use no separate wire or storage format

# Testing

**Proposed; NotRun.** Rev176 named scenario (NotRun): CSX11 (NotRun): Offline terminal saves a sale, then reconnects after price, stock allocation and authority changed. Expected: Preserve original sale ID and accepted terms; classify blocked authority or expiry, without auto-repricing or double posting. Exercise the archived local price snapshot invariant under that exact scoped evidence; check unknown and wrong-scope proof independently and record no dependent effect
