# Ownership

This file owns the planned documentary contract for documentary distinction between reported clock observation and planned time, located at `rust/apps/worker/docs/scheduling/CLOCK_CORRECTNESS.md`.

Source: [WORKER-DESIGN.md](../../WORKER-DESIGN.md) line 3299 (SHA-256 `5fe091c9213070eadec2968738d39f03ecca24fb6969e50a6175a7737feaf60e`). Pinned preview: `ad1ab92eba34d692aa4ab992876ee5d7a72c7b52`. This is a proposed administrative/evidence metadata design, not an implementation or operational approval.

# Does not own

This file does not own sampling live clocks or issuing work, real enactment, credentials, external communication, agent execution, or financial effects. It may cite an existing owner record but cannot replace the authority of Common, Automation, Application, Runtime, Security, Accounting, Ledger or the cited domain.

# Invariants

- The planned record distinguishes these required documentary fields: `observation_ref; reported_time_ref; clock_source_ref; schedule_ref` (explicit absence where named).
- For the synthetic case “observed clock time differs from planned due timestamp”, the contract requires: retain both distinct source values.
- A report is only a report: unresolved provenance or governance cannot be designated as an authorized action or committed effect.

# Integration

```text
synthetic clock report
    ↓
docs/scheduling/CLOCK_CORRECTNESS.md documentary contract
    ↓
scheduling evidence reviewer
```

# Scalability

No semantic limit is imposed on the number of independent documentary distinction between reported clock observation and planned time records. The design must preserve owner and revision identity when a review inventory is paginated. An incomplete listing is not a complete evidence set.

# Determinism

For an unchanged inventory and identical fields, the documentary interpretation remains stable. In particular, the fixture's expected interpretation is “retain both distinct source values”, independent of presentation ordering or labels.

# Resource safety

Review only bounded synthetic metadata; never fetch the referenced live record or load secrets or payloads. Preserve a partial review explicitly when storage or processing budgets are exhausted; do not silently omit unmatched citations.

# Errors

Invalid or incompatible references are documentary discrepancies with record and field context; absence, malformed reference and conflicting revision are distinct. The precise discrepancy to preserve here is the fixture condition “observed clock time differs from planned due timestamp”. Unknown outcomes remain unknown. No operational error is converted into a success claim.

# Serialization

Specify a versioned record envelope containing `observation_ref; reported_time_ref; clock_source_ref; schedule_ref`, source revision, and explicit review disposition. Preserve opaque identifiers as strings without case folding or label substitution; represent missing fields distinctly from null and empty text. Never serialize credentials or actual authority/effect payloads. This proposes documentary schema fields, not a wire protocol.

# Testing

- `WORKER-DOC-DOCS-SCHEDULING-CLOCK-CORRECTNESS.MD` — **NotRun (proposed synthetic evidence case)**: observed clock time differs from planned due timestamp; expected: retain both distinct source values.
- A fixture round-trip preserves the exact listed fields and their explicit missing/unknown states. No real operations are invoked.

Operational implementation readiness remains **held** until independent owner contracts, governance review, and executed acceptance evidence exist. The source master is a proposed hierarchy; this file adds only the documentary layer stated above.
