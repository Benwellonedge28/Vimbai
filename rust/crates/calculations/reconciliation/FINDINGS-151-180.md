# Findings 151–180 — individual design reconciliation

Baseline: ba0466dca2a0e33d60f482d6bab25210bc2128e7. All decisions provisional; no finding closed. Original register entries reproduced below.

## OVL-151 — Financial instrument fair value and interest

- Screening: Direct Calculations rewrite
- Original rewrite keys: `accounting`, `investment`, `common/valuation`, `common/market_data`, `common/financial_math`, `calculations/ifrs`.
- Original destination: Valuation owns measurement methods, Market Data observations, Financial Math effective-interest schedules, Accounting classification and recognition; Investment supplies holdings.
- Original acceptance: No fabricated price changes; use dated valuation evidence and effective-interest schedule with applicable day count; reconcile amortised cost, OCI and profit or loss movements.
- Revision 2 gate: Direct: split unique arithmetic from policy and lifecycle; delegate canonical Common algorithms and relocate non-calculation behaviour.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

**Calculations decision:** Delegate valuation and effective interest to Common; preserve IFRS interfaces.

**Acceptance gate:** Opening 100 + effective interest 5 - cash 3 = 102; missing dated price errors.

**Outstanding:** Verify actual source, canonical API, consumer mapping and applicable tests; no retirement authorised.

## OVL-152 — Provision recognition evidence

- Screening: Direct Calculations rewrite
- Original rewrite keys: `liabilities`, `contracts`, `risk`, `accounting`, `taxation`, `calculations/ifrs`.
- Original destination: Liabilities owns obligation facts; Contracts supplies contractual evidence; Risk supplies uncertainty; Accounting owns IAS 37 recognition and measurement; Taxation owns uncertain tax facts under applicable tax rules.
- Original acceptance: Require present obligation from past event, probable outflow and reliable estimate; missing evidence is indeterminate; distinguish contingencies, discounting and uncertain income tax treatment; exact amounts.
- Revision 2 gate: Direct: split unique arithmetic from policy and lifecycle; delegate canonical Common algorithms and relocate non-calculation behaviour.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

**Calculations decision:** Preserve supplied scenario estimation; Accounting determines recognition.

**Acceptance gate:** 0.25*40+0.75*80=70; missing obligation evidence cannot imply recognition.

**Outstanding:** Verify actual source, canonical API, consumer mapping and applicable tests; no retirement authorised.

## OVL-153 — Revenue recognition evidence and allocation

- Screening: Direct Calculations rewrite
- Original rewrite keys: `accounting`, `contracts`, `sales`, `projects`, `invoicing`, `receivables`, `calculations/ifrs`.
- Original destination: Accounting owns recognition; Contracts owns enforceable agreements; Sales and Projects supply fulfilment evidence; Invoicing bills; Receivables owns collection obligations; IFRS calculation performs framework-specific allocation.
- Original acceptance: Preserve exact allocation; validate progress and denominators; reconcile residual allocation and cumulative versus incremental recognition; verify contract modifications, satisfaction evidence and independent billing dates before posting.
- Revision 2 gate: Direct: split unique arithmetic from policy and lifecycle; delegate canonical Common algorithms and relocate non-calculation behaviour.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

**Calculations decision:** Delegate generic allocation; protect framework-specific residual composition until equivalence.

**Acceptance gate:** 120 at weights 2:1 = 80 and 40; cumulative 60 minus prior 40 = 20.

**Outstanding:** Verify actual source, canonical API, consumer mapping and applicable tests; no retirement authorised.

## OVL-154 — Current and deferred tax authority

- Screening: Direct Calculations rewrite
- Original rewrite keys: `taxation`, `accounting`, `reporting`, `common/jurisdiction`, `common/standards`, `calculations/tax_reporting`.
- Original destination: Taxation determines statutory tax and tax bases; Accounting owns current/deferred recognition and opening-to-closing reconciliation; Tax Reporting consumes canonical results; Jurisdiction and Standards supply effective rules.
- Original acceptance: Require applicable enacted or substantively enacted rates as appropriate; distinguish balances from period movements, validate recoverability and loss utilisation, reconcile opening balances and OCI/equity allocations; exact money.
- Revision 2 gate: Direct: split unique arithmetic from policy and lifecycle; delegate canonical Common algorithms and relocate non-calculation behaviour.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

