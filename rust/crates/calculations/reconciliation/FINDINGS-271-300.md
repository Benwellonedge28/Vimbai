# Findings OVL-271–300 — individual reconciliation

All are indirect; original owners remain authoritative. Design acceptance gates only; no source tests executed.

## OVL-271 — Mandatory scope and trusted actor context

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `apps/api-server`, `adapters/gateway`, `application`, `platform/tenancy`, `security`, `runtime`.
- Original destination: Identity establishes actor evidence; Application requires declared operation scope; API/Gateway/Runtime enforce trusted ingress and local actor binding, not arbitrary client headers.
- Original acceptance: Test missing/blank/forged context in gateway, direct engine and local runtime profiles; explicitly authorise Book-less operations.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

- Calculations decision: Exclude actor and scope enforcement.
- Specific acceptance gate: Same authorised operand set yields same result regardless of actor metadata; no identity dependency.
- Status: design reviewed; implementation evidence pending; not closed.

## OVL-272 — Missing Book versus authorised bootstrap

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `apps/api-server`, `application`, `platform/tenancy`, `platform/books`, `adapters/database`, `security`.
- Original destination: Tenancy owns existence and membership decision; Books lifecycle bootstrap uses explicit operation capability; Application rejects missing Book for ordinary financial mutations, preserving legitimate creation.
- Original acceptance: Missing Book cannot acquire financial rows through ordinary mutation; authorised creation remains functional; distinguish unavailable store from absence.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

- Calculations decision: Exclude Book bootstrap.
- Specific acceptance gate: Missing operand is an error, never create a Book.
- Status: design reviewed; implementation evidence pending; not closed.

## OVL-273 — Shared backend immutable identity and scope

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `adapters/database`, `platform/tenancy`, `application`.
- Original destination: Database must enforce immutable identity and scope at every native mutation door; Tenancy supplies verified scope and Application restricts mutation capability.
- Original acceptance: Reject ownership or identity changes even through direct backend calls; assert JSON and indexed identity parity and Book-scoped affected-row checks.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

- Calculations decision: Exclude identity mutation.
- Specific acceptance gate: Inputs remain unchanged after success and failure.
- Status: design reviewed; implementation evidence pending; not closed.

## OVL-274 — Shared optimistic concurrency and lost updates

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `adapters/database`, `platform/offline-sync`, `application`.
- Original destination: Database owns atomic compare-and-update; Offline Sync owns expected-version protocol; Application handles typed conflicts.
- Original acceptance: Concurrent writers using independent connections cannot silently overwrite each other; test stale revisions and retries.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

- Calculations decision: Consume immutable versioned operands.
- Specific acceptance gate: Different input revisions remain distinct; no optimistic-lock implementation.
- Status: design reviewed; implementation evidence pending; not closed.

## OVL-275 — Scoped edge identity and deletion

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `adapters/database`, `kernel/ledger-core`, `kernel/ledger-services`.
- Original destination: Database owns unambiguous edge endpoint identity and referential integrity; Ledger Core defines immutable financial relationships; Ledger Services reads verified relationships.
- Original acceptance: Test same-ID records across kinds and Books; deletion and traversal must never affect unrelated edges. Preserve transactional deletion for eligible records only.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

- Calculations decision: Exclude relationship persistence.
- Specific acceptance gate: No deletion or graph-store dependency.
- Status: design reviewed; implementation evidence pending; not closed.

## OVL-276 — Bounded shared query execution

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `adapters/database`, `platform/offline-sync`, `application`.
- Original destination: Database owns indexed seek and bounded streaming; Offline Sync consumes resumable pages; Application distinguishes complete processing from partial results.
- Original acceptance: Large Book and cross-Book discovery tests demonstrate bounded memory, complete traversal and stable continuation; no silent truncation.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

- Calculations decision: Complete bounded numerical processing.
- Specific acceptance gate: Sum 100001 unit operands to 100001; exhausted budget returns error, not partial success.
- Status: design reviewed; implementation evidence pending; not closed.

## OVL-277 — Canonical record identity in cursor traversal

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `adapters/database`, `kernel/ledger-services`.
- Original destination: Database owns canonical identity and stable cursor semantics; Ledger Services consumes complete verified read windows.
- Original acceptance: Reject mismatched IDs, test migration detection and cursor completeness with concurrent writes under a documented snapshot contract.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

- Calculations decision: Exclude cursor identity.
- Specific acceptance gate: Caller supplies complete snapshot; incomplete population cannot be labelled complete.
- Status: design reviewed; implementation evidence pending; not closed.

