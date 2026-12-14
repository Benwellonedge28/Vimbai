# Findings 181–210 — Revision 102

Design-only reconciliation. Original register evidence retained verbatim. All findings remain open.

## OVL-181 — Local security contract evidence boundary

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `security`, `platform/access-control`, `platform/tenancy`, `application`.
- Original destination: Preserve the stated reuse requirement; obtain actual contract and source before defining integration APIs. Do not infer absence locally or invent interfaces. Security owns protective policy; Application composes it.
- Original acceptance: Reconcile contract version, source paths, public interfaces and tests against the approved baseline before design approval.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

- Reconciled owner: Security/Application
- Calculations decision: No protective policy or invented integration API
- Specific acceptance gate: Inspect approved security contract externally; mathematical result never grants access.
- Status: design reviewed; implementation evidence pending.

## OVL-182 — Book association and membership migration

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `platform/books`, `platform/tenancy`, `platform/offline-sync`, `platform/access-control`, `application`.
- Original destination: Tenancy owns association and membership authority; Books owns lifecycle; RBAC owns grants; Offline Sync transports authorised changes and preserves compatibility during migration. Preserve no-detachment rule subject to ADR verification. Refines OVL-095/102/172.
- Original acceptance: Verify one authoritative membership revision, revoked access, atomic owner creation, no detachment, migration and offline conflict tests.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

- Reconciled owner: Tenancy/Books/Access Control
- Calculations decision: No membership or association state
- Specific acceptance gate: Same complete numerical inputs independent of membership; no membership mutation imports.
- Status: design reviewed; implementation evidence pending.

## OVL-183 — Book container versus physical backup and key custody

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `platform/books`, `platform/offline-sync`, `platform/identity`, `security`, `data`, `adapters/database`, `audit`.
- Original destination: Books owns portable container manifest and lifecycle; Data owns retention and backup governance; Database owns physical snapshot and restoration; Security owns protection policy and Identity owns authenticated device evidence; Offline Sync transfers authorised encrypted material. No duplicate snapshot engine.
- Original acceptance: Verify authenticated manifests, scoped key access, consistent revision, restoration integrity and independent ledger verification.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

- Reconciled owner: Books/Data/Database/Security
- Calculations decision: No container, keys or backup
- Specific acceptance gate: No filesystem or crypto service dependency; exact values round-trip externally.
- Status: design reviewed; implementation evidence pending.

## OVL-184 — Exact monetary scale and transport contract alignment

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `common`, `accounting`, `kernel/ledger-core`, `adapters/database`, `adapters/wire`.
- Original destination: Common owns exact representation; Accounting owns recognition and rounding policy; Ledger Core validates exact invariants; Wire owns serialization contract; Database preserves exact values. Separate internal precision from current journal boundary. No silent coercion or rounding. MONEY.md is governing contract, not an automatically authorised rewrite. Refines OVL-082/122/168.
- Original acceptance: Test huge amounts, excess scale refusal, trailing zeros, allocation, exact round trips and authoritative ratio use; reconcile legacy parity without preserving known monetary loss.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

- Reconciled owner: Common Money/Accounting/Wire
- Calculations decision: Preserve internal precision distinct from journal scale
- Specific acceptance gate: 9007199254740993+1=9007199254740994; 0.0000001 must not silently become zero at wire boundary; explicit refusal or authorised rounding; trailing zeros preserve value.
- Status: design reviewed; implementation evidence pending.

## OVL-185 — Book design baseline and capability activation

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `platform/books`, `platform/capabilities`, `platform/monetization`, `platform/access-control`, `security`.
- Original destination: Refresh evidence without claiming implementation; Books owns type applicability, Capabilities owns catalogue, Monetization owns entitlement, Access Control owns permission and Security owns protective conditions. Verify ADR-014 before normative rewrite.
- Original acceptance: Test new Book type registration without global entitlement rewrite; distinguish design-only from implemented and verified capability.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

- Reconciled owner: Books/Capabilities/Monetization
- Calculations decision: No entitlement or activation
- Specific acceptance gate: Numerical API has no subscription or book-type switch.
- Status: design reviewed; implementation evidence pending.

## OVL-186 — Accepted posting authority and enforcement contract

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `accounting`, `kernel/ledger-core`, `kernel/ledger-services`, `adapters/database`, `application`.
- Original destination: Preserve ADR-002 as normative; Accounting prepares authorised intent, Core validates, Database atomically enforces validated commitment, Application coordinates operation receipt. No independent balance or posting rules. Refines OVL-083/086/164.
- Original acceptance: Prove all writer paths invoke canonical validation; reject unchained, unbalanced or duplicate reversal commits across supported backends.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

