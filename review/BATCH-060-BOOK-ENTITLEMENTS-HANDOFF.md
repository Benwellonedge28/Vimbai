# Book subscription entitlements: implementation handoff

Design only; No commercial activation, charging, plan change, provider request, or runtime test. [Contracts](BATCH-060-OPERATION-INDEX.md) · [Source trace](BATCH-060-SOURCE-TRACE.md) · [Reconciliation](BATCH-060-RECONCILIATION.md) · [Acceptance method](BATCH-060-ACCEPTANCE-METHOD.md).

## Pinned behavior and naming

The pinned Invoicing billing source stores Book-scoped plans, applies legacy default limits when missing, and creates a scoped subscription record with active status based on an accessible plan. Its upgrade preview is a pure calculation from a fixed tier table; it does not read a stored offer or prove that a charge or plan change occurred. Preserve those legacy routes, DTO defaults and outputs as compatibility behavior, not authoritative pricing or entitlements. The Go gateway configuration lists subscription-plan forwarding; a configured mapping is not an exercised route. Resolve route ownership and exact response compatibility before any cutover. Flutter's pinned offline Book creation case expects failure when the engine is unreachable; this design assumes already enrolled, readable local records and makes no claim that new offline enrollment works.

Use distinct types for CommercialSubscriptionId, WebhookSubscriptionId, EventConsumerSubscriptionId, and report-distribution subscription references. An events cursor and webhook delivery acknowledgment never stand in for a verified commercial term. Retain old public wire names on legacy routes. No existing payments, event subscribers, role grants or Book types are automatically modified.

## Product decisions

Personal Basic is free essential local recordkeeping, without managed cloud service, managed storage/backup, budgeting, or financial analysis. An ordinary authorized raw record read or policy-qualified raw export is not a premium analysis calculation. A lapsed plan does not erase existing records or automatically permit premium computations on them. Personal has no default trial. Other Book profiles have only their independently approved catalog, trial and terms; do not infer offers by copying Personal. Hustle pricing suggestions and offer tiers remain draft until explicitly approved, and this package does not activate a plan or assign prices.

## Decision contracts and storage

- **Catalog owner:** immutable OfferRevision with Book profile, capability set, price/currency/interval if approved, feature policy version, effective half-open window, separate explicit approvals for availability and commercial terms. Keep predecessor IDs. A newer public offer does not rewrite existing terms.
- **Commercial evidence owner:** CommercialSubscriptionId, beneficiary scope, Book relation, exact TermsRevision digest, effective interval, source identity and revocation/cancellation evidence. Provider notice enters a scoped immutable observation log and is deduplicated by source environment, merchant, event ID and digest. Changed digest under same identity goes to conflict. Admit an authenticated event only as evidence, then resolve agreement and owner policy with scope, exact term, amount if applicable, and causal revision. Refund, cancellation, payout evidence and chargeback remain independent; no policy guess or automatic external action.
- **Entitlement decision authority:** evaluate versioned product feature classification, qualified commercial/free grant, current authorized tenant/Book/member/device action and runtime mode separately. Only the corresponding authority can issue the related receipt. Proposed states: Allowed with decision cut and restrictions; NotEntitled; Forbidden (avoid foreign existence disclosure); NeedsRefresh; PendingEvidence; ServiceUnavailable; Unsupported. No gateway header, provider ACK, membership boolean, or local UI state overrides these gates. For privileged queued execution recheck authoritative fences before each new protected effect; an already committed original outcome may be looked up with current read access, not re-executed.
- **Version fences and audit:** transactionally persist expected subject revision, grant transition, scoped outcome and outbox once; consumer receipts use source and owner event identities. Unknown outcomes resolve the original OperationId and digest; no new intent, billing attempt or device enrollment. Store effective time and received/recorded time separately; use trusted monotonic cut and explicit precedence, not device wall-clock arrival. Minimal logs: decision code and opaque scope/revision refs, no payment credentials or private record content.

## Offline and transition oracle

| Case | Inputs | Required result |
|---|---|---|
| B0 | Enrolled Personal Basic user, current local record access, offline | Local baseline remains available; no managed service or new premium work |
| B1 | Synthetic paid term, local data authorization revoked | Deny protected data access despite commercial grant; no disclosure through cache |
| B2 | Synthetic paid term at instant before exclusive end, service outage | Qualified prior scope remains evidence of term; managed operation may still be unavailable; no new renewal inferred |
| B3 | Same term at its exclusive end, no successor evidence | No new managed admission; preserve independently authorized local reads and original records |
| B4 | Late observed event for old term after authorized new revision | Preserve observation, do not overwrite successor or repeat effects |
| B5 | No current Book enrollment and engine offline | Do not imply offline enrollment works; report unavailable/pending according to actual route |

An existing authorized premium artifact and a request to regenerate it are different operations. For cached protected reads enforce device and actor authorization within bounded staleness and revocation policy; when those controls cannot be established, lock affected data without deleting it. No managed-backup guarantee is inferred from preservation; retrieval of old managed archives requires separate lifecycle policy, availability and authorized key access. Do not erase, revoke record keys, remove old entries or queue new uploads due solely to expiration, downgrade or catalog rollback. Standalone explicit deletion and retention policies remain independent and scoped.

## Ticket and release order

1. Inventory actual legacy billing and gateway paths and snapshot pinned request/response shapes. Separate commercial and event subscription names and introduce explicit versioned ownership boundaries without modifying legacy defaults.
2. Design the catalog, provider observation/term store and admission proof ledger. Implement authorized mappings, idempotent source and outcome records and monotonic per-owner revisions using native Safe Rust. Every Rust file gets a Markdown companion.
3. Bind the frontend and runtime typed policy. Test false-equivalent plan labels, legacy Active metadata, Personal baseline exclusions, independent lack of permission and independent service outage.
4. Implement already-enrolled local continuity, lease freshness checks and managed intake fencing. Verify B0–B5, stale device, restart, pending results and restoration of a pre-expiry archive without resurrecting rights. Preserve raw data and explicitly separate issued artifacts from premium recomputation.
5. Qualify with isolated archive byte checks, grant and device revocation replay, route compatibility, synthetic no-billing tests, and immutable release artifact digests. Skipped CI is NotRun; rollback pauses new mutation paths, not private authorized historic reads and verified outcome resolution.