## OVL-278 — Account lookup ambiguity at commitment

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `adapters/database`, `accounting`, `kernel/ledger-core`.
- Original destination: Accounting owns account numbering policy; Database enforces scoped uniqueness and refuses ambiguous account resolution; Ledger Core validates authoritative account references.
- Original acceptance: Prove unique account number per Book or explicit versioned mapping; ambiguous or absent account must refuse posting atomically.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

- Calculations decision: Exclude account resolution.
- Specific acceptance gate: No account lookup dependency; absent required amount errors.
- Status: design reviewed; implementation evidence pending; not closed.

## OVL-279 — Journal durable uniqueness

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `adapters/database`, `kernel/ledger-core`, `accounting`.
- Original destination: Database owns durable constraints and atomic commitment; Ledger Core defines predecessor and reversal invariants; Accounting defines applicable reference policy. Preserve legitimate reference reuse and migrate existing conflicts without rewriting history.
- Original acceptance: Concurrent and alternative writer tests prove one successor and one permitted reversal; operation identity uniqueness is scoped and policy-aware.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

- Calculations decision: Exclude journal uniqueness.
- Specific acceptance gate: Repeated calculation returns same result without journal writes.
- Status: design reviewed; implementation evidence pending; not closed.

## OVL-280 — Account number uniqueness

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `adapters/database`, `accounting`, `audit`.
- Original destination: Accounting owns chart identity policy; Database enforces unique canonical account identity and rejects ambiguous historical records; Audit verifies migration.
- Original acceptance: Duplicate account numbers are refused or quarantined; historical postings remain intact.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

- Calculations decision: Exclude chart administration.
- Specific acceptance gate: No account-number uniqueness decisions.
- Status: design reviewed; implementation evidence pending; not closed.

## OVL-281 — Edge referential integrity

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `adapters/database`, `kernel/ledger-core`, `audit`.
- Original destination: Database owns typed scoped endpoints and referential integrity; Ledger Core owns financial relationship invariants. Choose global identity or composite endpoint identity through approved design.
- Original acceptance: Orphan and cross-scope edges refused; deletion cannot remove unrelated edges; migration detects ambiguity.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

- Calculations decision: Exclude persistent relationship validation.
- Specific acceptance gate: No edge mutation or storage dependency.
- Status: design reviewed; implementation evidence pending; not closed.

## OVL-282 — Canonical stored identity consistency

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `adapters/database`, `security`.
- Original destination: Database enforces kind-specific scope and canonical identity consistency; preserve valid global records; Security supplies verified scope, not a second identity store.
- Original acceptance: Mismatch between stored ID, scope and JSON refused; global and Book-owned kinds retain distinct rules.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

- Calculations decision: Exclude stored identity enforcement.
- Specific acceptance gate: No JSON/index identity reconciliation in math.
- Status: design reviewed; implementation evidence pending; not closed.

## OVL-283 — Atomic SQLite rollback version

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `adapters/database`, `runtime`, `audit`.
- Original destination: Database migration machinery must atomically update schema and version in both directions; Runtime coordinates maintenance; Audit preserves recovery evidence. Append migration steps, do not edit shipped history.
- Original acceptance: Crash injection at every rollback boundary leaves old or new schema/version pair, never mixed; refuse unsupported versions.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

- Calculations decision: Exclude database rollback.
- Specific acceptance gate: No schema or database dependency; preserve numerical version compatibility.
- Status: design reviewed; implementation evidence pending; not closed.

## OVL-284 — PostgreSQL active connection admission

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `adapters/database`, `runtime`.
- Original destination: Database owns bounded active connection acquisition and typed timeout; Runtime owns admission/deadline and blocking execution budgets. No duplicate pools.
- Original acceptance: Concurrent load respects configured active limit, deadlines and cancellation; no unbounded thread growth.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

- Calculations decision: Exclude connection admission.
- Specific acceptance gate: Explicit computational budget only; no connection pools.
- Status: design reviewed; implementation evidence pending; not closed.

## OVL-285 — Monotonic database ordering

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `adapters/database`, `platform/offline-sync`, `runtime`.
- Original destination: Database owns stable ordering with unique tie-breaker or transactional sequence; Offline Sync owns protocol sequence; Runtime/Common supply clock evidence without treating wall time as causality.
- Original acceptance: Equal timestamps and clock regression do not skip or duplicate cursor results; sync sequence independently verified.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

- Calculations decision: Explicit numerical ordering.
- Specific acceptance gate: Order-sensitive algorithms require supplied ordering and tie-breaks; no wall-clock dependence.
- Status: design reviewed; implementation evidence pending; not closed.