- Reconciled owner: Accounting/Ledger Core/Database
- Calculations decision: No posting authority
- Specific acceptance gate: Balanced arithmetic is not a validated journal; no writer imports.
- Status: design reviewed; implementation evidence pending.

## OVL-187 — Accounting principles versus shared measurement algorithms

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `accounting`, `common/valuation`, `common/financial_math`, `common/standards`.
- Original destination: Accounting owns applicability, recognition, measurement basis and evidence; delegate numerical algorithms to Common valuation/financial math or appropriate calculation library; standards registry supplies versioned references.
- Original acceptance: One canonical algorithm per method; policy selection and exact numerical conformance tested independently.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

- Reconciled owner: Accounting/Common Valuation/Financial Math
- Calculations decision: Delegate measurement algorithms; policy supplied externally
- Specific acceptance gate: 110/1.1=100; no independent discount solver or recognition decision.
- Status: design reviewed; implementation evidence pending.

## OVL-188 — Account authority and ledger-facing resolution

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `accounting`, `kernel/ledger-core`, `kernel/ledger-services`, `adapters/database`.
- Original destination: Accounting owns account lifecycle and classification; Ledger Services resolves and reads accounts through canonical contracts, Core validates structural invariants. Database enforces identity and uniqueness. Refines OVL-091.
- Original acceptance: No competing chart mutation; resolve account identity and classification at the committed revision.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

- Reconciled owner: Accounting/Ledger Services
- Calculations decision: No account resolution
- Specific acceptance gate: No chart lookup or account mutation; operands supplied.
- Status: design reviewed; implementation evidence pending.

## OVL-189 — Accepted tenancy association and access rule

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `platform/tenancy`, `platform/books`, `platform/offline-sync`, `adapters/gateway`, `apps/api-server`, `adapters/database`.
- Original destination: Preserve ADR-010; Books owns lifecycle, Tenancy association and access; Offline Sync replicates authoritative state without granting rights; gateway and direct API reuse same rule. Refines OVL-095/182; actual detachment reachability not verified.
- Original acceptance: Test last-owner protection, both-rights association, no detachment, direct/gateway parity and no stale membership widening.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

- Reconciled owner: Tenancy/Books
- Calculations decision: No access or association rule
- Specific acceptance gate: No rights inference from numerical result; external ADR verification pending.
- Status: design reviewed; implementation evidence pending.

## OVL-190 — Logical isolation versus physical deployment isolation

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `platform/tenancy`, `adapters/database`, `application`, `adapters/gateway`, `security`.
- Original destination: Tenancy defines logical scope; Database enforces scoped persistence; Application and gateway bind verified scope; infrastructure deployment provides physical separation where required. Do not claim existing storage-layer tenant isolation or invent a competing membership engine.
- Original acceptance: Cross-tenant negative tests for all storage doors, direct and gateway calls; verify separate deployment credentials and restore isolation.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

- Reconciled owner: Tenancy/Database/Infrastructure
- Calculations decision: No deployment or storage isolation logic
- Specific acceptance gate: Same complete inputs across deployments; no shared mutable cache.
- Status: design reviewed; implementation evidence pending.

## OVL-191 — Canonical accounting specification and continuous report contract

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `accounting`, `reporting`, `adapters/database`, `application`, `kernel/ledger-core`.
- Original destination: Retain existing ACCOUNTING-DESIGN.md as canonical; no second normative design. Accounting owns statement semantics, Reporting renders canonical snapshot, Database supplies consistent revision, Application publishes committed receipt. Period closure not prerequisite.
- Original acceptance: Report arbitrary as-of dates from one committed revision; pending operations excluded or explicitly labelled; no duplicate normative design.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

- Reconciled owner: Accounting/Reporting
- Calculations decision: No period-close prerequisite or recognised balance authority
- Specific acceptance gate: At supplied interim date calculate 100+20=120; external snapshot and pending status remain authoritative.
- Status: design reviewed; implementation evidence pending.

## OVL-192 — Ledger Services exception and persisted findings

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `kernel/ledger-services`, `kernel/ledger-core`, `adapters/database`, `xtask`.
- Original destination: Preserve the scoped exception; distinguish verification findings from journal mutations. No new read port merely for layering; evaluate with data-layer split.
- Original acceptance: Gate permits only the documented exception; no posting authority or independent balance comparison in Ledger Services.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

- Reconciled owner: Ledger Services/Core/Database
- Calculations decision: No persistence exception
- Specific acceptance gate: No database dependency or persisted verification findings.
- Status: design reviewed; implementation evidence pending.

