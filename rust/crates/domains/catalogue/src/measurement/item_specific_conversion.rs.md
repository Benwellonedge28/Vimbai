<!-- Catalogue item specific conversion contract; planned design only, no implementation claimed. -->

# Ownership

This file owns item specific conversion for Catalogue.

# Does not own

This file does not own financial posting, physical stock, order acceptance, public access policy or universal arithmetic; no live communications, procurement execution, transfer of funds, physical controls or stock/financial effects.

# Invariants

Resolve exact ratio scoped to product+from/to-unit revisions; reject absent or mismatched product factor

# Integration

~~~text
authorised catalogue editor or scoped pricing caller
   ↓
Catalogue item specific conversion contract
   ↓
Sales, product search or Invoicing by versioned evidence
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

**Proposed; NotRun.** Rev176 named scenario (NotRun): CSX04 (NotRun): A carton of 12 bottles is sold in two cartons, while another item has 24 bottles per carton. Expected: 24 bottles are requested from Inventory for the first item; exact item-specific conversion is pinned and never borrowed from another item. Exercise the archived item specific conversion invariant under that exact scoped evidence; check unknown and wrong-scope proof independently and record no dependent effect
