# Ownership

This file owns dispatch of scoped stream and resume requests and their completion status.

# Does not own

This file does not own content authorship, backup qualification or writer activation.

# Invariants

Stream completion requires full interval coverage and verified bytes from the original generation. Closing the local reader never proves completion.

# Integration

~~~text
scoped content reader
   ↓
streaming module
   ↓
archive consumer
~~~

# Scalability

Configure in-flight byte credit by provider and workload; it is not a semantic maximum record size.

# Determinism

Read ordered offsets on one immutable source generation; cancellation does not advance a verified checkpoint.

# Resource safety

One reader lease per active stream; release it when interrupted. Do not buffer the full source to compute coverage.

# Errors

Interrupted retains the last verified cursor; GenerationMismatch refuses all resumed output; LengthMismatch cannot obtain a complete status.

# Serialization

Version generation, interval_start, interval_end, next_offset and explicit coverage_status; do not equate end-of-stream with verified completion.

# Testing

Proposed; NotRun. DB110-03: interrupt a three-chunk stream after two. Same-generation resume emits only the third and verifies reconstructed bytes; a different generation is rejected without output.

Provenance: pinned owner source, line 1715; original design case `rust/crates/adapters/database/DATABASE-INTEGRATION-ACCEPTANCE-110.md#DB110-03`.
