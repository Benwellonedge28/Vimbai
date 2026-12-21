# Ownership

This file owns the environmental obligation event environmental event reference projection within environmental event facts. Input contract: original environmental obligation event event ID, affected environmental record, scoped observation/measurement, time, source revision and supplied disposition. Return a typed environmental obligation event record/result with its input revision references, applicability and evidence disposition; the meaning of this record is local to the named environmental module.

Master placement: `ENVIRONMENTAL-DESIGN.md`, line 2851, `rust/crates/domains/environmental/src/economic_events/environmental_obligation_event.rs` (planned source).

# Does not own

This file does not own external authority, legal determinations, scientific model implementation, unit arithmetic, identity generation, money representation, financial recognition, journal mutation, settlement or permission decisions. Common supplies typed primitives, authoritative reference systems and reusable mathematical functions; other specialist domains retain their respective results.

# Invariants

- For environmental obligation event: event facts not financial recognition, authority or actual operation; same event repeated not new effect.
- Event identity, occurrence, observation revision and environmental effect distinct; no financial posting or recognition implied.
- The input and output retain Environmental record identity, Book/organisation scope, observation/effective time, source lineage and method revision where applicable. Missing, invalid, provisional and observed zero are not interchangeable.
- Corrected evidence supersedes a specific prior revision without rewriting past observations or issued outputs.

# Integration

```text
qualified environmental change observations
    ↓
environmental obligation event (environmental event reference projection)
    ↓
Common Economic Events and downstream accounting facts
```

Pass original environmental obligation event event ID, affected environmental record, scoped observation/measurement, time, source revision and supplied disposition with explicit completeness and applicability. Emit evidence or a proposed result only, never an implicit external state transition.

# Scalability

No semantic limit is imposed on environmental obligation event records or their referenced evidence. Stream by scope and stable identity; partition by period or subject only where doing so preserves the environmental event reference projection invariants. Execution budgets and continuation are explicit rather than a fixed business limit.

# Determinism

Pin input identities and versions, declared method and applicable reference versions. Canonically order by scope, time, source identity and revision, never arrival order. For environmental obligation event, event facts not financial recognition, authority or actual operation; same event repeated not new effect. If the applicable method or evidence changes, emit a new edition rather than replacing the old result.

# Resource safety

Safe Rust only. Use bounded work buffers, incremental evidence traversal and cancellation checkpoints. Return incomplete with an explicit continuation/remaining member set when resource policy prevents completion; never present a partial environmental obligation event result as complete. Do not request unrelated records or sensitive details when a scoped reference suffices.

# Errors

Return structured findings for missing environmental obligation event evidence, incompatible quantity or scope, invalid revision, unsupported methodology, and incomplete work. Distinguish an absent input from an explicitly invalid or zero result; surface unresolved references rather than manufacturing defaults. Findings retain the offending record and field identity without unnecessary sensitive values.

# Serialization

Persist a versioned typed representation for environmental obligation event: original environmental obligation event event ID, affected environmental record, scoped observation/measurement, time, source revision and supplied disposition; include provenance and disposition. Preserve exact numerical strings/authoritative numeric representations and unit identity without lossy floating-point or arbitrary rounding. Unknown versions and extensions are explicitly unsupported or preserved as opaque, never silently interpreted.

# Testing

Proposed fixture E140-5789 (NotRun): compare same event source ID reported twice; require distinct or unresolved dispositions as dictated by the invariant: event facts not financial recognition, authority or actual operation; same event repeated not new effect. For the economic events boundary also verify that same event retransmitted does not create a second economic event. Replay identical inputs in reverse delivery order and require identical canonical outputs with no duplicate effect; verify missing evidence, incompatible scope and cancellation do not report completion. These are acceptance specifications, not executed tests.