## OVL-193 — Business-specific configuration versus immutable invariants

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `platform/books`, `accounting`, `kernel/ledger-core`, `xtask`, `common/classification`.
- Original destination: Books and Accounting own versioned configuration; Ledger Core retains immutable financial invariants; xtask guards business vocabulary.
- Original acceptance: Rename accounts, change currency and fiscal calendar without changing engine code or weakening invariants.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

- Reconciled owner: Books/Accounting/Common Classification
- Calculations decision: Explicit mathematical configuration only
- Specific acceptance gate: Changing account labels does not alter arithmetic; incompatible currency rejected; no invariant overrides.
- Status: design reviewed; implementation evidence pending.

## OVL-194 — Prohibited industry profiles and measure threshold nudges

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `platform/intelligence`, `analytics`, `platform/alerts`, `reporting`, `automation`, `platform/books`, `platform/events`, `platform/notifications`.
- Original destination: Remove conflicting proposed requirements after document verification; distinguish operational security/health alarms from prohibited financial measure nudges; no exception without approved ADR.
- Original acceptance: No industry-selected measure dashboard or financial measure threshold notification; operational alerts separately justified.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

- Reconciled owner: Analytics/Intelligence/Alerts
- Calculations decision: No industry profile or threshold nudges
- Specific acceptance gate: Ratio 20/100=.2 independent of industry; no threshold notification.
- Status: design reviewed; implementation evidence pending.

## OVL-195 — Atomic provisional account creation

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `accounting`, `kernel/ledger-services`, `kernel/ledger-core`, `adapters/database`, `application`.
- Original destination: Accounting owns account eligibility and classification; Ledger Services resolves purposes; Database atomically commits eligible provisional account and journal; Ledger Core validates posting.
- Original acceptance: Concurrent account creation avoids duplicates; failed posting leaves no provisional account; reclassification is a transfer entry.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

- Reconciled owner: Accounting/Ledger Services/Database
- Calculations decision: No provisional account creation
- Specific acceptance gate: Missing account cannot be invented; no transaction side effects.
- Status: design reviewed; implementation evidence pending.

## OVL-196 — Control account creation prohibition

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `accounting`, `platform/books`, `kernel/ledger-services`, `adapters/database`.
- Original destination: Accounting and Books coordinate opening chart; missing control account yields explicit policy refusal; Ledger Services resolves configured account.
- Original acceptance: Missing control account never produces an invented account or partial journal; setup and posting remain distinct.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

- Reconciled owner: Accounting/Books
- Calculations decision: No control account creation
- Specific acceptance gate: No default account identifiers; external missing-account refusal preserved.
- Status: design reviewed; implementation evidence pending.

## OVL-197 — Purpose-based account resolution and legacy compatibility

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `accounting`, `kernel/ledger-services`, `adapters/database`, `xtask`, `common/classification`.
- Original destination: Accounting owns purpose catalogue and chart; Ledger Services provides shared resolution; Database enforces uniqueness; xtask guards new name-based lookups. Reconcile OVL-081 and OVL-091 without inventing business-specific roles.
- Original acceptance: Renaming/localising chart preserves posting; duplicate purposes refused; legacy fallback isolated; explicit missing purpose refusal.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

- Reconciled owner: Accounting/Ledger Services
- Calculations decision: No purpose lookup or legacy name fallback
- Specific acceptance gate: Renaming chart has no effect on supplied numerical operands.
- Status: design reviewed; implementation evidence pending.

## OVL-198 — Supported storage profiles and capability refusal

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `adapters/database`, `runtime`, `infrastructure/compose`, `infrastructure/kubernetes`.
- Original destination: Database owns semantic operations and capability declaration; Runtime selects supported profiles; infrastructure configures deployment. Preserve the migration tool and do not promise multi-store routing as implemented. Extends OVL-125/131.
- Original acceptance: Unsupported capabilities refuse without silent degradation; backend conformance and migration preserve exact records and edges.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

- Reconciled owner: Database/Runtime
- Calculations decision: No backend selection
- Specific acceptance gate: Offline and server vectors identical; unsupported external capability not replaced by fabricated values.
- Status: design reviewed; implementation evidence pending.

## OVL-199 — Schema evolution versus financial recovery

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `adapters/database`, `data`, `infrastructure/security`.
- Original destination: Database owns schema steps; Data and infrastructure govern recovery. Distinguish reversible schema tests from permission to erase production financial history. Extends OVL-126.
- Original acceptance: Both backends share step order; interrupted migration preserves version consistency; newer schema refuses; restoration preserves committed history.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

