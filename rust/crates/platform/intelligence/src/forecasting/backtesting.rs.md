# Ownership

This file owns the design contract for reference to supplied retrospective evaluation in Intelligence’s forecasting family, specifically `forecasting/backtesting.rs`. Planned logical fields: forecast_version_ref, training_period_ref, evaluation_period_ref, report_ref. Treat references as opaque caller-supplied documentary identifiers rather than executable commands or permission decisions. Preserve the source status and exact applicable version with every result.

Master anchor: `rust/crates/platform/intelligence/INTELLIGENCE-DESIGN.md:977` at reviewed repository pin `ad1ab92eba34d692aa4ab992876ee5d7a72c7b52`; the source is planned, not present in the preview. This is a design-only companion and introduces no active runtime.

# Does not own

This file does not own source-record mutation, private data collection or profiling, autonomous execution, authorisation, or ledger posting. It does not duplicate Common monetary types, ledger authority, domain measures, or another owner’s authoritative verification. Unreferenced external values are outside the input contract.

# Invariants

- Evaluation window must differ from training where declared out-of-sample.
- The fields above describe a bounded advisory artifact; a missing field or reference must remain explicit. Reference presence alone does not establish authority or truth.
- No output changes a supplied source status to verified or approved. No external action is initiated.

# Integration

```text
caller-supplied synthetic/public documentary references (forecasting)
    ↓
forecasting/backtesting.rs
    ↓
nonbinding advisory descriptor / review report for the requesting reader
```

The interface accepts the declared reference fields and returns either the described artifact with its limitations or an explicit unresolved outcome. Consume canonical identifiers from their owners; this specification does not create a competing authority.

# Scalability

No semantic limit is imposed on reference to supplied retrospective evaluation records. Use caller-defined resource budgets, incremental reference iteration and explicit incomplete results, without truncating evidence silently or promoting a partial result to complete.

# Determinism

Given the same supplied references, scope, versions and statuses, preserve the same artifact identity and logical ordering. Canonically order unordered reference sets by stable identifier, preserve semantically meaningful order, and distinguish absent and explicitly supplied values. Do not read ambient time or mutable external state.

# Resource safety

Safe Rust only in future implementation. Use bounded parsing of reference envelopes, checked allocation, cancellation and release of temporary resources. No network access, credential handling, protected records, background collection or persistent mutation is included in this design.

# Errors

Return explicit typed states for malformed reference, missing required reference, mismatched scope or version, unresolved conflict, unsupported input and budget interruption. Preserve the original reference and distinguish unassessed, incomplete and contradictory artifacts from a qualified result.

# Serialization

Version the logical envelope and preserve the declared fields (forecast_version_ref, training_period_ref, evaluation_period_ref, report_ref), exact opaque references, source statuses, limitations and explicit absence. Reject unknown required semantic versions rather than silently coerce; preserve canonical numerical types if referenced. No raw sensitive records or instructions to execute are embedded.

# Testing

Proposed synthetic fixture — Overlapping training and evaluation cannot qualify as held-out.

Assert the module-specific invariant above under repeated input, different reference arrival order (where order is not semantic), and cancellation before completion. Test a missing required reference and unsupported version; neither may yield a qualified result. Acceptance state: NotRun (planned source and no runtime test execution).
