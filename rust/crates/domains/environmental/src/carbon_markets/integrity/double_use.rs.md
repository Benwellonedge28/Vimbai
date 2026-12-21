# Ownership

This file owns the integrity / double use instrument conflict evidence reference within documentary carbon instrument and registry evidence. Input contract: instrument ID, two original usage references and externally supplied conflict status. Return a typed double use record/result with its input revision references, applicability and evidence disposition; the meaning of this record is local to the named environmental module.

Master placement: `ENVIRONMENTAL-DESIGN.md`, line 925, `rust/crates/domains/environmental/src/carbon_markets/integrity/double_use.rs` (planned source).

# Does not own

This file does not own external authority, legal determinations, scientific model implementation, unit arithmetic, identity generation, money representation, financial recognition, journal mutation, settlement or permission decisions. Common supplies typed primitives, authoritative reference systems and reusable mathematical functions; other specialist domains retain their respective results.

# Invariants

- For integrity / double use: no authority determination or action.
- Instrument identity, vintage, quantity, source registry revision and supplied status remain distinct; no issuance, trading, settlement or externally binding claim performed.
- The input and output retain Environmental record identity, Book/organisation scope, observation/effective time, source lineage and method revision where applicable. Missing, invalid, provisional and observed zero are not interchangeable.
- Corrected evidence supersedes a specific prior revision without rewriting past observations or issued outputs.

# Integration

```text
opaque supplied registry instrument and lifecycle evidence
    ↓
integrity / double use (instrument conflict evidence reference)
    ↓
environmental claim and reconciliation review
```

Pass instrument ID, two original usage references and externally supplied conflict status with explicit completeness and applicability. Emit evidence or a proposed result only, never an implicit external state transition.

# Scalability

No semantic limit is imposed on double use records or their referenced evidence. Stream by scope and stable identity; partition by period or subject only where doing so preserves the instrument conflict evidence reference invariants. Execution budgets and continuation are explicit rather than a fixed business limit.

# Determinism

Pin input identities and versions, declared method and applicable reference versions. Canonically order by scope, time, source identity and revision, never arrival order. For integrity / double use, no authority determination or action. If the applicable method or evidence changes, emit a new edition rather than replacing the old result.

# Resource safety

Safe Rust only. Use bounded work buffers, incremental evidence traversal and cancellation checkpoints. Return incomplete with an explicit continuation/remaining member set when resource policy prevents completion; never present a partial double use result as complete. Do not request unrelated records or sensitive details when a scoped reference suffices.

# Errors

Return structured findings for missing double use evidence, incompatible quantity or scope, invalid revision, unsupported methodology, and incomplete work. Distinguish an absent input from an explicitly invalid or zero result; surface unresolved references rather than manufacturing defaults. Findings retain the offending record and field identity without unnecessary sensitive values.

# Serialization

Persist a versioned typed representation for integrity / double use: instrument ID, two original usage references and externally supplied conflict status; include provenance and disposition. Preserve exact numerical strings/authoritative numeric representations and unit identity without lossy floating-point or arbitrary rounding. Unknown versions and extensions are explicitly unsupported or preserved as opaque, never silently interpreted.

# Testing

Proposed fixture E140-5621 (NotRun): compare two usage records conflicting under same scope; require distinct or unresolved dispositions as dictated by the invariant: no authority determination or action. For the carbon markets boundary also verify that request or label without external confirmation remains unconfirmed. Replay identical inputs in reverse delivery order and require identical canonical outputs with no duplicate effect; verify missing evidence, incompatible scope and cancellation do not report completion. These are acceptance specifications, not executed tests.
