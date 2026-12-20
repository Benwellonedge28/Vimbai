# payables_http.rs design contract

**Contract:** TRUST10-020 · **Owner lane:** API server · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/tests/payables_http.rs). Pinned source sampled (8b507019ce21936495348483dbb03bc31a331917). Pinned opening lines sampled for path verification; no executed behavior claimed.

## Owned behavior

Check exact liability scope, aging cutoff and approved observation, independent of payment authority.

## Boundary and compatibility

The API enforces public versus protected routing and delegates current identity, scope, effect and storage decisions to the owning components. Acceptance means route behavior, not production verification. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

PayableObservationUnqualified cannot trigger transfer. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST10-020-A1

Exact replay resolves same invoice acknowledgement with zero funds movement. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Reconciled implementation contract: Expense summary mixes explicitly labeled states, not paid totals

### Ownership

This file owns Own the source-backed payables http read-evidence fixture boundary.

### Does not own

This file does not own live calls, financial outcomes, authorizations, crypto, or any production effect.

### Invariants

Pinned fixture counts two observations and sums 280.500000: travel240.500000 approved and meals40.000000 pending. A category/total amount is not paid or posted merely by numeric presence.

### Integration

~~~text
Scripted scope and exactly two typed expense read rows
   ↓
Expense summary mixes explicitly labeled states, not paid totals
   ↓
Expense read-model clients
~~~

### Scalability

Use the fixed two-item set and preserve separate counts by state and values by category

### Determinism

Keep decimal strings exact; order of rows cannot change computed summary

### Resource safety

No expense approvals, actual commitments or funding calls in proposed read-only scenario

### Errors

Unknown posting is not false historical posting, and report amount is not settlement

### Serialization

Preserve legacy total_expenses, total_amount, by_category and by_status independently of any future evidence-aware views

### Testing

**Proposed; NotRun.** Assert travel and pending category/state fields and total equal original composition under reversed ordering, and do not infer either item was paid. NotRun
