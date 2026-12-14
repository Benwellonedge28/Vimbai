# Findings OVL-241–270 — Revision 104

All 30 are indirect findings. Original owner and acceptance remain unchanged. Proposed tests are not executed.


## OVL-241 — Evidence-based prepayment register restoration

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `accounting`, `adapters/database`, `audit`, `application`.
- Original destination: Accounting owns repair eligibility; Database owns atomic evidence recheck and register-only restoration; Audit independently verifies original journal and repair provenance. Replace reference-prefix inference with explicit links when compatible migration approved.
- Original acceptance: Restoration never adds or rewrites journal entries; conflicting evidence refuses; repeated request returns durable outcome; both backends prove equivalent behaviour.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

**Calculations disposition:** No restoration or evidence lookup.

**Calculations acceptance gate:** Recompute supplied allocation only; no register writes.

**Status:** design reviewed; source/API/dependency and consumer evidence pending. External owner acceptance remains unchanged.


## OVL-242 — Accounting-specific receipt validation ownership

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `accounting`, `adapters/database`, `kernel/ledger-core`, `application`.
- Original destination: Accounting owns recognition and receipt policy; Ledger Core owns universal movement invariants; Database consumes validated policy evidence and rechecks persisted preconditions without a domain dependency. Application orchestrates. Preserve existing checks until equivalent contracts are proven.
- Original acceptance: Reject inconsistent accounts, amounts, references and source evidence on both backends; demonstrate no weaker alternative writer.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

**Calculations disposition:** No receipt policy or commitment validation.

**Calculations acceptance gate:** Equal numerical operands yield equal results regardless of receipt status.

**Status:** design reviewed; source/API/dependency and consumer evidence pending. External owner acceptance remains unchanged.


## OVL-243 — Prepayment schedule and release semantics

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `accounting`, `common/calendar`, `adapters/database`, `application`.
- Original destination: Accounting owns schedule, allocation, release timing and history semantics; Common Calendar owns dates; Database atomically applies validated transition and enforces unique release identity. Do not infer that month-end-only policy supports all reporting requirements.
- Original acceptance: Exact allocation conservation, valid periods, partial reporting without forced close, concurrent release uniqueness, replay and historical policy version tests.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

**Calculations disposition:** Delegate dates to Calendar and allocation to Financial Mathematics; Accounting owns schedule.

**Calculations acceptance gate:** Allocate 100 across three equal weights at cents: 33.33,33.33,33.34 with explicit residual order; sum 100; partial periods use supplied convention.

**Status:** design reviewed; source/API/dependency and consumer evidence pending. External owner acceptance remains unchanged.


## OVL-244 — Restoration evidence identity and legacy recognition

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `accounting`, `adapters/database`, `audit`, `application`.
- Original destination: Accounting owns repair eligibility and explicit evidence identity; Database owns atomic snapshot checks and register-only persistence; Audit verifies provenance. Legacy description recognition is migration evidence, not a universal business identity. Preserve conservative refusal for ambiguous history.
- Original acceptance: Restore without new journal or cash movement; refuse conflicting or changed evidence; durable replay receipt; explicit historical linkage and independent verification.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

**Calculations disposition:** No legacy identity inference or repair.

**Calculations acceptance gate:** Changing description alone cannot alter numerical result.

**Status:** design reviewed; source/API/dependency and consumer evidence pending. External owner acceptance remains unchanged.


## OVL-245 — Exact cash projection and account mapping parity

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `banking`, `accounting`, `adapters/database`, `kernel/ledger-core`, `common`.
- Original destination: Banking owns cash account facts and projection; Accounting owns posting mapping; Database enforces atomic projection update and validated mapping; Ledger Core remains journal authority. Preserve exact arithmetic and distinguish wire boundary from internal precision.
- Original acceptance: Expense and prepayment mapping parity, exact balances and independent journal reconciliation; invalid amount and stale projection refuse.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

**Calculations disposition:** Use Common Money; Banking owns projection facts and Accounting mapping.

**Calculations acceptance gate:** 100.000001 minus 0.000001 equals 100 exactly; missing amount errors.

**Status:** design reviewed; source/API/dependency and consumer evidence pending. External owner acceptance remains unchanged.


