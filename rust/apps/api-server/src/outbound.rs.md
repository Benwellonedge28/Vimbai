# outbound.rs design contract

**Contract:** TRUST8-011 · **Owner lane:** API server · **Status:** Proposed · **Acceptance:** NotRun

**Source:** [Pinned Rust file](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/apps/api-server/src/outbound.rs). Pinned source sampled (845fa3f52775a407d8930ccc81e8db91a76c4442). Opening lines sampled from the pinned API source or test. Coverage and behavior below are proposed, not runtime claims.

## Owned behavior

Validate explicit approved destination, scope and allowed egress profile before outbound delivery; use safe diagnostics and separate receipts.

## Boundary and compatibility

The API enforces public versus protected routing and delegates current identity, scope, effect and storage decisions to the owning components. Acceptance means route behavior, not production verification. Preserve existing exported meaning and accepted data during implementation. Check pinned behavior and consumer fixtures before altering any compatibility interface. Proposed outcome names are semantic labels, not new public Rust or wire types. Implement in Safe Rust with qualified dependency contracts; no claim about the current transitive dependency closure.

## Failure and recovery

OutboundRouteUnqualified emits no external request. Distinguish operation failure from unknown effect after handoff; when relevant, resolve exact original scoped intent and durable receipt without reissuing under a new identity.

## Acceptance fixture TRUST8-011-A1

Change destination before dispatch to unapproved region and observe no send. Record build/profile, exact input revisions, result classification and independently observed owner effects. Keep this fixture NotRun until matching execution evidence is available.


## Batch 109 readiness rider: Distinguish unsupported transport and observed delivery

[Review scope](../../../../review/BATCH-109-GATEWAY-ENGINE-PACKET.md). Existing design and scoped repository observations reconciled in this gateway and engine packet. The following is proposed protected-profile behavior, not confirmation that all named fields, guarantees or latest routes already exist. Pinned source blob: `845fa3f52775a407d8930ccc81e8db91a76c4442`. Retain prior compatibility semantics and deliberately version any functional change.

**Owner and boundary:** Webhook sender adapter, no autonomous contact here

**Typed input and preconditions:** Authorized delivery intent, declared scheme/provider capability, exact dispatch ID/digest; pinned PlainHttp does not deliver HTTPS..

**Required result:** Preserve compatibility reason and explicit NotSupported or Failed. Only separately approved adapter can obtain accepted/acknowledged outcome bound to dispatch.

**Failure/no-effect boundary:** Never downgrade transport automatically or report delivered from configuration. This packet triggers no actual outbound sends.

**Acceptance cases (NotRun):**

- B109-05-A: Declared HTTPS with this adapter returns unsupported with no alternative dispatch.
- B109-05-B: Approved mock adapter accepts but no recipient acknowledgment leaves Accepted, not Delivered.
