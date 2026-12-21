# Domain Security contract: protected operations

**Proposed repository-side reconciliation at `ddae2b599eecf9032955ce2d6fa2698e358ccd1d`. Owner review required.** Access Control Design §§2.1, 6 and 70 names this exact target and treats separately held local functionality as authoritative. The repository did not contain an approved standalone contract, and the owner confirmed no verified approved standalone is available. This draft consolidates Revision 211 and still requires review before approval. Do not claim that it is an existing authority. Security Design §§4, 7, 10–19, 20–25 and 35 supply the controlling intent. Logical fields below are not Rust symbols, wire fields or storage columns.

## Decision ownership and scope

The Domain Security evaluator owns protective composition and the resulting decision. Platform Identity attests current actor/session/factor assurance; Domain Identity attests scoped economic-party facts only. Tenancy attests current membership, and Books supplies current Book identity/lifecycle and scope. RBAC supplies the required permission baseline; ABAC supplies applicable rule outcomes and obligations. Workflow coordinates tasks; the established approval or factor authority attests evidence of obligation completion for Security to validate. Application orchestrates. Ledger Services coordinates financial operations; Ledger Core owns validation, financial invariants and the canonical effect; the qualified execution/persistence owner commits atomically and attests durability. No role result, risk score, MFA display status, audit event or compatibility simulation may authorize a protected operation independently.

Inputs: canonical operation and parameters, actor/session, tenant/Book and resource identity, applicable authority revision, trusted time/freshness, policy profile and revision, budget, independently attested facts, and any approval/step-up evidence. The caller must not fill missing required identity, amount, scope, or provenance with a default. Exact typed money and the original canonical operation are preserved across all approval and execution boundaries. No assumption that input receipt IDs were generated or verified by the owner.

## Evaluation and effect boundary

1. Resolve the declared route profile and exact operation, including authority for its mode. If admission, requisite facts, scope, policy revision, or canonicalization is uncertain, stop before dispatch. Gate protected replay and status access too; tracking a known attempt does not confer disclosure rights.
2. Bind current authority and operation to the evaluation. Require RBAC baseline and the applicable Book rules; consume bounded ABAC outcomes. A required model with incomplete evidence is indeterminate, not inapplicable. A denial takes precedence. A pending obligation yields no executable permission. Externally returned outcomes use a disclosure policy and do not expose private attributes or decision rules.
3. Accept step-up or approval only from the named issuing authority for the same actor, operation, tenant, Book, policy revision, and applicability window. Preserve separation of duties. A changed operation, expired proof, or revoked authority invalidates its proposed use. Legacy simulations, compatibility MFA, and historical KYC status cannot satisfy positive assurance. Current evidence from one path does not qualify other aliases or modes.
4. Pass the protective outcome to orchestration. Before the effect owner accepts the operation, required authority must still be current at the qualified owner/persistence barrier. If the deployment cannot attest this barrier for its mode, keep the protected effect unavailable. The policy evaluator does not post, delete, issue a financial receipt, or implement storage. A durable acknowledgement requires approved effect-owner and persistence evidence.
5. If execution was already accepted or its outcome is uncertain, cancellation, revocation or an unsuccessful response must not be reported as proof of no effect. Use the original attempt identity with its outcome owner; never resubmit on ambiguity. Apply current disclosure authorization to the result independently, keeping the actual owner outcome unchanged if disclosure is refused.

## Access evidence and compatibility

The evaluator's audit record may bind opaque scope, operation and policy revision references, evidence provenance, outcome class, and authorized owner handoff reference. Exclude credentials, raw factors, private attributes and payment/document contents; use authorized audit custody, not telemetry. Decisions for legacy first-match simulations are informational. Offline staging may record intent within its approved scope but may not claim a protected effect without qualified current authorization and outcome evidence; no new crypto, online access, or offline profile is activated by this contract.

## Acceptance gates (Not Run)

