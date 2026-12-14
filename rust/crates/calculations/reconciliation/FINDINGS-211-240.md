# Findings OVL-211–240 — Revision 103

All 30 are indirect findings. Original authority and acceptance remain external; no closure is claimed. Tests below are proposed, not executed.

## OVL-211 — Posting status derived from operation

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `accounting`, `kernel/ledger-core`, `adapters/database`, `application`.
- Original destination: Accounting derives canonical lifecycle state from typed command; Ledger Core validates commitment state; Database refuses invalid transitions.
- Original acceptance: Test arbitrary status, receipt path, draft promotion and reversal; only valid posted commitments enter journal.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

**Calculations disposition:** No posting status input or output; numerical success is not commitment.

**Calculations acceptance gate:** Same operands yield same result regardless of draft/display status.

**Status:** design reviewed; source/API/dependency and consumer evidence pending. External owner acceptance remains unchanged.

## OVL-212 — Canonical commitment payload ownership

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `accounting`, `kernel/ledger-core`, `audit`, `adapters/database`.
- Original destination: Ledger Core owns versioned canonical commitment schema; Accounting supplies typed financial facts; distinguish mutable annotations from committed facts and preserve historical verification.
- Original acceptance: Golden vectors across backends; mutation tests for committed fields; explicit annotation integrity policy; old hashes remain verifiable.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

**Calculations disposition:** No commitment serialization or hashing; numerical model version is distinct from journal schema.

**Calculations acceptance gate:** Changing an annotation cannot change a pure result; committed-field mutation tests remain external.

**Status:** design reviewed; source/API/dependency and consumer evidence pending. External owner acceptance remains unchanged.

## OVL-213 — Legacy hash reconstruction isolation

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `accounting`, `kernel/ledger-core`, `audit`, `common`.
- Original destination: Isolate versioned historical verifier from exact posting and reporting; classify malformed historical evidence explicitly; no silent repair or new legacy commitments.
- Original acceptance: Verify historical fixtures, malformed amounts and precision loss; report legacy assurance limits without changing stored history.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

**Calculations disposition:** No legacy hash reconstruction or silent repair of historical amounts.

**Calculations acceptance gate:** Malformed decimal refuses; historical rounded values are not silently promoted to exact inputs.

**Status:** design reviewed; source/API/dependency and consumer evidence pending. External owner acceptance remains unchanged.

## OVL-214 — Account and period precondition commitment

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `accounting`, `adapters/database`, `application`, `kernel/ledger-core`.
- Original destination: Accounting defines account and period policy; Database checks versioned preconditions atomically with journal commitment; Application handles conflicts and retries.
- Original acceptance: Race account changes and period close against posting; no stale-policy commitment; retry revalidates.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

**Calculations disposition:** No account/period lookup or atomic precondition enforcement.

**Calculations acceptance gate:** Explicit identical dated operands yield identical results; stale-policy race remains external.

**Status:** design reviewed; source/API/dependency and consumer evidence pending. External owner acceptance remains unchanged.

## OVL-215 — Receipt-bearing posting path equivalence

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `accounting`, `adapters/database`, `application`, `kernel/ledger-core`.
- Original destination: Application defines operation identity; Accounting uses same typed posting validation for all entry doors; Database binds receipt to committed operation and result.
- Original acceptance: Trace all callers; compare draft, direct, reversal and receipt paths; verify atomic receipt, replay and changed-payload refusal.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

**Calculations disposition:** No receipt creation or operation identity; reuse pure functions across entry doors.

**Calculations acceptance gate:** Equal complete numerical inputs yield equal results across callers, not a commitment receipt.

**Status:** design reviewed; source/API/dependency and consumer evidence pending. External owner acceptance remains unchanged.

## OVL-216 — Draft lookup completeness

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `accounting`, `adapters/database`, `application`.
- Original destination: Database provides scoped indexed lookup by immutable draft ID; Accounting uses it for promotion/edit/delete; Application distinguishes absence from failure.
- Original acceptance: Exercise more than 4000 drafts and direct lookup, including tenant isolation.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

**Calculations disposition:** No draft lookup; do not impose arbitrary population truncation on supplied numerical inputs.

**Calculations acceptance gate:** A supplied 4001-element unit sum equals 4001, or explicit resource exhaustion.