## OVL-246 — Fail-closed financial backend capability contract

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `adapters/database`, `runtime`, `application`, `kernel/ledger-core`.
- Original destination: Database owns mandatory semantic capability contract; unsupported production backends refuse financial writes and draft promotion rather than silently degrade. Keep legacy/test compatibility isolated; Runtime selects approved profile; Application enforces capability and operation identity.
- Original acceptance: Unsupported backend refuses before mutation; test doubles cannot masquerade as production; conformance proves atomic draft consumption, uniqueness and receipt parity.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

**Calculations disposition:** No backend selection or capability claims.

**Calculations acceptance gate:** Pure operation requires no database or backend configuration.

**Status:** design reviewed; source/API/dependency and consumer evidence pending. External owner acceptance remains unchanged.


## OVL-247 — Journal tip integrity versus full chain verification

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `adapters/database`, `kernel/ledger-core`, `audit`, `application`.
- Original destination: Preserve Database transactional tip check; Ledger Core owns chain verification, Audit independently verifies full history and checkpoints. Define recovery quarantine and distinguish empty Book from damaged history.
- Original acceptance: Detect disconnected or damaged history independently of tip count; no silent repair or genesis reset; preserve valid chain extension.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

**Calculations disposition:** No journal chain or tip validation.

**Calculations acceptance gate:** Numerical equality cannot certify history integrity.

**Status:** design reviewed; source/API/dependency and consumer evidence pending. External owner acceptance remains unchanged.


## OVL-248 — HTTP financial operation composition

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `apps/api-server`, `application`, `accounting`, `kernel/ledger-core`, `adapters/database`.
- Original destination: Preserve delegation and stable routes; Application owns shared authorised operation envelope, Accounting owns recognition, Ledger Core invariants, Database commitment.
- Original acceptance: HTTP and local execution produce equivalent receipts and refuse unauthorised operations; verify middleware and route coverage.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

**Calculations disposition:** Preserve native/transport numerical parity.

**Calculations acceptance gate:** Exact decimal 0.1 plus 0.2 equals 0.3 across adapters; adapter tests external.

**Status:** design reviewed; source/API/dependency and consumer evidence pending. External owner acceptance remains unchanged.


## OVL-249 — Encrypted replication is not journal commitment

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `platform/offline-sync`, `application`, `accounting`, `kernel/ledger-core`, `adapters/database`.
- Original destination: Offline Sync owns encrypted replication and transport acknowledgements; Application owns authorised financial command replay; Accounting and Ledger Core validate before Database commitment. Do not equate sync acknowledgement with posting.
- Original acceptance: Test replay, changed payload under same identity, revoked device, conflicting financial operations and distinct sync versus posting receipts.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

**Calculations disposition:** No replication or commitment.

**Calculations acceptance gate:** Repeated inputs yield same value, never a posting receipt.

**Status:** design reviewed; source/API/dependency and consumer evidence pending. External owner acceptance remains unchanged.


## OVL-250 — Automation depreciation completion evidence

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `application/automation-hands`, `application`, `assets`, `accounting`, `automation`, `adapters/database`.
- Original destination: Assets supplies register facts and calculations; Application orchestrates Accounting posting and requires durable receipt before declaring financial completion. Preserve independent per-asset progress.
- Original acceptance: Trace downstream calls; demonstrate each completed asset-period has exactly one committed journal effect, including interruption and resume.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

**Calculations disposition:** Delegate depreciation to Financial Mathematics; Assets supplies facts.

**Calculations acceptance gate:** Cost 100 residual 20 life 4 gives 20 per full period; no completion flag.

**Status:** design reviewed; source/API/dependency and consumer evidence pending. External owner acceptance remains unchanged.


## OVL-251 — Typed automation replay and partial progress

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `application/automation-hands`, `automation`, `application`, `runtime`, `adapters/database`.
- Original destination: Automation owns run and per-item state; Application resolves durable operation identity and typed outcomes; Runtime resumes outstanding work; Database preserves receipts.
- Original acceptance: Crash after each asset; resume without duplicate effects; distinguish already committed, register-only, refused and uncertain outcomes.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

**Calculations disposition:** No automation replay or run state.

**Calculations acceptance gate:** Recomputing an item gives identical output without claiming prior commitment.