| Owner | Independent check | Blocking result |
|---|---|---|
| Security, RBAC and ABAC | Fully scoped approval binds one operation. Changing only its revision or amount must cause no owner dispatch, while the original qualified tuple can reach the owner. | Reused approval, defaulting or indeterminate execution. |
| Platform Identity and API | Same protected request with verified current factor versus a compatibility-only status. Inspect trusted assurance origin and owner dispatch. | A legacy or unknown assurance is accepted, or alias falls back. |
| Security, Services and persistence | Fence a revocation before the effect barrier, then separately deny disclosure after a confirmed effect; compare owner effect/receipt and audit. | First case changes owner state; second fabricates a failure receipt, reverses the effect or leaks the result. |
| API, Gateway and deployment | Compare exact inventoried protected methods and aliases across admitted ingress modes; confirm independent owner evidence for each. | Untraced method, topology, route ordering, backing semantics or mandatory feature. |

No source, build, deployment, factor, key-provider, replay, or transaction tests were run. Review the consolidated Revision 211 candidate against the accepted governing designs and ADRs; record accountable approval, allowed provider dependencies and the actual persistence handoff before implementation sign-off. No prior approved standalone contract is assumed.


## Batch 116 reconciliation: authority review before protected implementation

This document remains a repository-side proposal. The exact governing `SECURITY_CONTRACT.md` was not present at the pinned repository path. Map the supplied Revision 211 source clauses and obtain owner approval before treating this draft as policy authority; no separately verified approved copy is available. A positive legacy evaluator result cannot admit a protected action. A commit guard is preparation, not evidence of effect; verify live bindings at the commit boundary and reconcile an ambiguous result through the original attempt. See the [cutover gates](../../../../review/BATCH-116-CUTOVER-GATES.md).


## Revision 211 consolidation for owner review

**Status: Draft for review. Not approved or implemented.** There is no separately verified approved standalone contract to replace. This appendix reconciles the six supplied Revision 211 sources with the pinned GitHub PR. It adds requirements to the preceding draft without deleting its existing text. Existing accepted decisions, supported interfaces and source behavior are retained unless a separately reviewed, versioned change explicitly resolved them. A discrepancy between observed behavior and proposed protection is an open compatibility gate, never proof that the proposal is running. This document introduces no new crate, active workflow, wire schema, implementation dependency, permission grant, or cutover.

### Authority and compatibility register

| Boundary | Authoritative input and output | Security's role and rule when authority is missing |
|---|---|---|
| [Common](../../common/COMMON-DESIGN.md) | Canonical IDs, exact Money/currency/decimal and applicable encoding semantics. Qualified source supplies precision, provenance and version; Accounting selects business policy where required. | Bind exact typed values and canonical command bytes; check scope, scale and limits. No implicit float conversion, invented rate/zero, two-decimal fallback or independent arithmetic; preserve parsing profile and historical bytes. |
| [Ledger Core](../../kernel/ledger-core/LEDGER-DESIGN.md) | Pure, store-free canonical journal invariants, balancing, exact effect semantics and proof verification. A Core result is not an executed posting or durable receipt. | Protect admission and verify provenance; never reimplement validation, chain construction, monetary semantics or posting. Core validity by itself is not authority or a durable acknowledgement. |
| [Ledger Services](../../kernel/ledger-services/LEDGER-SERVICES-DESIGN.md) / persistence | Coordinates posting/reversal and reconciles or verifies results without independently authorizing or committing them. The qualified execution layer and database adapter own atomic commit, durable uniqueness and persistence evidence. | Require guard consumption and exact original-intent binding at the owner commit. Guard, queue acknowledgement, outbox event and prepared result are not journal receipts. Read authoritative outcome after an uncertain response; no automatic second posting. |
| [Accounting](../accounting/ACCOUNTING-DESIGN.md) | Recognition, treatments, estimates, period/disclosure policy, financial meaning, and applicable business approvals. | Enforce who may act or see which facts, and bind approved financial evidence without interpreting accounting standards, selecting postings or rounding policies, or treating access as financial recognition. |
| [Access Control](../../platform/access-control/ACCESS-CONTROL-DESIGN.md) | Roles, grants, assignments, RBAC/ABAC semantics and authoring checks. | Compose validated entitlements with scoped protective controls. The signed authority may contain an immutable compilation of validated entitlements; it is neither a second mutable entitlement database nor an alternative authorization path. |
| Platform Identity / Domain Identity | Current principal/session/factor, assurance and verified recipient facts / economic-subject and representation evidence. | Bind exact issuer, scope, evidence revision and freshness. Economic representation, KYC evidence and historical login do not create membership or action authority. |
| Tenancy / Books / Offline Sync | Current association, membership and generation / Book identity and lifecycle / replication and device sync. | Preserve [ADR-010](../../../../docs/decisions/ADR-010-tenancy.md): independent Books use their own ownership/membership; attached Books require qualifying organisation context without direct-book fallback; no ordinary detach or implicit reassignment. Recovery and portability cannot resurrect grants. |
| Workflow / Runtime / Audit / Regulatory / key providers | Task coordination and scheduling / verification or engagements / applicability / physical keys and vetted primitives. | Own policy evidence, approval validation and containment eligibility, not external task execution, regulatory certification or physical custody. Lack of an applicable policy, provider or proof stops the dependent protected operation. |

