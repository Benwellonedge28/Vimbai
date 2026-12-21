# aged_payables_http.rs design contract

**Contract:** TRUST8-016 · **Owner lane:** API server · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/tests/aged_payables_http.rs). Pinned source sampled (684e34e9ecc7f48db101ec350ce7bcbd27c9465e). Opening lines sampled from the pinned API source or test. Coverage and behavior below are proposed, not runtime claims.

## Owned behavior

Check boundary date signs and historic cuts using qualified exact policy fixtures.

## Boundary and compatibility

The API enforces public versus protected routing and delegates current identity, scope, effect and storage decisions to the owning components. Acceptance means route behavior, not production verification. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

PayablesReportHttpRegression if wrong eligible cut or fallback policy. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST8-016-A1

Later correction not included at older cut, included under independently qualified later cut. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Reconciled implementation contract: Payables ageing is a dated projection, not supplier settlement

### Ownership

This file owns Own the source-backed aged payables http read-evidence fixture boundary.

### Does not own

This file does not own live calls, financial outcomes, authorizations, crypto, or any production effect.

### Invariants

At 2026-11-25 fixture contains two bills and an allocation to one; B-1 remaining300.000000 late, 56 days and in31_60. A reminder sentence and omitted settled-by-allocation bill do not prove supplier was contacted or actual bank settlement.

### Integration

~~~text
Typed date, Book, named bill and its recorded local payment/allocation; MemoryGraph synthetic data
   ↓
Payables ageing is a dated projection, not supplier settlement
   ↓
Aged-payables readers
~~~

### Scalability

Preserve separate summaries by supplier and coverage of one date cut; no external supplier query

### Determinism

Check exact six-place totals, bill identity and late days at the stated date, not current runtime clock

### Resource safety

Synthetic purchases evidence and offline read-only route fixture; no message, payment or write initiated

### Errors

Known local allocated zero and missing settlement proof distinguished; invalid date remains refused

### Serialization

Preserve exact as_of, owed, late, bands and text fields; owner settlement receipt modeled separately

### Testing

**Proposed; NotRun.** Reuse pinned B-1 at56 days and verify 300.000000; add explicit note that reminder generation and omission of one allocated invoice do not certify supplier contact or independent settlement. NotRun
