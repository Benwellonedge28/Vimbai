<!-- Selective restore binding; planned design only, no implementation claimed. -->

# Ownership

This file owns selective restore binding for db recovery. The pinned owner design declares `src/restoration/execution/selective_restore_binding.rs` at line 2327.

# Does not own

This file does not own financial validation, access grants, replica policy or active writer routing.

# Invariants

Selective restore checks referential coverage as well as row counts and selected units. Report omitted relationships and dependencies; prevent selective subset from being represented as full recovery. Revision 91: Treat subset as selective with scope restrictions and report missing required dependencies.

# Integration

~~~text
authorised storage caller and resolved backend capability
   ↓
Selective restore binding
   ↓
authorised owner or isolated recovery coordinator
~~~

# Scalability

No semantic limit is imposed on history length, generation count or eligible operation volume. Page by stable seek position and enforce configurable budgets with explicit resumable failure.

# Determinism

Use pinned scope, schema, evidence revision and stable ordering. Replays cannot depend on arrival time or wall clock without an explicit captured policy input.

# Resource safety

Use Safe Rust only. Stream bounded pages, use checked sizes and release handles on cancellation; committed data and original evidence survive aborted attempts.

# Errors

Distinguish unsupported, invalid scope, conflict, budget exhaustion, unavailable and unknown commitment. Do not infer success from absent evidence or disclose records through errors.

# Serialization

For persisted or transmitted evidence, bind record kind and format version, tenant and Book, immutable operation ID, relevant cut or generation, and owner evidence reference. Store secrets by protected reference only. For transient state, use no separate wire or storage format.

# Testing

**Proposed; NotRun.** Archived integration scenario: Replace one edge endpoint with a different valid record while retaining identical counts. Expected: Verification detects changed identity/relationship graph, blocks activation and preserves rejected staging evidence. Isolated module check: Keep linked row count unchanged but swap a synthetic relationship endpoint outside the scoped selection; reject verification without promoting the staging set.
