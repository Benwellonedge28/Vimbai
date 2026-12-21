# Ownership

This file owns the scope 2 / purchased cooling purchased energy attribution within greenhouse-gas observation and inventory. Input contract: carrier, consumption quantity, supplier or location basis, reporting interval and method. Return a typed purchased cooling record/result with its input revision references, applicability and evidence disposition; the meaning of this record is local to the named environmental module.

Master placement: `ENVIRONMENTAL-DESIGN.md`, line 696, `rust/crates/domains/environmental/src/emissions/scope_2/purchased_cooling.rs` (planned source).

# Does not own

This file does not own external authority, legal determinations, scientific model implementation, unit arithmetic, identity generation, money representation, financial recognition, journal mutation, settlement or permission decisions. Common supplies typed primitives, authoritative reference systems and reusable mathematical functions; other specialist domains retain their respective results.

# Invariants

- For scope 2 / purchased cooling: purchased energy differs from owned generation; factor basis remains explicit.
- Gas identity, activity, method, period and inventory boundary are retained separately; equivalent quantities require a versioned factor, never a generic unit conversion.
- The input and output retain Environmental record identity, Book/organisation scope, observation/effective time, source lineage and method revision where applicable. Missing, invalid, provisional and observed zero are not interchangeable.
- Corrected evidence supersedes a specific prior revision without rewriting past observations or issued outputs.

# Integration

```text
qualified activity or measured gas quantity
    ↓
scope 2 / purchased cooling (purchased energy attribution)
    ↓
inventory assembly and reporting
```

Pass carrier, consumption quantity, supplier or location basis, reporting interval and method with explicit completeness and applicability. Emit evidence or a proposed result only, never an implicit external state transition.

# Scalability

No semantic limit is imposed on purchased cooling records or their referenced evidence. Stream by scope and stable identity; partition by period or subject only where doing so preserves the purchased energy attribution invariants. Execution budgets and continuation are explicit rather than a fixed business limit.

# Determinism

Pin input identities and versions, declared method and applicable reference versions. Canonically order by scope, time, source identity and revision, never arrival order. For scope 2 / purchased cooling, purchased energy differs from owned generation; factor basis remains explicit. If the applicable method or evidence changes, emit a new edition rather than replacing the old result.

# Resource safety

Safe Rust only. Use bounded work buffers, incremental evidence traversal and cancellation checkpoints. Return incomplete with an explicit continuation/remaining member set when resource policy prevents completion; never present a partial purchased cooling result as complete. Do not request unrelated records or sensitive details when a scoped reference suffices.

# Errors

Return structured findings for missing purchased cooling evidence, incompatible quantity or scope, invalid revision, unsupported methodology, and incomplete work. Distinguish an absent input from an explicitly invalid or zero result; surface unresolved references rather than manufacturing defaults. Findings retain the offending record and field identity without unnecessary sensitive values.

# Serialization

Persist a versioned typed representation for scope 2 / purchased cooling: carrier, consumption quantity, supplier or location basis, reporting interval and method; include provenance and disposition. Preserve exact numerical strings/authoritative numeric representations and unit identity without lossy floating-point or arbitrary rounding. Unknown versions and extensions are explicitly unsupported or preserved as opaque, never silently interpreted.

# Testing

Proposed fixture E138-5900 (NotRun): compare same purchased quantity under two different declared bases; require distinct or unresolved dispositions as dictated by the invariant: purchased energy differs from owned generation; factor basis remains explicit. For the emissions boundary also verify that same source and period reported twice with same event identity contributes once. Replay identical inputs in reverse delivery order and require identical canonical outputs with no duplicate effect; verify missing evidence, incompatible scope and cancellation do not report completion. These are acceptance specifications, not executed tests.
