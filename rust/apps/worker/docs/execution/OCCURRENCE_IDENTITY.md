# Ownership

This file owns the planned documentary contract for opaque reported occurrence identity and schedule ancestry, located at `rust/apps/worker/docs/execution/OCCURRENCE_IDENTITY.md`.

Source: [WORKER-DESIGN.md](../../WORKER-DESIGN.md) line 3283 (SHA-256 `5fe091c9213070eadec2968738d39f03ecca24fb6969e50a6175a7737feaf60e`). Pinned preview: `ad1ab92eba34d692aa4ab992876ee5d7a72c7b52`. This is a proposed administrative/evidence metadata design, not an implementation or operational approval.

# Does not own

This file does not own creating real occurrence IDs or scheduling jobs, real enactment, credentials, external communication, agent execution, or financial effects. It may cite an existing owner record but cannot replace the authority of Common, Automation, Application, Runtime, Security, Accounting, Ledger or the cited domain.

# Invariants

- The planned record distinguishes these required documentary fields: `occurrence_ref; schedule_ref; schedule_revision` (explicit absence where named).
- For the synthetic case “same scheduled date in two different schedule records”, the contract requires: preserve separate occurrence citations.
- A report is only a report: unresolved provenance or governance cannot be designated as an authorized action or committed effect.

# Integration

```text
synthetic occurrence report
    ↓
docs/execution/OCCURRENCE_IDENTITY.md documentary contract
    ↓
execution evidence reviewer
```

# Scalability

No semantic limit is imposed on the number of independent opaque reported occurrence identity and schedule ancestry records. The design must preserve owner and revision identity when a review inventory is paginated. An incomplete listing is not a complete evidence set.

# Determinism

For an unchanged inventory and identical fields, the documentary interpretation remains stable. In particular, the fixture's expected interpretation is “preserve separate occurrence citations”, independent of presentation ordering or labels.

# Resource safety

Review only bounded synthetic metadata; never fetch the referenced live record or load secrets or payloads. Preserve a partial review explicitly when storage or processing budgets are exhausted; do not silently omit unmatched citations.

# Errors

Invalid or incompatible references are documentary discrepancies with record and field context; absence, malformed reference and conflicting revision are distinct. The precise discrepancy to preserve here is the fixture condition “same scheduled date in two different schedule records”. Unknown outcomes remain unknown. No operational error is converted into a success claim.

# Serialization

Specify a versioned record envelope containing `occurrence_ref; schedule_ref; schedule_revision`, source revision, and explicit review disposition. Preserve opaque identifiers as strings without case folding or label substitution; represent missing fields distinctly from null and empty text. Never serialize credentials or actual authority/effect payloads. This proposes documentary schema fields, not a wire protocol.

# Testing

- `WORKER-DOC-DOCS-EXECUTION-OCCURRENCE-IDENTITY.MD` — **NotRun (proposed synthetic evidence case)**: same scheduled date in two different schedule records; expected: preserve separate occurrence citations.
- A fixture round-trip preserves the exact listed fields and their explicit missing/unknown states. No real operations are invoked.

Operational implementation readiness remains **held** until independent owner contracts, governance review, and executed acceptance evidence exist. The source master is a proposed hierarchy; this file adds only the documentary layer stated above.
