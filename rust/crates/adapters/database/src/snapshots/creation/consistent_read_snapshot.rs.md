<!-- Database consistent read snapshot contract; planned design only, no implementation claimed. -->

# Ownership

This file owns consistent read snapshot for db recovery.

# Does not own

This file does not own financial validation, access grants, replica policy or active writer routing; no operational execution, authorization or funds movement.

# Invariants

Open one backend-supported consistent read scope or return unsupported. Preserve record and edge relationships at the same cut.

# Integration

~~~text
authorised storage caller and resolved backend capability
   ↓
Database consistent read snapshot contract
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

**Proposed; NotRun.** DBX06 (NotRun): Export multiple chunks while one source record changes after the snapshot cut. Expected: All records and relationships match the original cut; a resumed cursor cannot silently read from the new cut. Assert the consistent read snapshot evidence has the exact owner revision and cut; unrelated owner state remains unchanged.
