# Deployment manifest cross-checks

Pinned source: [rust/xtask/src/manifests.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/xtask/src/manifests.rs). Git blob `120507b5e97e18717a4940ae3392f377de803305`.

**Observed at the pin.** all reads configured infrastructure paths; manifest_problems, store_problems, deployed_but_unrouted and unanswerable_probes check distinct configuration inconsistencies.

**Implementation and preservation contract.** Preserve each static comparison and limitations of parsing and configured paths; avoid declaring clusters healthy from a checked manifest.

**Acceptance and floor.** Add unserved probe, missing backend or conflicting store key; report independently while leaving manifests and runtime untouched.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../review/BATCH-095-XTASK-COVERAGE.md).


## Reconciled implementation contract: Manifests source evidence

### Ownership

This file owns scoped contract and observable outcome at const INFRASTRUCTURE.

### Does not own

This file does not own feature approval, runtime test qualification, permission changes or owner writes.

### Invariants

Use same-directory suffix-form Dockerfile companions and verify both declared and resolved references; runtime smoke remains independent of static findings. Pinned source observation: Checks compose/cluster/infrastructure consistency; the scan also treats Markdown starting with Dockerfile as a build input.

### Integration

~~~text
Pinned scoped repository or exact typed owner evidence
   ↓
Manifests source evidence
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

**Proposed; NotRun.** DR01 (NotRun): Hosted release has only Neo4j config or unresolved PostgreSQL/ServiceAccount reference Expected: Block hosted readiness rather than fallback; report missing dependency without live secret values.. Check this module at the exact named source and applicable state; do not treat a static match as a runtime success.
