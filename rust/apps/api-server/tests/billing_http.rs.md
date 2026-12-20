# billing_http.rs design contract

**Contract:** TRUST11-010 · **Owner lane:** API server · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/tests/billing_http.rs). Pinned source sampled (857e1ec97851135f4fe7d73f062d791f88b2ef31). Source header sampled at pin, fixture requirements proposed below.

## Owned behavior

Verify exact billing intent and owner receipt; charge and collection remain separate.

## Boundary and compatibility

The API enforces public versus protected routing and delegates current identity, scope, effect and storage decisions to the owning components. Acceptance means route behavior, not production verification. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

BillingOutcomeUnknown never blindly reissues charge. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST11-010-A1

Drop reply and recover original while denied reader cannot retrieve. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Reconciled implementation contract: Upgrade quote display is not stored terms or an applied subscription

### Ownership

This file owns Own the shape and evidence readiness of the inert test for the fixed-table upgrade quote with a recorded plan present.

### Does not own

This file does not own billing execution, funds, changes to subscription, entitlements or quote approval.

### Invariants

Pinned fixture asserts 150.0 proration, 199.0 new billing and monthly cycle despite recording a plan; these are quote-response projections, not proof of stored negotiated pricing, application, payment or entitlement.

### Integration

~~~text
Local Book fixture and explicit quote request with fixed periods
   ↓
Upgrade quote display is not stored terms or an applied subscription
   ↓
Billing quote display/read-model callers
~~~

### Scalability

Exercise paired isolated fixtures with no external provider or order execution

### Determinism

Keep the exact dates, current/target IDs and identical quote inputs; compare fixed-table projection independently of plan record labels

### Resource safety

No live account, external call, money movement, or outbound message

### Errors

Separate unsupported estimate metadata from actual changed subscription; HTTP OK alone is a shape/result success

### Serialization

Preserve legacy numeric fields and cycle display string; richer applied status requires independently qualified evidence

### Testing

**Proposed; NotRun.** Within the archived fixture boundary, compare quote result with and without an unrelated stored row using only local scripted states. Assert no returned outcome implies payment or entitlement applied. NotRun.
