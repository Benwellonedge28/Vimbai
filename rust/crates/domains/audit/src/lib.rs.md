# lib.rs

**Contract:** TRUST5-008 · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust subject](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/audit/src/lib.rs) · [Governing master](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/domains/audit/AUDIT-DESIGN.md).

This is an additive Safe Rust design companion. Source path existence is verified; proposed behavior is not a claim that every behavior exists in that source. Preserve existing exported API and semantics unless migration and equivalent fixtures are approved. Avoid unsafe code and qualify dependencies separately.

## Behavior

Preserve the audited crate facade and unsafe-code prohibition. Route effects to owning services; no parallel audit store hidden at root.

## Boundary

Audit preserves evidence, reviews and opinions; source owners retain original facts and accounting effects.

## Failure

AuditCapabilityUnavailable blocks optional unsupported path.

## Acceptance fixture TRUST5-008-A1

Unqualified verifier causes typed refusal and no unrelated fallback.

Record exact input revisions and independently observed before/after owner state. Without executed evidence, keep this fixture NotRun.


## Reconciled implementation contract: Distinguish sampling read results from saved engagement evidence

### Ownership

This file owns audit module exposure labels and sampling evidence qualification at the consumer entrypoint.

### Does not own

This file does not own persisting sampling results automatically, statistical primitive implementation, cryptographic analysis or audit opinions.

### Invariants

Pinned lib exposes compliance, engagement and sampling; its documentation names engagement records as durable and sample output as answered and forgotten. Preserve those module exposure boundaries; a qualified caller-owned sampling evidence packet needs its own pinned population, method, seed and selected IDs rather than inferring storage from returned selection.

### Integration

~~~text
Scoped synthetic sampling population and method evidence
   ↓
Distinguish sampling read results from saved engagement evidence
   ↓
Authorized downstream audit reviewer
~~~

### Scalability

Bound population collection and package output; a missing receipt cannot be filled by an arbitrary local cache.

### Determinism

Stable IDs and method/seed must yield same selected sample regardless of input arrival; no implied persisted operation.

### Resource safety

Audit sample view remains read-only; do not expose unrelated population rows.

### Errors

MissingPopulationEvidence or NotRun remains explicit; no saved-history status from module availability.

### Serialization

Versioned population cut, method and seed, selected IDs and independent consumer-retained receipt.

### Testing

**Proposed; NotRun.** Rev176 E: select four distinct IDs from ten eligible synthetic rows, then reorder input and compare selected IDs. Typed statistical confidence 0.95 is 95 percent; targeted sample has no statistical inference. The crate response itself does not verify durable retained evidence.
