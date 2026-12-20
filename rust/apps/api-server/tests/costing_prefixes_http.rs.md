# costing_prefixes_http.rs design contract

**Contract:** TRUST11-011 · **Owner lane:** API server · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/tests/costing_prefixes_http.rs). Pinned source sampled (4aabd51a7cd2aaa3ebbce9af4a0c3746be3679f9). Source header sampled at pin, fixture requirements proposed below.

## Owned behavior

Prove approved route alternatives share scope, exact decimals, and units.

## Boundary and compatibility

The API enforces public versus protected routing and delegates current identity, scope, effect and storage decisions to the owning components. Acceptance means route behavior, not production verification. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

CostingAliasUnsupported cannot redirect. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST11-011-A1

Equivalent fixtures produce equal scoped results, unknown alias dispatches nothing. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Reconciled implementation contract: Listing a rate analysis does not attest allocated actual overhead

### Ownership

This file owns Own the source-backed costing prefixes http read-evidence fixture boundary.

### Does not own

This file does not own live calls, financial outcomes, authorizations, crypto, or any production effect.

### Invariants

Existing test has a synthetic machine-hours rate seed using 45000 planned overhead and15000 budgeted hours and asserts analyses nonempty. The mere existence of a listed analysis isn't incurred spend, actual hours, applied allocation, or posted cost.

### Integration

~~~text
Local MemoryGraph fixture with budgeted rate context and analyses projection
   ↓
Listing a rate analysis does not attest allocated actual overhead
   ↓
Costing report/read clients
~~~

### Scalability

Keep same one synthetic analysis row and owner-scope read checks; no runtime cost task

### Determinism

Compare known basis and list identity at same fixture date; not effect of a newer calculation

### Resource safety

Read-only synthetic follow-up, no new allocations or bookkeeping writes

### Errors

Unknown analysis ID or unqualified basis visibly unresolved, not implemented posting

### Serialization

Legacy analyses array stays named and any exact qualified actual outcome requires separate owner evidence DTO

### Testing

**Proposed; NotRun.** After preset analysis in isolated fixture, read list twice and assert same analysis evidence with planned source metadata and absence of claims about actual allocation/posting. NotRun