### Logical operations (not exported Rust or wire names)

| ID | Required input | Result and effect boundary |
|---|---|---|
| SE-01 Validate | Author authority, typed candidate revision, scope, controls, obligation schema, provider profile, validation budget. | Canonical candidate or typed validation refusal; no activation, dispatch or access change. |
| SE-02 Publish | Validated candidate; exact digest and scope; trusted proof and reviewers; authority/key generations; expected active pin or explicitly allowed genesis; trusted time. | Advance one pin atomically and capture publication evidence; a losing concurrent successor or stale/revoked proof leaves the current pin unchanged. Historical evidence and explicit supersession retained. |
| SE-03 Evaluate | Canonical actor/action/resource/intent; membership, entitlement, trusted context; authority/policy revisions; qualification and resource budget. | Permit, Deny, ApprovalRequired, StepUpRequired, or Indeterminate. NotApplicable applies to the named optional control only. Multiple obligations remain explicit; completing one cannot erase another. No mutation by the evaluator. |
| SE-04 Validate obligations | Same decision and intent; expected obligations; reviewer/issuer authorizations; distinctness, quorum, expiry, invalidation and factor proof. | Verified bound obligations or reasoned refusal. Workflow status or caller assertion alone is insufficient. Never extend an existing proof's validity because current defaults changed. |
| SE-05 Revalidate and consume | Owner's atomic boundary, exact intent, original operation key, currently valid expected pins and fences, durable idempotency read. | Same verified operation proceeds once, conflicting reuse refuses, or unknown outcome resolves by original identity. Consume effect-bound use with the effect or neither, unless the owning approved contract explicitly defines a separate operation. |
| SE-06 Verify owner outcome / issue separate policy evidence | Authoritative outcome and applicable durability proof, original evidence bindings, validated signing purpose and disclosure scope. | Only the qualified execution/persistence owner supplies durable financial outcome evidence; Ledger Services verifies its binding. Security may verify/reference that evidence and issue distinctly typed policy/audit evidence through authorized custody. Its evidence cannot prove posting on its own or be consumed as permission. A guard, audit record, diagnosis or transport acknowledgement is not an owner receipt. |
| SE-07 Verify delegation / offline authority | Origin and leaf, chain and proof revisions, exact actor/Book/device or peer, explicit attenuated scope and budget, validity, sequence and current containment. | Bounded purpose proof or refusal; delegation never widens scope, budget, lifetime or assurance. Provisional staging is not durable posting or publication. |
| SE-08 Contain and qualify recovery | Signed incident and lifecycle transition evidence, scoped actor authority, exact destination, independently verified checkpoint/readback as applicable. | Scoped protection or recovery eligibility; no direct Book reassignment, financial mutation or production activation by inference. |
| SE-09 Verify portable evidence | Manifest, exact target and purpose, trusted keys/pins, declared profile and bounded evidence inputs. | Distinct digest match, provenance/trust, completeness, policy compatibility and authorization outcomes; none implies others. Independent verification is not authorization to open, import or enroll a writer. |

### Admission state and compatibility rules