**Status:** design reviewed; source/API/dependency and consumer evidence pending. External owner acceptance remains unchanged.

## OVL-217 — Draft snapshot concurrency and replay

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `accounting`, `adapters/database`, `application`.
- Original destination: Accounting defines draft revision and lifecycle; Database atomically compares revision, consumes draft and commits posting/receipt; Application recovers original outcome.
- Original acceptance: Race edit/delete/promotion and duplicate promotion; only one committed effect and deterministic receipt.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

**Calculations disposition:** No draft consumption or replay; immutable numerical input snapshots only.

**Calculations acceptance gate:** Changed operand changes result; duplicate evaluation creates no persistent effect.

**Status:** design reviewed; source/API/dependency and consumer evidence pending. External owner acceptance remains unchanged.

## OVL-218 — Storage error classification

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `accounting`, `adapters/database`, `application`.
- Original destination: Database exposes typed absence, unavailable, forbidden and corruption outcomes; Accounting falls back only on confirmed absence; Application maps errors consistently.
- Original acceptance: Inject backend failures and verify no misleading not-found or alternate mutation.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

**Calculations disposition:** No storage fallback; missing numerical input is distinct from zero.

**Calculations acceptance gate:** Missing required amount refuses; explicit zero remains valid where defined.

**Status:** design reviewed; source/API/dependency and consumer evidence pending. External owner acceptance remains unchanged.

## OVL-219 — Reversal authority and immutable lifecycle

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `accounting`, `kernel/ledger-core`, `adapters/database`, `audit`.
- Original destination: Ledger Core owns mirror validation and immutable commitment semantics; Accounting supplies original and correction intent; Database enforces unique reversal and prohibits deletion of committed rows regardless of display status.
- Original acceptance: Verify exact mirror, duplicate-line multiplicity, concurrent reversal, invalid status and generic deletion refusal.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

**Calculations disposition:** No mirror validation or reversal lifecycle; exact signed arithmetic delegates to Common.

**Calculations acceptance gate:** Exact x plus negative x equals zero; this does not prove a valid reversal.

**Status:** design reviewed; source/API/dependency and consumer evidence pending. External owner acceptance remains unchanged.

## OVL-220 — Receipt dispatch parity

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `accounting`, `adapters/database`, `application`, `kernel/ledger-core`.
- Original destination: Database unifies atomic commitment invariants across all seven receipt variants and ordinary posting; Accounting supplies typed business effects; Application owns replay and recovery.
- Original acceptance: Compare all receipt doors for chain, period, account, reversal and uniqueness enforcement; inject crash and retry.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

**Calculations disposition:** No receipt dispatch; same numerical contract across all callers.

**Calculations acceptance gate:** Identical supplied amounts and rounding yield identical outputs across entry doors.

**Status:** design reviewed; source/API/dependency and consumer evidence pending. External owner acceptance remains unchanged.

## OVL-221 — Transactional predecessor and period enforcement

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `adapters/database`, `accounting`, `kernel/ledger-core`, `runtime`.
- Original destination: Preserve Database coordination and Ledger Core preconditions; Accounting supplies period policy; Runtime handles bounded conflict retry without duplicate effects.
- Original acceptance: Concurrent close versus append, separate connections, independent Books and stale predecessor tests; verify all period mutations share coordination.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

**Calculations disposition:** No predecessor or period enforcement; no transaction retry.

**Calculations acceptance gate:** Pure date-dependent math uses supplied validated dates, not live period state.

**Status:** design reviewed; source/API/dependency and consumer evidence pending. External owner acceptance remains unchanged.

## OVL-222 — Reversal validation at durable boundary

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `adapters/database`, `kernel/ledger-core`, `accounting`, `audit`.
- Original destination: Preserve atomic reversal uniqueness in Database; Ledger Core owns exact mirror semantics, Accounting correction intent.
- Original acceptance: Inspect shared helper; test mismatched mirrors, duplicate reversals across connections and rollback.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

**Calculations disposition:** No durable reversal checks or duplicate-line matching.

**Calculations acceptance gate:** Repeated equal operands retain multiplicity in arithmetic; reversal validity remains Core.

**Status:** design reviewed; source/API/dependency and consumer evidence pending. External owner acceptance remains unchanged.