**Status:** design reviewed; source/API/dependency and consumer evidence pending. External owner acceptance remains unchanged.


## OVL-252 — Automation register enumeration completeness

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `application/automation-hands`, `assets`, `automation`, `application`.
- Original destination: Assets provides complete paginated eligible snapshot; Application refuses malformed responses and tracks coverage; Automation reports incomplete runs explicitly.
- Original acceptance: Large registers, malformed responses and concurrent changes cannot silently produce a successful incomplete run.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

**Calculations disposition:** No silent population truncation.

**Calculations acceptance gate:** Sum 1001 supplied unit values equals 1001; malformed operand errors.

**Status:** design reviewed; source/API/dependency and consumer evidence pending. External owner acceptance remains unchanged.


## OVL-253 — Atomic depreciation lifecycle

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `assets`, `accounting`, `application`, `application/automation-hands`, `adapters/database`, `kernel/ledger-core`.
- Original destination: Assets owns asset facts; Accounting recognises charges; Application coordinates register and journal; Database atomically commits or supports explicit recoverable pending state.
- Original acceptance: Inject failure between writes; no double charge or false completion; receipt links journal and register.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

**Calculations disposition:** No asset lifecycle or atomic writes.

**Calculations acceptance gate:** Charge calculation has no register or journal side effects.

**Status:** design reviewed; source/API/dependency and consumer evidence pending. External owner acceptance remains unchanged.


## OVL-254 — Depreciation uniqueness and complete enumeration

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `assets`, `adapters/database`, `automation`, `application/automation-hands`.
- Original destination: Database indexed asset-period uniqueness and scoped cursor queries; Assets enumerates complete eligible population; automation checkpoints each operation.
- Original acceptance: Test more than 1000 assets and charges, concurrent duplicate attempts and restart.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

**Calculations disposition:** No fixed population cap or uniqueness claim.

**Calculations acceptance gate:** Process 1001 supplied amounts; duplicates are not silently deduplicated; caller owns eligibility.

**Status:** design reviewed; source/API/dependency and consumer evidence pending. External owner acceptance remains unchanged.


## OVL-255 — Asset lifecycle versus carrying value

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `assets`, `accounting`, `common`.
- Original destination: Assets separates physical disposal from depreciation exhaustion; Accounting owns recognition policy; Common exact Money comparisons; no silent invalid rate fallback.
- Original acceptance: Test fully depreciated active asset, explicit disposal, invalid rate and exact boundary amounts.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

**Calculations disposition:** Separate carrying value arithmetic from disposal.

**Calculations acceptance gate:** 100 minus accumulated depreciation 100 equals zero; no disposal status; invalid rate errors.

**Status:** design reviewed; source/API/dependency and consumer evidence pending. External owner acceptance remains unchanged.


## OVL-256 — Offline replay payload identity

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `platform/offline-sync`, `adapters/database`, `application`, `security`.
- Original destination: Offline Sync binds immutable envelope digest and claim to scoped operation ID; Database enforces durable uniqueness; Application distinguishes transport acceptance from financial commitment.
- Original acceptance: Same ID same content returns original receipt; changed content conflicts, including concurrent submissions.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

**Calculations disposition:** No operation identity or digest management.

**Calculations acceptance gate:** Same operands give same result independent of transport identifier.

**Status:** design reviewed; source/API/dependency and consumer evidence pending. External owner acceptance remains unchanged.


## OVL-257 — Empty sync request authorisation

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `platform/offline-sync`, `platform/tenancy`, `application`, `security`.
- Original destination: Tenancy owns membership authority; Offline Sync checks it before every Book read including empty requests; Application enforces trusted scope.
- Original acceptance: Unauthorised empty and nonempty pushes disclose no Book sequence; verify every transport.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

**Calculations disposition:** No membership checks or Book reads.

**Calculations acceptance gate:** Empty mathematical population follows explicit operation contract, not authorisation.

**Status:** design reviewed; source/API/dependency and consumer evidence pending. External owner acceptance remains unchanged.


## OVL-258 — Metadata ordering and protected namespaces

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `platform/offline-sync`, `platform/identity`, `security`, `adapters/database`.
- Original destination: Offline Sync defines versioned deterministic metadata merge for nonfinancial data; Identity/Security own protected key evidence; Database conditional update; financial records never LWW.
- Original acceptance: Out-of-order and equal-time concurrent writes converge; protected namespaces cannot be changed by generic metadata operations.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

