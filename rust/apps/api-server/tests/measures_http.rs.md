# measures_http.rs design contract

**Contract:** TRUST10-015 · **Owner lane:** API server · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/tests/measures_http.rs). Pinned source sampled (375de348454a8765a7afb01d27d74910705df796). Pinned opening lines sampled for path verification; no executed behavior claimed.

## Owned behavior

Exercise qualified type around point vs delta and admitted units, exact representation and policy.

## Boundary and compatibility

The API enforces public versus protected routing and delegates current identity, scope, effect and storage decisions to the owning components. Acceptance means route behavior, not production verification. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

MeasureConversionUnsupported yields no silent cast. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST10-015-A1

Absolute and delta temperatures require distinguishable unit context. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Reconciled implementation contract: Activity totals and document-based debts have independent source cuts

### Ownership

This file owns Own the source-backed measures http read-evidence fixture boundary.

### Does not own

This file does not own live calls, financial outcomes, authorizations, crypto, or any production effect.

### Invariants

Pinned October fixture produces revenue1000.000000, costs400.000000 and profit600.000000 from recorded accounts, but owed each way0.000000 because no debt documents exist in that fixture. Exact zero here cannot represent missing document-source coverage.

### Integration

~~~text
Fixed Book read with known-empty receivable/payable documents and scoped accounts
   ↓
Activity totals and document-based debts have independent source cuts
   ↓
Operations measures readers
~~~

### Scalability

Keep the known-empty fixture bounded and compare one explicitly incomplete evidence scenario

### Determinism

Pin October cutoff, report currencies and account/document identities; no effects from date order

### Resource safety

Local observation-only contract; no generated journal, invoice or settlement calls

### Errors

Differentiate known-empty coverage from inaccessible or missing data; avoid unauthorized related record detail

### Serialization

Retain exact output decimals and separate known/unknown evidence state if a later version supports it

### Testing

**Proposed; NotRun.** Anchor the existing known-empty debt zero as evidenced within fixture, then separately require a future partial-cut fixture to mark unavailable coverage instead of producing false zero. NotRun