## OVL-223 — Semantic journal family versus generic family writes

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `adapters/database`, `kernel/ledger-core`, `accounting`, `application`.
- Original destination: Database must expose a single validated commitment boundary; generic CRUD cannot substitute for it. Application and Accounting use typed intent; Ledger Core defines invariants.
- Original acceptance: Trace all public and trait doors, verify missing predecessor and generic journal mutation refusal; preserve legitimate draft and migration operations.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

**Calculations disposition:** No generic CRUD or journal write capability.

**Calculations acceptance gate:** Dependency and public API inspection finds no mutation adapter.

**Status:** design reviewed; source/API/dependency and consumer evidence pending. External owner acceptance remains unchanged.

## OVL-224 — Draft snapshot and receipt transaction parity

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `adapters/database`, `accounting`, `application`.
- Original destination: Database owns snapshot consumption and receipt atomicity; Application owns replay; Accounting owns lifecycle. Refines OVL-217 and OVL-220 rather than claiming absent mechanisms.
- Original acceptance: Verify all seven receipt variants, rollback after draft consumption, simultaneous edits and replay after uncertain commit.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

**Calculations disposition:** No draft snapshot consumption or receipt atomicity.

**Calculations acceptance gate:** Numerical evaluation of immutable snapshots has no side effects even when repeated.

**Status:** design reviewed; source/API/dependency and consumer evidence pending. External owner acceptance remains unchanged.

## OVL-225 — Generic update scope and immutability guards

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `adapters/database`, `accounting`, `application`, `platform/tenancy`, `kernel/ledger-core`.
- Original destination: Database enforces immutable ownership and committed journal protection at every reachable mutation boundary; Tenancy provides authoritative scope and Application supplies authorised commands.
- Original acceptance: Attempt forbidden scope changes and journal mutations through all public doors; verify typed refusal and unchanged records.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

**Calculations disposition:** No scope mutation or ownership guards.

**Calculations acceptance gate:** No API can edit a Book or journal; caller supplies authorised numerical inputs.

**Status:** design reviewed; source/API/dependency and consumer evidence pending. External owner acceptance remains unchanged.

## OVL-226 — Mandatory typed journal commitment guards

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `adapters/database`, `kernel/ledger-core`, `application`.
- Original destination: Database must select protected write semantics by authoritative record kind and typed operation, never optional payload fields. Ledger Core validates commitment; Application supplies authorised operation. Refines OVL-223.
- Original acceptance: Missing or malformed predecessor, generic creation and unsupported status must refuse without mutation; preserve genesis and migration semantics.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

**Calculations disposition:** No journal record-kind dispatch or predecessor validation.

**Calculations acceptance gate:** Numerical success cannot be converted into a commitment status by Calculations.

**Status:** design reviewed; source/API/dependency and consumer evidence pending. External owner acceptance remains unchanged.

## OVL-227 — Exact reversal delegation preservation

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `adapters/database`, `kernel/ledger-core`, `accounting`.
- Original destination: Preserve existing Core authority; Database owns scoped original retrieval and atomic uniqueness, Accounting correction policy. Refines OVL-222; no competing reversal algorithm.
- Original acceptance: Concurrent reversals, repeated accounts, large exact amounts, wrong Book and mismatched lines; exactly one committed correction.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

**Calculations disposition:** Preserve Core reversal authority; no duplicate reversal algorithm.

**Calculations acceptance gate:** Large exact signed values cancel without float conversion; mirror checks external.

**Status:** design reviewed; source/API/dependency and consumer evidence pending. External owner acceptance remains unchanged.

## OVL-228 — Mandatory validated accounting date

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `common/calendar`, `accounting`, `adapters/database`.
- Original destination: Common Calendar owns date parsing; Accounting determines effective period; Database requires validated period identity for every financial commit. Refines OVL-214 and OVL-221.
- Original acceptance: Missing, invalid and boundary dates cannot bypass closed-period enforcement; concurrent closure tests.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

**Calculations disposition:** Use Common Calendar validated dates; no effective-period policy.

**Calculations acceptance gate:** Invalid date rejected at canonical boundary; valid dates support numerical schedules without close.

**Status:** design reviewed; source/API/dependency and consumer evidence pending. External owner acceptance remains unchanged.