**Calculations decision:** Preserve supplied tax arithmetic; Accounting owns deferred recognition.

**Acceptance gate:** Temporary difference 100 at supplied 25% = 25; opening 20 to closing 25 movement 5.

**Outstanding:** Verify actual source, canonical API, consumer mapping and applicable tests; no retirement authorised.

## OVL-155 — Runtime and nested Common family classification

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `runtime`, `common`, `xtask`.
- Original destination: Extend existing classifier and approved dependency rules before introducing Runtime and specialist Common packages. Specify acyclic shared vocabulary dependencies; do not allow arbitrary Common coupling.
- Original acceptance: New families and nested packages are classified; permitted and forbidden edge fixtures pass; existing rules remain enforced.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

**Calculations decision:** Classify retained packages and restrict Common edges.

**Acceptance gate:** Reject cycles and forbidden dependency fixtures.

**Outstanding:** Verify actual source, canonical API, consumer mapping and applicable tests; no retirement authorised.

## OVL-156 — Ledger Services dependency exception

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `ledger-services`, `ledger-core`, `adapters/database`, `xtask`.
- Original destination: Preserve the documented read-side exception, subject to ADR review; Ledger Core stays store-free. Do not broaden the exception to financial posting or other kernel packages.
- Original acceptance: Exact exception is documented and tested; stale exceptions fail; Core has no storage dependency.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

**Calculations decision:** No storage exception for Calculations.

**Acceptance gate:** Reject database dependency even through aliases.

**Outstanding:** Verify actual source, canonical API, consumer mapping and applicable tests; no retirement authorised.

## OVL-157 — Dependency graph completeness

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `xtask`.
- Original destination: Extend existing graph checker with complete resolved Cargo metadata verification, including aliases, workspace inheritance, target conditions, features and build dependencies. Preserve offline bootstrap scanner and compare results when metadata is available.
- Original acceptance: Every manifest and resolved edge is accounted for; cycles and forbidden edges rejected; incomplete scans cannot pass. Full graph not yet computed.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

**Calculations decision:** Require complete resolved dependency graph.

**Acceptance gate:** Incomplete metadata cannot pass.

**Outstanding:** Verify actual source, canonical API, consumer mapping and applicable tests; no retirement authorised.

## OVL-158 — Adapter direction and financial authority

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `xtask`, `application`, `adapters/database`, `adapters/wire`, `adapters/gateway`.
- Original destination: Retain store purity and distinguish persistence adapters from wire/gateway composition. Specify allowed package-level interfaces and financial mutation ownership; family permissions alone do not confer authority.
- Original acceptance: Negative fixtures reject bypass writers and prohibited package edges; authorised Application paths remain functional.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

**Calculations decision:** Exclude persistence and mutation.

**Acceptance gate:** No calculator can acquire writer capability.

**Outstanding:** Verify actual source, canonical API, consumer mapping and applicable tests; no retirement authorised.

## OVL-159 — Endpoint ownership versus normative authority

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `xtask`, `application`, `adapters/gateway`.
- Original destination: Keep discovered ownership as evidence, compare against approved capability and operation authority register; mixed prefixes must have operation-level owners, not majority-derived normative ownership.
- Original acceptance: Every operation has explicit owner; discrepancies and unattributed operations fail the appropriate gate.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

**Calculations decision:** Endpoint exposure is not normative authority.

**Acceptance gate:** Same arithmetic through native and API; no posting effect.

**Outstanding:** Verify actual source, canonical API, consumer mapping and applicable tests; no retirement authorised.

## OVL-160 — Reachability versus executable correctness

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `xtask`, `application`, `apps/api-server`, `adapters/wire`.
- Original destination: Expand existing reachability tooling to distinguish public exports, route registration, authenticated invocation and committed effects. Do not infer current reachability from historical comments.
- Original acceptance: Route-to-handler-to-authority evidence and executable positive/negative tests; no success claim from imports alone.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

**Calculations decision:** Require executable numerical evidence.

**Acceptance gate:** A reachable function returning fabricated zero fails vectors.

**Outstanding:** Verify actual source, canonical API, consumer mapping and applicable tests; no retirement authorised.

## OVL-161 — Workspace membership and design maturity

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `xtask`, `runtime`.
- Original destination: Preserve membership checks; separately track design-only, implemented, wired and verified maturity. Register new packages only during authorised implementation.
- Original acceptance: Design-only components cannot be reported implemented; every actual package built or explicitly excluded with independent verification.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