1. **Resolve and bind.** Admit only known profile, owner, scope kind and action semantics. The canonical evidence record binds schema/version, encoding profile and command digest; stable original operation ID; actor/session and resource scope; issuer and provenance; required policy/authority/credential/membership or device generations; current time window; obligations; and disclosure purpose. Missing critical evidence cannot become a default scope, amount, role, label, policy, or capability. Scope IDs are namespace-aware. Budget exhaustion, malformed evidence, provider unavailability and indeterminate decisions are not permits. Separate redacted public reasons from private audit facts.
2. **Compile and publish.** Use one verified signed policy pin or a revision vector explicitly published as a coherent unit. Validate author, client/schema compatibility, expected predecessor, reviewer scope and trusted key lineage. Distinguish first activation, successor, reload and independent checkpoint. Publish atomically, never mixing a current protective snapshot with stale or draft entitlements. Legacy first-match simulation and its four compatibility clearance labels remain supported on the applicable surface; configured rank/compartments and unknown-label rejection govern a qualified strict profile. Keep historical protocol names/suite identifiers and signing contexts byte-exact; new profiles require approved negotiation and no silent downgrade.
3. **Protect the effect.** Check current policy activation, membership/association, credential/containment epochs, factor/approval scope, exact financial inputs and cancellation under the owning atomic effect boundary. Conditional or pending obligations never dispatch a protected effect. Persist obligated evidence and required consumption consistently with the effect. Refuse protected execution on an unsupported topology; an explicitly admitted proposal may remain noncommitted. Never use a compatibility alias, duplicate route, report endpoint, or transport shortcut to weaken the guard.
4. **Resolve outcome and disclosure separately.** Before-effect rejection is not a committed effect. Lost response, ambiguous crash, or revocation after the effect does not prove failure. Lookup the original operation with exact scope and command identity; same intent can resolve to existing result, conflicting content refuses. Current disclosure policy may withhold an existing receipt without reversing the effect or implying absence. Keep canceled vs unknown vs committed evidence distinct.
5. **Recover without widening scope.** Recover authorized exact bytes and their metadata at a declared cut; verify trusted checkpoint or ledger prefix, independently test isolated restore and verify owner readback. Separate archive verification, destination residency, disclosure and writer activation; enforce current protection and recovery fencing even for old authenticated archives. Portable and offline evidence may preserve prior validity but never silently authorize new effects. Restore old read compatibility without restoring revoked users, stale policy pins or duplicate writers.

### Existing capabilities to retain

Preservation covers contracts, safe compatibility behavior and historical evidence, not a promise that every proposal is already implemented. Keep existing source modules and entry points, test and wire shapes, purpose IDs and original records until owner-by-owner compatibility is proven.

| Capability family | Preserve / verify before any replacement |
|---|---|
| Policy, snapshots and concurrency | Scoped authored policies, active signed publication, pinning/checkpoints, anti-rollback, coherent RBAC/ABAC evidence, resource bounds, activation and commit races. No unscoped default authority. |
| Approvals, obligations and delegation | Maker-checker, distinct reviewers, quorum, separation of duties, warning/challenge acknowledgement, expiry/invalidation, binding and attenuating delegation. Keep adapter defaults and old evidence decoders as explicitly versioned compatibility, not new permission defaults. |
| Book protection, classification and compatibility | Report/input completeness, privileged and external sharing, invitation and recipient/role/wrapped-key binding, restricted projections, per-Book recovery constraints, legacy label and evidence shapes. No new access from imports, disclosure-only exports, or display classification. |
| Cryptographic and key policies | Existing domain identifiers, supported suite profile including historical ES256 v1 semantics, key separation, independent custody/recovery, pin/trust transitions, revocation/rotation and format limits. Qualify provider and migration independently; no ad hoc protocol substitution or disclosure of key material. |
| Data protection, recovery and verification | Authenticated backup/portable envelopes, protected staging, archive/key/scope context, isolated restore, exact readback, authorized retention and destruction, complete scoped record linkage, ledger/report verification and independent checkpoint and policy-receipt verification tools. |
| Exact monetary protection and finite resources | Canonical amount/currency binding, qualified Common Money parsing and explicit rounding evidence, explicit supported evidence/byte/record/CPU budgets, bounded processing, cancellation/release and fair admission. Unknown required evidence never turns into a fallback allow; oversized input never masquerades as complete. |
| Compliance, risk and diagnostics | Versioned control/edition coverage, scoped exception evidence and independent review, explicitly advisory risk findings, safe redaction and correlation. No global certification, financial-risk ownership or automatic entitlement. |
| Incidents, quarantine, offline and sync | Existing incident checkpoints and verified containment/release; provisional validated offline intent; current device/actor and sequence checks; registered peer/key separation and exact checkpoint ordering. No new trust from reconnect/restore; replicated, accepted, posted and disclosed outcomes are distinct. |

