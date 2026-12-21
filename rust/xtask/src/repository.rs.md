# Shared repository file walk and publication helper

Pinned source: [rust/xtask/src/repository.rs](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/xtask/src/repository.rs). Git blob `bcc0b0c0b551d75eafc72e7be9b52cba3cbbd377`.

**Observed at the pin.** files walks and sorts paths using common skipped build directories; write_atomic is the explicit output helper.

**Implementation and preservation contract.** Keep walk exclusions and deterministic ordering; separate atomic single-output replacement from multi-file transaction or run receipt.

**Acceptance and floor.** Ignored build directory is not scanned, two traversal orders agree, and simulated write failure does not qualify publication.

Design only. Runtime evidence: NotRun. See the [pass summary](../../../review/BATCH-095-XTASK-COVERAGE.md).


## Reconciled implementation contract: Repository source evidence

### Ownership

This file owns scoped contract and observable outcome at fn write_atomic.

### Does not own

This file does not own feature approval, runtime test qualification, permission changes or owner writes.

### Invariants

Exclude generated artifacts from verification, validate exact sources and archive members without traversing outside scope. Pinned source observation: Repository walker sorts files and skips build trees.

### Integration

~~~text
Pinned scoped repository or exact typed owner evidence
   ↓
Repository source evidence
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

**Proposed; NotRun.** DR11 (NotRun): ZIP contains extra executable config or hash/placement mismatch Expected: Reject import, no tracked files modified; reproduce verification from pinned repository.. Check this module at the exact named source and applicable state; do not treat a static match as a runtime success.