**Calculations disposition:** No metadata merge.

**Calculations acceptance gate:** Order-sensitive numerical algorithms require explicit ordering; no timestamps as implicit tie-breakers.

**Status:** design reviewed; source/API/dependency and consumer evidence pending. External owner acceptance remains unchanged.


## OVL-259 — Book deletion lifecycle and audit retention

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `platform/books`, `platform/tenancy`, `platform/offline-sync`, `audit`, `adapters/database`, `kernel/ledger-core`.
- Original destination: Books owns deletion lifecycle; Tenancy authorises; Database atomic exclusion of concurrent posting and deletion; Audit retention and evidence policy preserved; Sync removes only eligible replication data.
- Original acceptance: Race deletion against posting and membership changes; interruption cannot leave partially deleted Book; retain required evidence.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

**Calculations disposition:** No deletion or retention.

**Calculations acceptance gate:** No storage mutation on success or error.

**Status:** design reviewed; source/API/dependency and consumer evidence pending. External owner acceptance remains unchanged.


## OVL-260 — Atomic offline batch commitment

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `platform/offline-sync`, `adapters/database`, `application`, `audit`.
- Original destination: Offline Sync owns batch semantics; Database provides a single atomic commit or an explicitly journalled recoverable protocol; Application distinguishes replication from financial commitment.
- Original acceptance: Inject failure at every write boundary; retry yields original durable outcome and no stranded versions, entries or audit evidence.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

**Calculations disposition:** No batch commitment.

**Calculations acceptance gate:** Invalid operand yields typed failure, not a durable partial commit.

**Status:** design reviewed; source/API/dependency and consumer evidence pending. External owner acceptance remains unchanged.


## OVL-261 — Concurrent sequence allocation

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `platform/offline-sync`, `adapters/database`, `runtime`.
- Original destination: Database owns atomic per-Book sequence allocation and uniqueness; Offline Sync owns cursor semantics and device acknowledgement; Runtime coordinates bounded retries.
- Original acceptance: Concurrent devices produce unique ordered sequences and monotonic acknowledged cursors; crash and replay cannot lose accepted entries.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

**Calculations disposition:** No sequence allocation.

**Calculations acceptance gate:** Checked numeric overflow errors; no sequence issuance.

**Status:** design reviewed; source/API/dependency and consumer evidence pending. External owner acceptance remains unchanged.


## OVL-262 — Conflict plan compare-and-commit

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `platform/offline-sync`, `adapters/database`.
- Original destination: Offline Sync owns conflict decisions; Database validates expected versions and commits entries and version changes together.
- Original acceptance: Two competing protected claims cannot both commit from the same version; stale plans fail without side effects.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

**Calculations disposition:** No compare-and-commit.

**Calculations acceptance gate:** Immutable input snapshot; no version mutation.

**Status:** design reviewed; source/API/dependency and consumer evidence pending. External owner acceptance remains unchanged.


## OVL-263 — Latest version within a batch

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `platform/offline-sync`.
- Original destination: Offline Sync replaces running picture with keyed latest state; preserve deterministic input ordering and explicit conflicts.
- Original acceptance: Test three or more consecutive changes to one key, interleaved keys, stale claims and replay; versions strictly advance.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

**Calculations disposition:** No latest-version selection.

**Calculations acceptance gate:** Caller supplies selected version; no silent substitution of newer data.

**Status:** design reviewed; source/API/dependency and consumer evidence pending. External owner acceptance remains unchanged.


## OVL-264 — Authoritative conflict classification

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `platform/offline-sync`, `security`, `application`, `kernel/ledger-core`.
- Original destination: Offline Sync owns authenticated envelope and conflict policy; Security verifies declaration provenance; Application and Ledger Core validate financial effects at authorised plaintext execution boundary. Do not require server decryption of private Books.
- Original acceptance: Mismatched or missing declarations cannot authorise financial mutation; encrypted replication acknowledgement never substitutes for financial commitment.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

**Calculations disposition:** No conflict classification or decryption.