### Acceptance and approval gates (not executed for this draft)

- **SC-A1 Authority publication (SE-01/02; B201-03).** Valid current reviewed successor advances one pin; stale/revoked signer, stale expected pin and competing successors cannot replace it. Old evidence is verifiable without reopening authority.
- **SC-A2 Protective composition (SE-03/04; B201-03).** Same verified command with required evidence may reach its owner. Unknown scope, stale membership, unresolved factor, wrong bound exact amount, inappropriate reviewer or incomplete obligations produce no protected dispatch. Per-scope and per-route result; simulation is never consumed.
- **SC-A3 Commit and retry (SE-05/06; B201-04).** Compare revocation before the fence, lost acknowledgement after durable commit, and duplicate retry/conflicting payload. Read owner journal/receipt and obligation state. Pre-effect failure leaves no durable effect, post-commit retry resolves original identity, and unqualified disclosure never reveals it.
- **SC-A4 Association and migration (B201-01/02/05).** Associated Book cannot use direct-book fallback or ordinary detach. Independent Book keeps legitimate scoped access. Preserve original IDs, history, archived evidence, writer isolation and stable compatibility interfaces during migration; no broad grant or duplicate writer.
- **SC-A5 Recovery and offline evidence (SE-07–09).** Verify isolated copy and exact owner readback independently of staging and metadata. Revoked device or stale authority cannot publish on reconnect. Current independent authority is required before activation, even with valid prior evidence and data.
- **SC-A6 Generic consumer and existing capabilities.** New authorized anonymous fixture consumer uses the same typed boundary without modifying Security evaluator source. Compare existing callers by action, scope, purpose/encoding version, result type, ordering, side effects and evidence. Test provider limits and privacy-safe errors; don't retire an adapter on an unexecuted scenario.
- **SC-A7 Approval gate.** Record accountable owner, pinned governing designs/ADR, disposition of B201-01–05, exact ingress/dependency/atomic-provider inventory, reviewer decision and artifact digest. Design approval and production release evidence are distinct; no approval or test pass is inferred here. Any unresolved mandatory owner conflict stays blocking for the affected change. Apply the [protected route and provider qualification matrix](../../../../review/BATCH-118-PROTECTED-ROUTE-QUALIFICATION.md); a source match does not qualify a runtime deployment.

### Revision 211 source trace

| Verified archive document | Sections/decisions integrated here |
|---|---|
| SECURITY.md | Preserve and reconcile; protected-engine anchors; protected financial intent, evidence, monetary and recovery boundaries. |
| AUTHORITY-PORT-CONTRACTS.md | Shared protocol envelope; SE-01–09; Revision 203 transition table; scope, Access Control and Tenancy integration. |
| SECURITY-PUBLICATION-AND-EVIDENCE.md | Signed coherent entitlement compilation, pin advancement, preserved approval/delegation and concurrency semantics. |
| SECURITY-REMAINING-FAMILIES.md | All listed Security family capabilities and concrete cross-owner decisions, consolidated without treating proposed interfaces as source. |
| IMPLEMENTATION-BLOCKER-REGISTER.md | B201-01–05 preserved, with explicit design and implementation closure separation. |
| MIGRATION-AND-ACCEPTANCE.md | Rollout/rollback, G05/G07–G10/G12–G15, Revision 203 linked cases and the relevant Revision 204 migration evidence boundaries. |

This is a review candidate for the existing PR. It does not replace the Revision 211 archive or certify clause-level equivalence for its unrelated designs.


### Authority review correction (still subject to approval)

The reviewed boundary is: Accounting defines intent and policy; Access Control supplies entitlement; Security qualifies protective admission; Ledger Core validates the canonical financial effect, without storage; the qualified execution layer and persistence adapter alone record and attest durable commit. Ledger Services coordinates and verifies the owner's result. Workflow status is not an authoritative approval. Test the distinction by giving the same authorized valid effect a prepared guard and then, separately, an independent durable receipt. Only the second can produce Posted; a lost reply must resolve through the original operation ID. A displayed receipt, stored state label or log line alone cannot serve as the second proof. Fixture not executed.