**Calculations decision:** Distinguish workspace inclusion from readiness.

**Acceptance gate:** Compile each supported feature profile before certification.

**Outstanding:** Verify actual source, canonical API, consumer mapping and applicable tests; no retirement authorised.

## OVL-162 — CI and reproducible verification

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `xtask`, `workflows`, `adapters/database`.
- Original destination: Extend existing CI rather than duplicate it; enforce locked dependency resolution, explicit test execution evidence, backend conformance and architecture gates.
- Original acceptance: Locked builds, no silent mandatory test skips, recorded backend results and negative architectural fixtures; no CI pass claimed without execution.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

**Calculations decision:** Require reproducible CI.

**Acceptance gate:** Locked dependencies and repeated vectors yield same result.

**Outstanding:** Verify actual source, canonical API, consumer mapping and applicable tests; no retirement authorised.

## OVL-163 — Universal financial operation identity

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `accounting`, `application`, `adapters/database`, `apps/api-server`.
- Original destination: Application owns stable operation identity; Accounting defines recognition intent; Database enforces durable uniqueness and returns the original receipt on identical retry. Remove module allowlist as the authority; distinguish conflicting payloads from identical retries.
- Original acceptance: Exercise every financial source, concurrent duplicates, changed payloads and restart after commit; no duplicate economic effect.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

**Calculations decision:** Exclude financial operation identity.

**Acceptance gate:** Repeated input yields same result without allocating transaction IDs.

**Outstanding:** Verify actual source, canonical API, consumer mapping and applicable tests; no retirement authorised.

## OVL-164 — Journal writer capability boundary

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `adapters/database`, `kernel/ledger-core`, `kernel/ledger-services`, `accounting`, `application`, `xtask`.
- Original destination: Keep low-level storage tests, but restrict production journal writes to a validated commit contract carrying Ledger Core evidence and authoritative scope. Generic record CRUD must not be an alternative financial writer.
- Original acceptance: Enumerate all mutation call sites; negative tests reject unvalidated append, update, delete and import paths across backends.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

**Calculations decision:** Exclude journal writers.

**Acceptance gate:** Negative dependency fixture rejects journal writer.

**Outstanding:** Verify actual source, canonical API, consumer mapping and applicable tests; no retirement authorised.

## OVL-165 — Concurrent chain commitment and retry

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `adapters/database`, `kernel/ledger-core`, `application`, `runtime`.
- Original destination: Preserve atomic predecessor compare-and-append; Application retries only after rereading and revalidating state, Runtime bounds retry work, Database serialises commitment within Book scope.
- Original acceptance: Run on SQLite and PostgreSQL with separate connections, many writers, process restart and independent Books; prove no forks or lost acknowledged writes.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

**Calculations decision:** Exclude concurrent commitment and retries.

**Acceptance gate:** Repeated calculations never append journal entries.

**Outstanding:** Verify actual source, canonical API, consumer mapping and applicable tests; no retirement authorised.

## OVL-166 — Period state and commit isolation

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `accounting`, `adapters/database`, `application`, `security`.
- Original destination: Accounting owns period policy; Database must atomically check period version with append; Application enforces authorised close/reopen and dependency completion.
- Original acceptance: Race closing, reopening and posting, including backdated entries; every outcome corresponds to an authorised serial order.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

**Calculations decision:** Exclude period enforcement.

**Acceptance gate:** Supplied dates affect math only; no period state mutation.

**Outstanding:** Verify actual source, canonical API, consumer mapping and applicable tests; no retirement authorised.

## OVL-167 — Atomic business operation and durable receipt

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `application`, `adapters/database`, `platform/events`, `runtime`, `accounting`.
- Original destination: Application defines operation transaction boundary; Database atomically persists journal, required business state, operation receipt and durable event intent, or uses explicit recoverable workflow for external effects.
- Original acceptance: Inject failures before and after each durable boundary; recover without partial recognised transactions or duplicate events; reconcile unknown commit outcomes.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

**Calculations decision:** Exclude durable receipts.

**Acceptance gate:** Successful arithmetic cannot imply committed operation.

**Outstanding:** Verify actual source, canonical API, consumer mapping and applicable tests; no retirement authorised.

