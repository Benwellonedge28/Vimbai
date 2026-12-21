# Generated catalogue and owners

Pinned source: [rust/xtask/src/catalog.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/xtask/src/catalog.rs). Git blob `4f14935bd141d66b0fa3179dfa3ffa4664348feb`.

**Observed at the pin.** rows joins gateway declarations with ownership; rows_without_endpoints exposes unmapped coverage and write has check and regeneration modes.

**Implementation and preservation contract.** Preserve seeded metadata and deterministic outputs; check mode no changes or deletion; only explicit regeneration writes generated artifacts.

**Acceptance and floor.** Repeated generation stable; stale output and obsolete unowned artifact reported separately in check mode.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../review/BATCH-095-XTASK-COVERAGE.md).


## Reconciled implementation contract: Catalog source evidence

### Ownership

This file owns scoped contract and observable outcome at struct Row.

### Does not own

This file does not own feature approval, runtime test qualification, permission changes or owner writes.

### Invariants

Check full authorized history before qualifying; incomplete history cannot certify legacy absence or claim generated catalogue is current. Pinned source observation: Generated route catalogue depends on historical retired-service inputs.

### Integration

~~~text
Pinned scoped repository or exact typed owner evidence
   ↓
Catalog source evidence
   ↓
Caller or reviewer of the scoped result
~~~

### Scalability

No semantic limit is imposed on the supported workload described by this file by this design. Existing limits remain visible compatibility behavior; meter work admitted by the interface explicitly and report a capacity or incomplete outcome.

### Determinism

Use stable identities and explicit ordering/versions; prohibit nondeterministic order from changing persisted meaning or amounts.

### Resource safety

Bound bounded execution and cleanup; release allocations, leases and handles on cancellation or failure. Never weaken current authorization or publish partial success to fit a budget.

### Errors

Report unsupported, invalid or incomplete inputs distinctly; do not convert an unchecked outcome into success.

### Serialization

Record deployment role, actual artifact/config generations, target profile, cutoff and typed evidence independently. Redact secrets and protected identifiers. Use the published format if the file defines one; otherwise introduce no new persisted/wire format.

### Testing

**Proposed; NotRun.** GW11 (NotRun): Discovery advertises schema but required feature owner not healthy or entitled Expected: Registered is not operationally eligible; no privileged action.. Check this module at the exact named source and applicable state; do not treat a static match as a runtime success.