## OVL-286 — Protected PostgreSQL transport

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `adapters/database`, `infrastructure/security`, `security`.
- Original destination: Infrastructure Security owns deployment transport requirements; Database implements verified secure connection profiles; explicit approved local exception only, no silent downgrade.
- Original acceptance: Remote deployment rejects unprotected or unverified transport; certificate rotation and failure tested; local exception documented.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

- Calculations decision: Exclude transport.
- Specific acceptance gate: Offline execution with identical supplied operands yields identical result.
- Status: design reviewed; implementation evidence pending; not closed.

## OVL-287 — Sequence retrieval must preserve failure

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `platform/offline-sync`, `adapters/database`, `runtime`.
- Original destination: Offline Sync owns sequence semantics; Database supplies typed durable sequence retrieval; Runtime handles transient failures.
- Original acceptance: Only explicitly initialised Books return zero; inject missing, forbidden, malformed and unavailable states and refuse advancement.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

- Calculations decision: Preserve missing-input failure.
- Specific acceptance gate: Missing required operand errors; explicit zero remains valid where mathematically defined.
- Status: design reviewed; implementation evidence pending; not closed.

## OVL-288 — Atomic Book bootstrap

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `platform/books`, `platform/tenancy`, `platform/identity`, `security`, `application`, `adapters/database`, `audit`, `platform/offline-sync`.
- Original destination: Books owns lifecycle, Tenancy initial ownership, Identity/Security key policy, Application orchestrates, Database commits bootstrap atomically or uses recoverable intent.
- Original acceptance: Failure at each step leaves no usable partial Book; retry returns original outcome; encrypted profile requires valid key evidence.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

- Calculations decision: Exclude bootstrap orchestration.
- Specific acceptance gate: No Book creation or durable receipt.
- Status: design reviewed; implementation evidence pending; not closed.

## OVL-289 — Owner promotion and membership transition authority

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `platform/tenancy`, `security`, `application`, `platform/offline-sync`, `adapters/database`, `audit`.
- Original destination: Tenancy owns owner transitions and ADR-010 last-owner rule; Security and Application enforce authorised transition; Offline Sync replicates it, Database compares membership revision.
- Original acceptance: Test admin promotion, concurrent revocation, owner transfer and duplicate memberships against approved policy; no implicit privilege escalation.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

- Calculations decision: Exclude owner promotion.
- Specific acceptance gate: Numerical outputs cannot grant privileges.
- Status: design reviewed; implementation evidence pending; not closed.

## OVL-290 — Invitation acceptance and key availability

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `platform/tenancy`, `platform/identity`, `security`, `application`, `adapters/database`, `platform/offline-sync`, `audit`.
- Original destination: Tenancy owns invitation state; Identity/Security own recipient-bound key evidence; Application coordinates activation and Database atomic transition; Offline Sync delivers encrypted material.
- Original acceptance: Missing or invalid key does not activate an encrypted membership; retries recover receipt; concurrent acceptance/revocation has defined outcome.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

- Calculations decision: Exclude invitations and encryption.
- Specific acceptance gate: No membership activation or key management.
- Status: design reviewed; implementation evidence pending; not closed.

## OVL-291 — Device enrolment and revocation evidence

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `platform/identity`, `platform/tenancy`, `security`, `platform/offline-sync`, `application`, `adapters/database`, `audit`.
- Original destination: Identity owns device credential evidence; Tenancy membership; Security enrolment policy; Offline Sync replication cursor; Database and Application coordinate durable registration.
- Original acceptance: Bind device to authenticated principal and Book, prove credential and revocation checks, atomic enrolment receipt; no duplicate enrolment on retry.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

- Calculations decision: Exclude device registration.
- Specific acceptance gate: No credential or device state dependencies.
- Status: design reviewed; implementation evidence pending; not closed.

## OVL-292 — Membership departure and audit atomicity

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `platform/tenancy`, `security`, `adapters/database`, `platform/offline-sync`, `audit`, `application`.
- Original destination: Tenancy owns revocation and last-owner policy; Security invalidates access evidence; Database commits transition and audit intent; Offline Sync handles revocation propagation.
- Original acceptance: Crash between transition and evidence cannot lose audit; stale device cannot commit after revocation under defined offline policy.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

- Calculations decision: Exclude revocation and audit persistence.
- Specific acceptance gate: No membership mutation or audit write.
- Status: design reviewed; implementation evidence pending; not closed.