**Calculations acceptance gate:** Numerical output cannot authorise financial mutation.

**Status:** design reviewed; source/API/dependency and consumer evidence pending. External owner acceptance remains unchanged.


## OVL-265 — Exact version and sequence representation

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `common`, `platform/offline-sync`, `adapters/database`.
- Original destination: Common supplies strict integer/version primitives as appropriate; Offline Sync owns protocol representation and Database exact storage; checked overflow and malformed input refusal.
- Original acceptance: Reject fractional, missing, out-of-range and malformed versions; verify boundary and overflow behaviour without silent coercion.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

**Calculations disposition:** Use canonical checked integer types where needed; no protocol ownership.

**Calculations acceptance gate:** 9007199254740993 plus 1 equals 9007199254740994; fractional count rejected; overflow errors.

**Status:** design reviewed; source/API/dependency and consumer evidence pending. External owner acceptance remains unchanged.


## OVL-266 — Governed lossy conflict policy

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `platform/offline-sync`, `platform/books`, `security`.
- Original destination: Offline Sync owns versioned conflict policy; Books and Security define protected settings; financial drafts require explicit revision semantics; no last-write-wins for financial commitments or security policy.
- Original acceptance: Reject future versions; verify protected settings and financial drafts cannot silently lose updates; record policy version and conflict outcome.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

**Calculations disposition:** No lossy conflict policy; explicit numerical rounding only.

**Calculations acceptance gate:** Excess precision rejected or rounded under supplied policy, never silently truncated.

**Status:** design reviewed; source/API/dependency and consumer evidence pending. External owner acceptance remains unchanged.


## OVL-267 — Shared persistence verified scope

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `adapters/database`, `platform/tenancy`, `platform/access-control`, `application`, `security`, `platform/offline-sync`.
- Original destination: Tenancy and Access Control establish authoritative scope; Application supplies operation-bound evidence; Database requires verified scope for protected records, with narrowly defined bootstrap and internal capabilities. Preserve Book ownership separate from authorship.
- Original acceptance: Cross-Book denial, revoked membership and direct writer tests; preserve legitimate shared access.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

**Calculations disposition:** No persistence scope enforcement.

**Calculations acceptance gate:** No Book query or protected-record access dependency.

**Status:** design reviewed; source/API/dependency and consumer evidence pending. External owner acceptance remains unchanged.


## OVL-268 — Cross-Book discovery capability

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `adapters/database`, `platform/tenancy`, `application`, `security`, `audit`.
- Original destination: Tenancy owns membership discovery; Database exposes purpose-limited cross-Book query capability; Application authorises subject and purpose, Audit records privileged discovery.
- Original acceptance: Reject unrelated subject/property access; demonstrate authorised membership discovery without unrestricted cross-Book enumeration.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

**Calculations disposition:** No cross-Book discovery.

**Calculations acceptance gate:** Only supplied operands are consumed; no discovery calls.

**Status:** design reviewed; source/API/dependency and consumer evidence pending. External owner acceptance remains unchanged.


## OVL-269 — Shared record immutable identity

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `adapters/database`, `platform/offline-sync`, `security`.
- Original destination: Database owns immutable record identity and protected-kind field constraints; Offline Sync owns permitted semantic transitions. Reject identity changes at every write door.
- Original acceptance: Test id mutation, ownership mutation and protected record transitions across both backends.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

**Calculations disposition:** No record identity mutation.

**Calculations acceptance gate:** Inputs remain unchanged after calculation.

**Status:** design reviewed; source/API/dependency and consumer evidence pending. External owner acceptance remains unchanged.


## OVL-270 — Explicit tenancy route exemptions

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `apps/api-server`, `adapters/gateway`, `application`, `platform/tenancy`, `security`.
- Original destination: Application declares operation scope; API and Gateway apply exact method/route policies derived from the same contract; Tenancy retains allows as canonical membership authority.
- Original acceptance: Inventory every mounted route including version aliases; test prefix collisions and protected WebSocket/Book operations.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

**Calculations disposition:** No route exemptions or tenancy policy.

**Calculations acceptance gate:** No HTTP routing dependency; same complete numerical inputs give same result.

**Status:** design reviewed; source/API/dependency and consumer evidence pending. External owner acceptance remains unchanged.