### Owner-review clarification: decision, independent authority evidence and result (Proposed; NotRun)

Preserve the established independent owners and historical compatibility. Security decision evidence and authority/scope revision references are administrative facts; neither replaces Identity's authenticated-subject evidence, Tenancy's organisational/Book scope facts, nor Access Control's grant records. Accounting owns financial interpretation; Ledger Core owns mathematical validation of the canonical effect; qualified execution/persistence owners attest durable results; Ledger Services coordinates and verifies the owner's result. Preserve transaction and result identity references without replacing the owning records. A Security decision cannot attest a payment, journal write, disclosure or durable result. No new entitlement, role, custody, accounting or posting authority is introduced by this clarification.

Evidence status records distinguish explicit denial, indeterminate assessment, stale or unavailable source evidence and unknown independent owner outcome. Missing outcome is not rejection, rollback or success. Display labels and documentary statements are not equivalent to an independent result. Historic metadata retains original scope and source edition even when a newer edition exists; it does not confer current access. Consent, disclosure purpose and redaction markers remain scoped references from the responsible owners. Evidence projections contain only permitted minimum metadata, never credentials, raw claims or underlying private records. Do not substitute absence or zero for withheld content.

Proposed isolated acceptance (NotRun): a mock decision descriptor D1 is supplied with an absent independent ledger-result pointer; D2 is supplied with a different original result descriptor, and a third example has an explicitly denied assessment. The reader preserves decision versus independently reported outcome, including unknown versus denied, without causing any external effect. Two synthetic authority descriptors with identical display label but distinct original Book/scope editions remain separate. Two fictional consent-review rows with different audience references show separate coverage and a redacted marker, never protected content. No policy computation, credential processing, permission issuance, posting or actual disclosure is performed.

All existing contract text and approval gates remain intact. This clarification does not approve the Revision 45 archived governing draft, supersede any approved policy, change any live authority or establish production readiness. The accountable owner must review the exact proposed document bytes and approve separately; further architectural review, compatibility and acceptance execution remain NotRun.

<!-- Standard ten-section synopsis, owner-approved formatting only; not a superseding policy. -->

# Ownership

This file owns the existing Security protected-operation contract documentation, with independent scope, decision, and outcome evidence boundaries. The following standard-format synopsis preserves all prior contract bytes, authority review corrections and acceptance gates; it is not a replacement or additional governing rule.

# Does not own

This file does not own Identity-owned account evidence, Access Control grant records, Tenancy scope, Ledger posting and result evidence, Accounting semantics, actual authorization or privacy-policy changes. Existing approval and release gates continue to govern.

# Invariants

An administratively recorded protective decision does not prove a protected effect, independent ledger outcome or current access. Historical scope and source editions survive supersession. Consent and classification references remain owner-supplied facts, not inferred permissions.

# Integration

```text
Independently supplied scoped review and result references
   ↓
Security contract documentary evidence view
   ↓
Authoritative owner review and qualified downstream evidence readers
```

# Scalability

No semantic limit is imposed on eligible scope, decision and result evidence references. Enforce configured bounded documentary inspection and explicit incomplete coverage; no live protected-operation procedure is specified here.

# Determinism

Fix original scope, source edition, reference identity and reported independent status. Preserve distinct historical versions; a matching display label cannot substitute for independent outcome evidence.

# Resource safety

Keep confidential evidence and credentials outside this documentation. Retain only permitted minimum metadata, safe bounded reads and explicit redaction or withheld status. No external service request or protected effect is authorized.

# Errors

Separate explicit denial, stale or unavailable source, indeterminate review and unknown independent owner outcome; never infer rollback, success or permission from absence. Keep compatibility gates and historical error semantics intact.

# Serialization

Versioned scoped references, original authority and source edition, review disposition, independent result reference and evidence-completeness/redaction markers. Unknown, withheld, absent and zero remain distinct; no newly executable policy or wire interface.

# Testing

Proposed documentary acceptance (NotRun): mock D1 has no independent ledger outcome; mock D2 has a separately supplied original result reference; D3 is explicitly denied. Preserve three distinct observations. Same-label scope references remain distinct by original edition. No operational acceptance, protected provider qualification or governing approval is asserted.