## OVL-229 — Immutable scope and protected generic mutations

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `adapters/database`, `platform/tenancy`, `application`, `kernel/ledger-core`.
- Original destination: Database must enforce immutable identity/scope, protected financial record kinds and versioned conditional updates; Tenancy and Application provide verified authority. Refines OVL-225.
- Original acceptance: Direct and wrapped mutation tests reject ownership changes, journal edits/deletes and stale updates; verify cross-Book isolation.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

**Calculations disposition:** No identity/scope changes or generic mutations.

**Calculations acceptance gate:** Resolved dependency inspection excludes storage and tenancy mutation services.

**Status:** design reviewed; source/API/dependency and consumer evidence pending. External owner acceptance remains unchanged.

## OVL-230 — Receipt transaction parity and authoritative evidence

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `adapters/database`, `accounting`, `application`.
- Original destination: Preserve existing transactional receipt architecture; Database owns durable atomic effect and receipt, Accounting recognition, Application replay. Refines OVL-220 and OVL-224.
- Original acceptance: All seven variants tested for rollback, duplicate operations, uncertain outcomes, and receipt equality across backends.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

**Calculations disposition:** No durable receipt or rollback semantics.

**Calculations acceptance gate:** Same operands reproduce numerical output; backend receipt parity remains external.

**Status:** design reviewed; source/API/dependency and consumer evidence pending. External owner acceptance remains unchanged.

## OVL-231 — Typed retryable commitment conflicts

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `adapters/database`, `runtime`, `application`.
- Original destination: Database owns typed conflict categories; Runtime retry budgets and Application revalidation/replay. Preserve per-Book coordination; do not assume isolation level alone guarantees correctness.
- Original acceptance: Stable error categories across wording changes; retry only safe conflicts, reread and revalidate, distinguish uncertain commit from rejection.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

**Calculations disposition:** No transaction retries; typed numerical errors and explicit computational budget only.

**Calculations acceptance gate:** Exhaustion is not a retryable commit conflict or uncertain commitment.

**Status:** design reviewed; source/API/dependency and consumer evidence pending. External owner acceptance remains unchanged.

## OVL-232 — Atomic account relationship integrity

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `adapters/database`, `accounting`, `kernel/ledger-core`.
- Original destination: Database must enforce account existence and stable identity at commit; Ledger Core defines financial invariants and Accounting owns chart policy. Refines OVL-214.
- Original acceptance: Concurrent account deletion or change cannot produce an orphan posting; exact line/account relationship parity.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

**Calculations disposition:** No account existence or chart relationship validation.

**Calculations acceptance gate:** Numeric sums do not certify account references; no account lookup dependency.

**Status:** design reviewed; source/API/dependency and consumer evidence pending. External owner acceptance remains unchanged.

## OVL-233 — Period reopening semantic transition

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `accounting`, `adapters/database`, `application`, `security`, `audit`.
- Original destination: Preserve coordinated close/append; Accounting owns period policy, Database atomic versioned close/reopen transition, Application and Security bind authorised actor and evidence.
- Original acceptance: Concurrent close/reopen/append tests, stale reopen refusal and durable actor/reason evidence.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

**Calculations disposition:** No period reopening or actor evidence.

**Calculations acceptance gate:** Same supplied interval yields same result regardless of open/closed state.

**Status:** design reviewed; source/API/dependency and consumer evidence pending. External owner acceptance remains unchanged.

## OVL-234 — Complete period history and valid effective dates

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `accounting`, `adapters/database`, `common/calendar`.
- Original destination: Use indexed complete period queries and validated Calendar dates; Accounting explicitly defines permitted early closure policy, Database enforces committed period state. Refines OVL-228.
- Original acceptance: Invalid dates refused before posting; more than 4000 historical records cannot hide a closure; policy tests for same-month closure.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

**Calculations disposition:** No period history query; delegate date validation and reject silent input truncation.

**Calculations acceptance gate:** 4001 supplied unit amounts sum to 4001; invalid dates refuse at Calendar boundary.

**Status:** design reviewed; source/API/dependency and consumer evidence pending. External owner acceptance remains unchanged.

