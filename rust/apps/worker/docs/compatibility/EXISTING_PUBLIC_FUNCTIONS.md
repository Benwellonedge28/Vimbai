# Ownership

This file owns the planned documentary contract for current public Worker API identity evidence inventory, located at `rust/apps/worker/docs/compatibility/EXISTING_PUBLIC_FUNCTIONS.md`.

Source: [WORKER-DESIGN.md](../../WORKER-DESIGN.md) line 3371 (SHA-256 `5fe091c9213070eadec2968738d39f03ecca24fb6969e50a6175a7737feaf60e`). Pinned preview: `ad1ab92eba34d692aa4ab992876ee5d7a72c7b52`. This is a proposed administrative/evidence metadata design, not an implementation or operational approval.

# Does not own

This file does not own editing public APIs or promising compatibility, real enactment, credentials, external communication, agent execution, or financial effects. It may cite an existing owner record but cannot replace the authority of Common, Automation, Application, Runtime, Security, Accounting, Ledger or the cited domain.

# Invariants

- The planned record distinguishes these required documentary fields: `function_ref; signature_ref; source_revision` (explicit absence where named).
- For the synthetic case “legacy tick signature and proposed interface differ”, the contract requires: record distinction, keep migration verification required.
- A report is only a report: unresolved provenance or governance cannot be designated as an authorized action or committed effect.

# Integration

```text
pinned source inventory
    ↓
docs/compatibility/EXISTING_PUBLIC_FUNCTIONS.md documentary contract
    ↓
compatibility reviewer
```

# Scalability

No semantic limit is imposed on the number of independent current public Worker API identity evidence inventory records. The design must preserve owner and revision identity when a review inventory is paginated. An incomplete listing is not a complete evidence set.

# Determinism

For an unchanged inventory and identical fields, the documentary interpretation remains stable. In particular, the fixture's expected interpretation is “record distinction, keep migration verification required”, independent of presentation ordering or labels.

# Resource safety

Review only bounded synthetic metadata; never fetch the referenced live record or load secrets or payloads. Preserve a partial review explicitly when storage or processing budgets are exhausted; do not silently omit unmatched citations.

# Errors

Invalid or incompatible references are documentary discrepancies with record and field context; absence, malformed reference and conflicting revision are distinct. The precise discrepancy to preserve here is the fixture condition “legacy tick signature and proposed interface differ”. Unknown outcomes remain unknown. No operational error is converted into a success claim.

# Serialization

Specify a versioned record envelope containing `function_ref; signature_ref; source_revision`, source revision, and explicit review disposition. Preserve opaque identifiers as strings without case folding or label substitution; represent missing fields distinctly from null and empty text. Never serialize credentials or actual authority/effect payloads. This proposes documentary schema fields, not a wire protocol.

# Testing

- `WORKER-DOC-DOCS-COMPATIBILITY-EXISTING-PUBLIC-FUNCTIONS.MD` — **NotRun (proposed synthetic evidence case)**: legacy tick signature and proposed interface differ; expected: record distinction, keep migration verification required.
- A fixture round-trip preserves the exact listed fields and their explicit missing/unknown states. No real operations are invoked.

Operational implementation readiness remains **held** until independent owner contracts, governance review, and executed acceptance evidence exist. The source master is a proposed hierarchy; this file adds only the documentary layer stated above.
