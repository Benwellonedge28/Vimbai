# Static module reachability

Pinned source: [rust/xtask/src/reachability.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/xtask/src/reachability.rs). Git blob `5d113488ae9a3a8ecd8763dc43dfa96170bd0688`.

**Observed at the pin.** reachable scans references from supported app/adapter entry doors and unreachable_modules lists unresolved module paths.

**Implementation and preservation contract.** Preserve definition of doors and parser scope; imported module count does not prove routes executed, feature build or handler success.

**Acceptance and floor.** A valid source never referenced from an entry door remains unattached; a qualified static edge changes only reachability status.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../review/BATCH-095-XTASK-COVERAGE.md).


## Reconciled implementation contract: Reachability source evidence

### Ownership

This file owns scoped contract and observable outcome at const DOORS.

### Does not own

This file does not own feature approval, runtime test qualification, permission changes or owner writes.

### Invariants

Publish Registered, Reachable and Qualified separately, preserving the reason a legacy path is not verified. Pinned source observation: Reachability detects unmounted code rather than executing handlers.

### Integration

~~~text
Pinned scoped repository or exact typed owner evidence
   ↓
Reachability source evidence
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

Record deployment role, actual artifact/config generations, target profile, cutoff and typed evidence independently. Redact secrets and protected identifiers. Record deployment role, actual artifact/config generations, target profile, cutoff and typed evidence independently. Redact secrets and protected identifiers. Use the published format if the file defines one; otherwise introduce no new persisted/wire format.

### Testing

**Proposed; NotRun.** GW01 (NotRun): Versioned route appears in manifest but handler or mode absent Expected: Do not advertise operational capability; unsupported route remains separate from legacy mount.. Check this module at the exact named source and applicable state; do not treat a static match as a runtime success.