## OVL-293 — Strict sync pagination contract

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `platform/offline-sync`, `adapters/database`, `runtime`, `application`.
- Original destination: Offline Sync owns cursor semantics; Database indexed seek; Runtime configurable resource budgets; Application validates request contract. Preserve compatible defaults under ADR-004.
- Original acceptance: Reject malformed/fractional limits under versioned contract; stable cursor and no skipped or repeated entries during concurrent writes; bounded memory.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

- Calculations decision: Complete numerical populations.
- Specific acceptance gate: Reject fractional counts; partitioned exact sum equals full sum; no silent truncation.
- Status: design reviewed; implementation evidence pending; not closed.

## OVL-294 — Verified request actor context

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `apps/api-server`, `platform/identity`, `application`, `security`.
- Original destination: Platform Identity verifies credentials; Application accepts authenticated actor context; API translates trusted ingress evidence, never raw client assertions. Preserve missing-header refusals.
- Original acceptance: Test direct, gateway and local ingress with spoofed, absent, expired and valid identity evidence.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

- Calculations decision: Exclude credential verification.
- Specific acceptance gate: No raw header or authentication dependency.
- Status: design reviewed; implementation evidence pending; not closed.

## OVL-295 — Path-target Book authorisation

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `apps/api-server`, `platform/tenancy`, `application`, `security`.
- Original destination: Tenancy owns target membership policy; Application enforces operation-specific invitation/bootstrap exceptions; API resolves target before enforcement.
- Original acceptance: Test conflicting header/path Books, invited and revoked actors, and legitimate invitation acceptance.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

- Calculations decision: Exclude access decisions.
- Specific acceptance gate: Numerical result cannot authorise a Book operation.
- Status: design reviewed; implementation evidence pending; not closed.

## OVL-296 — Internal pagination cursor provenance

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `apps/api-server`, `adapters/database`, `security`.
- Original destination: API pagination owns cursor validation and binding to actor, Book, query and snapshot; Database performs indexed seek. Preserve published pagination contract.
- Original acceptance: Reject forged, cross-Book and incompatible cursors; verify stable complete traversal.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

- Calculations decision: Exclude cursor token management.
- Specific acceptance gate: No token parser; caller owns snapshot and continuation.
- Status: design reviewed; implementation evidence pending; not closed.

## OVL-297 — Public errors and protected diagnostics

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `apps/api-server`, `runtime`, `security`, `adapters/database`.
- Original destination: API maps typed errors to stable public envelope; Runtime and Security govern redacted protected diagnostics and correlation IDs.
- Original acceptance: Inject backend faults; verify no credentials, private records or internal connection details in public responses.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

- Calculations decision: Typed numerical errors.
- Specific acceptance gate: Zero denominator yields typed undefined result; no credentials or raw private records in error payload.
- Status: design reviewed; implementation evidence pending; not closed.

## OVL-298 — Explicit backend capability selection

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `apps/api-server`, `runtime`, `adapters/database`, `application`.
- Original destination: Runtime owns explicit deployment profile and readiness; Database exposes capabilities; API composition refuses unsupported financial writes. Preserve legacy read/migration access.
- Original acceptance: Test wrong extension, unavailable backend, legacy file and required atomic-write capability; no silent downgrade.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

- Calculations decision: Remain storage independent.
- Specific acceptance gate: Same complete inputs produce same outputs across backend profiles.
- Status: design reviewed; implementation evidence pending; not closed.

## OVL-299 — Complete legacy migration enumeration

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `apps/api-server`, `adapters/database`, `runtime`, `audit`.
- Original destination: Database owns complete snapshot export/import and manifest verification; Runtime coordinates resumable migration; Audit verifies counts and commitments.
- Original acceptance: Migrate datasets exceeding 100000 records; verify all records, edges and financial commitments or explicitly refuse incomplete export.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

- Calculations decision: No arbitrary population cap.
- Specific acceptance gate: 100001 operands of 1 sum to 100001; preserve multiplicity and reject incomplete input.
- Status: design reviewed; implementation evidence pending; not closed.

## OVL-300 — Migration readiness and source retention

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `apps/api-server`, `adapters/database`, `runtime`, `audit`, `application`.
- Original destination: Database owns durable migration state and verified restoration; Runtime gates readiness and recovery; API exposes explicit migration status. Never declare an unverified destination authoritative.
- Original acceptance: Inject failures at export, restore, verification and rename; retry safely, preserve source, prevent partial destination writes.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

- Calculations decision: Preserve existing implementations.
- Specific acceptance gate: Retirement blocked until canonical API, differential tests, consumer compilation and rollback evidence pass.
- Status: design reviewed; implementation evidence pending; not closed.