## OVL-168 — Precision and independent verification coverage

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `kernel/ledger-core`, `accounting`, `adapters/database`, `xtask`, `workflows`.
- Original destination: Preserve these regression tests; reconcile generic numeric ingress with journal-specific parsing. Independent suite must verify all mandatory backend and transport paths, not only MemoryGraph.
- Original acceptance: Execute exact arithmetic, wire round-trip, tamper, reversal and backend parity tests with recorded evidence; no silent skips.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

**Calculations decision:** Require exactness and independent numerical tests.

**Acceptance gate:** 9007199254740993 + 1 = 9007199254740994; reject overflow.

**Outstanding:** Verify actual source, canonical API, consumer mapping and applicable tests; no retirement authorised.

## OVL-169 — Durability and recovery evidence

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `adapters/database`, `runtime`, `application`, `audit`, `kernel/ledger-services`.
- Original destination: Database owns durable commit and recovery configuration; Runtime owns restart orchestration; Application resolves uncertain outcomes by operation receipt. Audit verifies recovered chain and business state.
- Original acceptance: Crash injection, restart, backup restoration and recovery on supported backends; distinguish acknowledged commits from uncertain outcomes; verify no acknowledged loss.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

**Calculations decision:** Exclude recovery infrastructure.

**Acceptance gate:** No file or database access in pure calculation.

**Outstanding:** Verify actual source, canonical API, consumer mapping and applicable tests; no retirement authorised.

## OVL-170 — Runtime composition dependency extraction

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `runtime`, `application`, `apps/api-server`, `apps/local-runtime`, `apps/sync-server`, `xtask`.
- Original destination: Extend OVL-108: extract reusable governed transport assembly into an appropriate shared library; Runtime owns execution, Application owns use cases, app roots select profiles. Preserve existing route compatibility.
- Original acceptance: Build each profile independently; verify no runtime library depends on an app package and shared routes retain identical enforcement.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

**Calculations decision:** Exclude Runtime assembly.

**Acceptance gate:** Build calculator library independently of app roots.

**Outstanding:** Verify actual source, canonical API, consumer mapping and applicable tests; no retirement authorised.

## OVL-171 — Access-control exact value dependency

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `common`, `platform/access-control`, `xtask`.
- Original destination: Common supplies exact typed values and identifiers; ABAC owns comparison semantics, RBAC role grants. Introduce only necessary lower-level dependencies; do not duplicate Money or import Accounting.
- Original acceptance: Test exact threshold comparisons above 2^53, missing attributes, currency mismatches and deny semantics across transports.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

**Calculations decision:** Use Common exact values; no ABAC decisions.

**Acceptance gate:** Compare adjacent integers above 2^53 without float coercion.

**Outstanding:** Verify actual source, canonical API, consumer mapping and applicable tests; no retirement authorised.

## OVL-172 — Book membership dependency migration

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `platform/books`, `platform/tenancy`, `platform/offline-sync`, `npo`, `application`.
- Original destination: Move authoritative Book and membership contracts to Books/Tenancy, preserving NPO-specific governance and Offline Sync replication. Use Application for cross-domain operations.
- Original acceptance: Inventory imported symbols before migration; preserve offline membership and revocation semantics; reject new membership ownership in sync.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

**Calculations decision:** Exclude membership and replication.

**Acceptance gate:** No Book or Tenancy dependency.

**Outstanding:** Verify actual source, canonical API, consumer mapping and applicable tests; no retirement authorised.

## OVL-173 — Wire and API calculation delegation

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `adapters/wire`, `application`, `apps/api-server`, `xtask`.
- Original destination: Extend OVL-115/129/158: canonical Application use-case dispatch; Wire handles transport encoding. Pure calculations may remain exposed through explicitly governed stateless contracts. Update dependency rules before introducing any new edge.
- Original acceptance: Compare native and HTTP results, errors, policy versions and authorisation; no competing financial recognition path.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

**Calculations decision:** Preserve transport parity; Application enforces policy.

**Acceptance gate:** Native and HTTP decoded numeric result and typed error agree.

**Outstanding:** Verify actual source, canonical API, consumer mapping and applicable tests; no retirement authorised.

## OVL-174 — Manifest graph versus resolved graph verification

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `xtask`, `common`, `kernel/ledger-core`, `kernel/ledger-services`, `adapters/database`.
- Original destination: Extend OVL-157/161: xtask must reconcile actual package inventory, normal/build/dev/target/optional edges and aliases with Cargo metadata and locked resolution. Maintain independent suite dependencies without treating dev-only edges as runtime violations.
- Original acceptance: Generate machine-readable resolved graph per supported profile; check strongly connected components, forbidden directions, exception scope and missing members. Do not certify cycle freedom from this manual manifest review.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