- Reconciled owner: Database/Data
- Calculations decision: No schema evolution or recovery
- Specific acceptance gate: Algorithm version and historical vectors preserved independently of schema migration.
- Status: design reviewed; implementation evidence pending.

## OVL-200 — Exchange rate authority and market observations

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `banking`, `accounting`, `common/currency`, `common/market_data`, `treasury`, `reporting`.
- Original destination: Preserve Banking rate authority under current ADR; Common Market Data supplies observations, Currency supplies exact primitives, Accounting selects policy and recognises differences. Any relocation requires an approved ADR amendment. Extends OVL-052/065/066.
- Original acceptance: Historical rate revisions remain traceable; no silent fallback; settlement, revaluation and translation reconcile independently.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

- Reconciled owner: Banking rate authority under existing ADR; Common Market Data/Financial Math; Accounting
- Calculations decision: Consume supplied versioned rates; no competing registry or implicit rate selection
- Specific acceptance gate: EUR100 at USD1.1=USD110; corrected rate 1.2 gives USD120 only for explicitly selected revision; absent rate error; no silent 1.0. ADR amendment required for authority relocation.
- Status: design reviewed; implementation evidence pending.

## OVL-201 — Autonomous reporting and pending financial effects

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `accounting`, `reporting`, `application`, `runtime`, `automation`.
- Original destination: Accounting owns recognised financial views and pending status; Application orchestrates fact-to-posting; Reporting renders consistent revisions. Runtime executes due work without requiring a user to start it. Extends OVL-118/191.
- Original acceptance: Reports before close are correct at a stated revision; missing policy refuses posting; provisional figures disclose pending effects.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

- Reconciled owner: Accounting/Reporting/Application/Runtime
- Calculations decision: No autonomous report execution or recognition
- Specific acceptance gate: Supplied estimate 120 distinct from committed balance 100; no implicit posting.
- Status: design reviewed; implementation evidence pending.

## OVL-202 — Executable automation and default rule ownership

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `automation`, `application/automation-hands`, `runtime`, `apps/worker`, `accounting`, `platform/books`.
- Original destination: Automation owns rules; Application automation-hands binds approved actions; Runtime and worker execute durable claims; Accounting owns financial policy; Books coordinates initialisation. Verify exact default activation policy before rewrite. Extends OVL-111/117/118/119.
- Original acceptance: Initialisation is idempotent; due actions are authorised and traceable; no duplicate posting; closing cannot precede required work.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

- Reconciled owner: Automation/Application/Runtime
- Calculations decision: No default rule installation or execution
- Specific acceptance gate: Repeated calculation deterministic, not proof of exactly-once posting.
- Status: design reviewed; implementation evidence pending.

## OVL-203 — Book-owned measure definitions and source vocabulary

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `accounting`, `platform/books`, `reporting`, `analytics`, `platform/intelligence`.
- Original destination: Accounting owns canonical financial measure evaluation; Books owns configuration lifecycle; Reporting and Analytics consume results; Intelligence cannot substitute guessed values or prohibited threshold nudges. Any vocabulary extension requires decision reconciliation.
- Original acceptance: Editable measures use canonical sources, explicit windows and visible errors; no hidden hardcoded industry branch or silent zero.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

- Reconciled owner: Accounting/Books/Analytics
- Calculations decision: No measure registry or source vocabulary extension
- Specific acceptance gate: 20/100=.2; zero denominator undefined; missing source not zero; explicit window supplied.
- Status: design reviewed; implementation evidence pending.

## OVL-204 — Language policy and stale Python parity requirements

- Screening: Direct Calculations rewrite
- Original rewrite keys: `common`, `calculations/*`, `adapters/wire`, `xtask`, `workflows`.
- Original destination: Preserve exact monetary contracts; replace obsolete Python-oracle requirements with independently specified Rust verification vectors and supported client contract tests. Record dependency unsafe-code review separately from crate-root prohibition.
- Original acceptance: No new Python repository artifacts; exact arithmetic verified independently; dependency safety decisions documented.
- Revision 2 gate: Direct: split unique arithmetic from policy and lifecycle; delegate canonical Common algorithms and relocate non-calculation behaviour.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

- Reconciled owner: Calculations/Common/Wire/xtask
- Calculations decision: Safe Rust; independent Rust vectors; no new Python repository artifacts
- Specific acceptance gate: Exact decimal 0.1+0.2=0.3; independent expected vectors and supported client parity; forbid unsafe_code in crate; separately review dependency unsafe usage.
- Status: design reviewed; implementation evidence pending.

