# tenancy_gate.rs design contract

**Contract:** TRUST7-005 · **Owner lane:** API server · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/tenancy_gate.rs). Pinned source sampled (07be3420b4a726b306ac9cc1e6a1fad4ec355f24). Opening lines were sampled; proposed behavior and test coverage below are not verified runtime claims.

## Owned behavior

Resolve membership, tenant and Book with current owning authorities before protection handoff. Client metadata cannot set scope.

## Boundary and compatibility

The API enforces public versus protected routing and delegates current identity, scope, effect and storage decisions to the owning components. Acceptance means route behavior, not production verification. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

TenancyGateDenied stops dispatch. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST7-005-A1

Revoke membership just before mutation and observe no owner effect. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Current scope drives protected HTTP admission

### Ownership

This file owns trusted caller and Book-context handoff to independent owner authorization.

### Does not own

This file does not own issuing Book grants, accepting payment as membership, or making a ledger decision.

### Invariants

Maintain ordinary legacy routing and protected owner checks. In a protected route, authentication and paid entitlement do not imply current Book membership. Pass current, independently authorized scope to the owner. Denials and stale membership must not reveal titles, counts, existence or prior cached response.

### Integration

~~~text
Authenticated scoped request and current Tenancy evidence
   ↓
Current scope drives protected HTTP admission
   ↓
Protected handler and typed access error
~~~

### Scalability

Bound context resolution and do not reuse permissions between Books; current owner gate still required.

### Determinism

Pin requested Book, actor and capability for one operation; evaluate changed membership at new decision point.

### Resource safety

Suppress forbidden metadata on denial and avoid caching protected decisions beyond permitted currency.

### Errors

BookContextUnavailable, CurrentMembershipDenied, ScopeMismatch.

### Serialization

Authenticated scope handle, route capability and minimized denial code.

### Testing

**Proposed; NotRun.** Authenticated paid user loses Book role: protected request returns denial without title, record count or metadata.