**Calculations decision:** Verify resolved dependency graph across profiles.

**Acceptance gate:** Inspect normal/build/dev/optional/target edges; no incomplete pass.

**Outstanding:** Verify actual source, canonical API, consumer mapping and applicable tests; no retirement authorised.

## OVL-175 — Canonical Domain Identity specification

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `identity`, `platform/identity`, `xtask`.
- Original destination: Consolidate valid requirements into IDENTITY-DESIGN.md after approval; retain historical provenance and mark the other document superseded or archive it under approved governance. Do not delete either now.
- Original acceptance: Compare both complete documents, preserve requirement traceability, and ensure one normative owner.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

**Calculations decision:** Exclude Identity ownership.

**Acceptance gate:** No identity registry or identity dependency.

**Outstanding:** Verify actual source, canonical API, consumer mapping and applicable tests; no retirement authorised.

## OVL-176 — Platform Identity document target mismatch

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `platform/identity`, `xtask`.
- Original destination: Retain verified PLATFORM-IDENTITY-DESIGN.md as canonical unless an approved rename is required; update internal target and references.
- Original acceptance: Validate canonical paths and references without creating a second specification.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

**Calculations decision:** Exclude authentication specifications.

**Acceptance gate:** No competing identity document or engine.

**Outstanding:** Verify actual source, canonical API, consumer mapping and applicable tests; no retirement authorised.

## OVL-177 — Authentication versus financial security ownership

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `accounting`, `platform/identity`, `security`, `application`.
- Original destination: Clarify Accounting consumes verified evidence; Platform Identity authenticates, access-control evaluates permissions, domain Security evaluates final policy and obligations, Application enforces; shared cryptographic primitives remain separately governed.
- Original acceptance: Cross-document ownership matrix and operation evidence contracts agree; no second authentication engine.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

**Calculations decision:** Exclude authentication and security enforcement.

**Acceptance gate:** Numerical success cannot grant permission.

**Outstanding:** Verify actual source, canonical API, consumer mapping and applicable tests; no retirement authorised.

## OVL-178 — Ledger lifecycle versus workflow authority

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `kernel/ledger-services`, `kernel/ledger-core`, `accounting`, `workflow`, `application`.
- Original destination: Ledger Services may expose ledger-facing lifecycle views and validation; Accounting owns financial recognition and correction policy, Workflow owns approval processes, Application coordinates, Database commits.
- Original acceptance: Each transition has one authority and durable evidence; no generic state transition can bypass posting invariants.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

**Calculations decision:** Exclude lifecycle transitions.

**Acceptance gate:** No journal or workflow mutation from calculator.

**Outstanding:** Verify actual source, canonical API, consumer mapping and applicable tests; no retirement authorised.

## OVL-179 — Design provenance and readiness consistency

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `identity`, `platform/identity`, `accounting`, `kernel/ledger-core`, `kernel/ledger-services`, `security`, `xtask`.
- Original destination: Separate historical evidence, pinned current baseline, proposed target and verified readiness; explicitly track unavailable local contracts without assuming implementation or absence. Remove conversational process residue in approved rewrites.
- Original acceptance: Every rewritten design has canonical path, baseline commit, evidence scope, requirement traceability and explicit unverified dependencies.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

**Calculations decision:** Record provenance and evidence maturity.

**Acceptance gate:** Pinned baseline and proposed paths labelled separately from verified source.

**Outstanding:** Verify actual source, canonical API, consumer mapping and applicable tests; no retirement authorised.

## OVL-180 — Security decision composition and evidence completeness

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `security`, `platform/access-control`, `platform/identity`, `platform/tenancy`, `application`.
- Original destination: RBAC and ABAC resolve permission evidence; Security composes protective obligations with authoritative identity and tenancy evidence; Application enforces before commitment. Incomplete policy enumeration or unavailable mandatory evidence must not grant access. Refines OVL-094/147.
- Original acceptance: Test deny precedence, missing evidence, policy pagination and revision changes at commitment across all transports.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

**Calculations decision:** Exclude security composition.

**Acceptance gate:** Missing security evidence never becomes a numerical grant.

**Outstanding:** Verify actual source, canonical API, consumer mapping and applicable tests; no retirement authorised.