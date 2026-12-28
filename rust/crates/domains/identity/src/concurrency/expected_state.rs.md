> **Do not create this Rust file.** It comes from the earlier identity design. [`lifecycle/revisions/revision_guard.rs`](../lifecycle/revisions/revision_guard.rs.md) does this job and must also meet the requirements below.

# Ownership

This file owns the design of expected record-edition description at the exact planned owner-local path `src/concurrency/expected_state.rs`. Documentary source: `rust/crates/domains/identity/DOMAINS-IDENTITY-DESIGN.md` line 4571. This is an abstract record-reference/evidence interface specification; it does not implement operations.

# Does not own

The actual authoritative component owns decisions and effects. This document does not own authentication mechanisms, credential handling, authorization, protected information, legal decisions, financial transactions, data movement or executable workflows. No permissions or governing authority follow from a metadata reference.

# Invariants

- An expected edition is distinct from an observed edition and a mutation outcome; documentary equality cannot authorize changes.
- The cited owner and document edition remain attributable.
- Documentary readiness and operationally verified behavior remain distinct.

# Integration

```text
synthetic owner-attributed expected record-edition description description
    ↓
expected_state abstract reference contract
    ↓
design verification reviewer
```

This is an interface boundary design, not an operational procedure.

# Scalability

No semantic limit is imposed on edition comparison descriptions. Resource limits and execution belong to the owning implementation, not these documentary labels.

# Determinism

Equivalent synthetic descriptions retain the same meaning for an identical scope, edition and attribution. Different labels, absent evidence and unverified states remain observable and must not be collapsed into success.

# Resource safety

Use invented, inert labels only, with no credentials, personal records, live endpoints or protected resources. This specification neither stores nor mutates real data.

# Errors

Missing reference attribution, unmatched editions or absent result evidence remain distinct unresolved, Blocked, Failed or NotRun documentary states. They cannot establish actual authorization, commitment or completion.

# Serialization

Proposed descriptive metadata: record reference, expected and observed editions. These describe abstract interface evidence, not wire or storage mechanisms, secrets or production records.

# Testing

Proposed synthetic case `ID140-7346` — NotRun: Mock expected R1-v1 and observed R1-v2 differ. The observation cannot qualify an operation for v1 as completed. The case qualifies this documentary interface distinction only; no actual identity behavior is verified.