## OVL-235 — Cash projection versus journal authority

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `accounting`, `banking`, `adapters/database`, `kernel/ledger-core`, `kernel/ledger-services`.
- Original destination: Preserve atomic receipt effects; Accounting and Banking define cash register semantics, Ledger Core remains sole financial authority; Database maintains reconcilable projections, Ledger Services reads and verifies.
- Original acceptance: Exact cash-to-journal reconciliation, concurrent updates, rollback and rebuild from authoritative history.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

**Calculations disposition:** Retain only supplied cash-gap composition; no authoritative cash balance or journal reconciliation.

**Calculations acceptance gate:** 100 + 40 - 180 = -40; missing receipts refuse rather than assume zero.

**Status:** design reviewed; source/API/dependency and consumer evidence pending. External owner acceptance remains unchanged.

## OVL-236 — Semantic wrapper protection and direct mutation boundary

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `adapters/database`, `application`, `kernel/ledger-core`, `accounting`.
- Original destination: Preserve wrapper sanitisation and existing atomic receipt architecture. Narrow direct Graph mutation authority and protect journal kinds at all entry points; do not claim wrapper scope protection absent. Refines OVL-223/226/229/230.
- Original acceptance: Negative tests for generic journal writes/deletes and direct scope changes; all seven receipts rollback and replay consistently.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

**Calculations disposition:** No Graph mutation or semantic write wrappers.

**Calculations acceptance gate:** Public API and resolved dependencies expose no journal mutation path.

**Status:** design reviewed; source/API/dependency and consumer evidence pending. External owner acceptance remains unchanged.

## OVL-237 — Opening balance lifecycle and durable uniqueness

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `accounting`, `adapters/database`, `kernel/ledger-core`, `audit`.
- Original destination: Accounting owns opening recognition and correction policy; Database preserves transactional uniqueness and immutable provenance. Distinguish initial migration from later adjustments.
- Original acceptance: Concurrent opening attempts yield one effect; retry returns original receipt; corrections use authorised journal entries.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

**Calculations disposition:** No opening balance recognition or uniqueness.

**Calculations acceptance gate:** 100 + 20 = 120 as arithmetic only; repeated evaluation cannot post an opening entry.

**Status:** design reviewed; source/API/dependency and consumer evidence pending. External owner acceptance remains unchanged.

## OVL-238 — Depreciation register transition and replay

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `assets`, `accounting`, `adapters/database`, `application`.
- Original destination: Assets owns asset facts; Accounting owns recognition; Database owns atomic register transition and durable operation identity. Preserve existing checks; explicitly prevent re-posting an already linked register.
- Original acceptance: Concurrent and repeated depreciation requests produce one effect per authorised recognition identity; changed snapshot refuses.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

**Calculations disposition:** Delegate depreciation mathematics to Common Financial Mathematics; no register transition.

**Calculations acceptance gate:** (100-20)/4 = 20 per supplied period; repeated evaluation does not recognise depreciation.

**Status:** design reviewed; source/API/dependency and consumer evidence pending. External owner acceptance remains unchanged.

## OVL-239 — Accrual reversal register linkage

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `accounting`, `kernel/ledger-core`, `adapters/database`, `audit`.
- Original destination: Accounting owns accrual lifecycle; Ledger Core validates reversal; Database atomically binds the original accrual and reversal with explicit allowed-state preconditions.
- Original acceptance: Repeated reversal and competing changes cannot replace the original reversal linkage; original entry remains immutable.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

**Calculations disposition:** No accrual lifecycle or reversal linkage; delegate signed arithmetic.

**Calculations acceptance gate:** 100 + (-100) = 0, without claiming reversal validity.

**Status:** design reviewed; source/API/dependency and consumer evidence pending. External owner acceptance remains unchanged.

## OVL-240 — Prepayment release policy versus persistence

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `accounting`, `adapters/database`, `application`.
- Original destination: Accounting owns schedule and release eligibility; Database applies validated transition atomically with journal and receipt. Preserve shared implementation until ownership migration is verified.
- Original acceptance: Exact scheduled release, duplicate refusal, changed policy and concurrent release parity across both backends.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

**Calculations disposition:** Delegate schedule dates to Calendar and generic allocation to Common; no release eligibility.

**Calculations acceptance gate:** 120 allocated equally over 12 supplied periods gives 10 each, sum 120; no posting.

**Status:** design reviewed; source/API/dependency and consumer evidence pending. External owner acceptance remains unchanged.