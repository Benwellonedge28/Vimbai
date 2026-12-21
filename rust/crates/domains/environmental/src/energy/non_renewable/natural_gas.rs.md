# Ownership

This file owns the non renewable / natural gas energy source classification within physical energy flow. Input contract: source identity, carrier, observed quantity, period and applicability evidence. Return a typed natural gas record/result with its input revision references, applicability and evidence disposition; the meaning of this record is local to the named environmental module.

Master placement: `ENVIRONMENTAL-DESIGN.md`, line 993, `rust/crates/domains/environmental/src/energy/non_renewable/natural_gas.rs` (planned source).

# Does not own

This file does not own external authority, legal determinations, scientific model implementation, unit arithmetic, identity generation, money representation, financial recognition, journal mutation, settlement or permission decisions. Common supplies typed primitives, authoritative reference systems and reusable mathematical functions; other specialist domains retain their respective results.

# Invariants

- For non renewable / natural gas: source category does not establish emission factor or measured output.
- Energy carrier, direction, period, boundary, and gross/net basis are required; purchases, generation, storage, losses and exports cannot be conflated.
- The input and output retain Environmental record identity, Book/organisation scope, observation/effective time, source lineage and method revision where applicable. Missing, invalid, provisional and observed zero are not interchangeable.
- Corrected evidence supersedes a specific prior revision without rewriting past observations or issued outputs.

# Integration

```text
meter or generation evidence
    ↓
non renewable / natural gas (energy source classification)
    ↓
energy balance and reporting
```

Pass source identity, carrier, observed quantity, period and applicability evidence with explicit completeness and applicability. Emit evidence or a proposed result only, never an implicit external state transition.

# Scalability

No semantic limit is imposed on natural gas records or their referenced evidence. Stream by scope and stable identity; partition by period or subject only where doing so preserves the energy source classification invariants. Execution budgets and continuation are explicit rather than a fixed business limit.

# Determinism

Pin input identities and versions, declared method and applicable reference versions. Canonically order by scope, time, source identity and revision, never arrival order. For non renewable / natural gas, source category does not establish emission factor or measured output. If the applicable method or evidence changes, emit a new edition rather than replacing the old result.

# Resource safety

Safe Rust only. Use bounded work buffers, incremental evidence traversal and cancellation checkpoints. Return incomplete with an explicit continuation/remaining member set when resource policy prevents completion; never present a partial natural gas result as complete. Do not request unrelated records or sensitive details when a scoped reference suffices.

# Errors

Return structured findings for missing natural gas evidence, incompatible quantity or scope, invalid revision, unsupported methodology, and incomplete work. Distinguish an absent input from an explicitly invalid or zero result; surface unresolved references rather than manufacturing defaults. Findings retain the offending record and field identity without unnecessary sensitive values.

# Serialization

Persist a versioned typed representation for non renewable / natural gas: source identity, carrier, observed quantity, period and applicability evidence; include provenance and disposition. Preserve exact numerical strings/authoritative numeric representations and unit identity without lossy floating-point or arbitrary rounding. Unknown versions and extensions are explicitly unsupported or preserved as opaque, never silently interpreted.

# Testing

Proposed fixture E138-5939 (NotRun): compare same carrier quantity with different source; require distinct or unresolved dispositions as dictated by the invariant: source category does not establish emission factor or measured output. For the energy boundary also verify that import and export of the same quantity do not cancel evidence identity. Replay identical inputs in reverse delivery order and require identical canonical outputs with no duplicate effect; verify missing evidence, incompatible scope and cancellation do not report completion. These are acceptance specifications, not executed tests.