## OVL-205 — Modular crate boundaries and Common ownership

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `common`, `application`, `xtask`, `runtime`.
- Original destination: Retain canonical Common types; add modules or independently justified packages only with an approved dependency direction and migration. Preserve one business domain per crate.
- Original acceptance: No competing Money or identifier types; every proposed split has a documented coupling benefit and approved dependency graph.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

- Reconciled owner: Common/Application/xtask
- Calculations decision: No duplicate Money or generic math; justify splits
- Specific acceptance gate: Resolved graph acyclic; Cost Accounting may depend on Variance not reverse; verify canonical type identity.
- Status: design reviewed; implementation evidence pending.

## OVL-206 — Deployment and service catalogue authority

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `runtime`, `infrastructure/kubernetes`, `infrastructure/compose`, `platform/capabilities`, `platform/admin`, `xtask`.
- Original destination: Runtime and infrastructure define deployment profiles, not one service per domain. Keep generated route catalogue authoritative; capability metadata must reference it without duplicating routes.
- Original acceptance: Catalogue regeneration matches published routes; deployment manifests contain only justified independently deployed processes.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

- Reconciled owner: Runtime/Infrastructure/Capabilities
- Calculations decision: No deployment catalogue
- Specific acceptance gate: No service listeners or route registration in numerical crates.
- Status: design reviewed; implementation evidence pending.

## OVL-207 — Published API contract and versioned compatibility

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `application`, `apps/api-server`, `adapters/gateway`, `adapters/wire`, `adapters/database`, `platform/tenancy`, `xtask`.
- Original destination: Root contracts/ owns published schemas; Application owns operation identity, adapters own transport mapping. Replace capped financial reads with complete cursor-backed queries; preserve old clients via versioned migration without weakening mandatory security.
- Original acceptance: Bidirectional route/schema tests, exact money round trips, complete pagination and retry tests; approved migration for incompatible changes.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

- Reconciled owner: Root contracts/Application/Wire
- Calculations decision: Preserve versioned numerical interfaces
- Specific acceptance gate: Exact decimal round-trip and typed error parity; no arbitrary truncation of supplied populations; transport pagination external.
- Status: design reviewed; implementation evidence pending.

## OVL-208 — External payment records and POS scope

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `payments`, `accounting`, `platform/integrations`, `platform/monetization`.
- Original destination: Payments records external financial facts and till operations; Accounting recognises effects; do not expand into custody or execution. Preserve the accepted scope unless formally revised.
- Original acceptance: No custody or settlement execution introduced; external payment evidence and accounting receipts remain traceable.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

- Reconciled owner: Payments/Accounting
- Calculations decision: No custody or settlement execution
- Specific acceptance gate: Gross 100 minus supplied fee 3=97; numerical result not settlement evidence.
- Status: design reviewed; implementation evidence pending.

## OVL-209 — Deferred developer platform and existing integration boundaries

- Screening: Indirect review required; no explicit Calculations rewrite key
- Original rewrite keys: `platform/integrations`, `platform/identity`, `platform/capabilities`, `adapters/gateway`, `application`.
- Original destination: Keep internal integration contracts and identity infrastructure distinct from deferred public developer products. Do not interpret a proposed directory as authorisation to implement deferred features.
- Original acceptance: No deferred product scope enters implementation without documented trigger and approval.
- Revision 2 gate: Indirect: prohibit importing the original destination’s authority into Calculations; review any numerical interface for canonical delegation.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

- Reconciled owner: Integrations/Identity/Application
- Calculations decision: No deferred developer products
- Specific acceptance gate: No developer portal, API-key issuance or external integration execution.
- Status: design reviewed; implementation evidence pending.

## OVL-210 — Canonical calculation paths and reconciliation index aliases

- Screening: Direct Calculations rewrite
- Original rewrite keys: `calculations/*`, `xtask`.
- Original destination: Normalise master keys to calculations/ without renaming repository paths; merge duplicate index rows, preserve all finding IDs, verify actual design filenames before rewriting.
- Original acceptance: One canonical index key per calculation package; existing package names and paths preserved.
- Revision 2 gate: Direct: split unique arithmetic from policy and lifecycle; delegate canonical Common algorithms and relocate non-calculation behaviour.
- Closure evidence required: source and consumer mapping, owner confirmation, numerical parity and boundary tests; pending.

- Reconciled owner: Calculations/xtask
- Calculations decision: Canonical index keys only; preserve physical paths and aliases
- Specific acceptance gate: Verify all 16 existing package design filenames and unique canonical keys; retain all 300 IDs; no rename or deletion until approved migration.
- Status: design reviewed; implementation evidence pending.