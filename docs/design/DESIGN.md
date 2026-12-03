# Hierarchical engineering authority

Status: proposed, unclaimed local design; not frozen. Base commit: `0801fdb6807c99f985a6a8ace878cf9de42345c6`. Authority: comprehensive system design and `docs/design/DESIGN.md`.

## Scope and ownership
Every tracked directory and file, plus approved planned components, requires a traceable specification. Mirror source paths under docs/design/components/; directory contracts use DESIGN.md and file contracts append .md to the full filename. Documentation itself is governed by this contract and inventory, not recursive copies. Generated and binary artifacts require provenance, generator or asset owner, validation and lifecycle contracts.
## Authority and workflow
Global mandates own cross-cutting invariants; directory contracts own boundaries; file contracts own implementation details. Existing 367 sections remain historical proposed specifications until reconciled. Resolve conflicts explicitly; do not silently override. Inventory pinned commit, resolve applicable AGENTS, inspect source, consumers, tests and manifests, build dependency graph, then design independent interfaces before dependents. Strongly connected components require explicit interface extraction or a jointly reviewed contract. No file is frozen merely because it is mentioned.
## Required file contract
Identity, purpose, owns/does not own, inputs/outputs, imports/exports, data types, algorithms, state transitions, invariants, dependency and consumer interfaces, initialization/shutdown, errors, compatibility, migration, resource budgets, hardcoding audit, offline behavior, threat model, trust boundaries, authorization, cryptography, privacy, tenant isolation, failure modes, containment, recovery, audit evidence, tests and freeze criteria. Explain nonapplicability. Include source blob and evidence scope. Distinguish proposed interfaces from observed ones.
## Acceptance
Reject missing source identity, unresolved dependency authority, conflicting normative definitions and unverified claims of conformance. Freeze only after review and required implementation evidence. Coverage states: inventoried, inspected, drafted, reviewed, implementation-ready, conformant, frozen; blocked is an independent flag. Track each separately.


## Batch 386 dependency group

The [Batch 386 checkpoint](coverage/batch-386.md) indexes the scoped storage, wire, authorization and runtime contracts. It links the pinned component specifications and explains current authority conflicts and outstanding integration work. [Repository path inventory](coverage/repository-path-inventory.json) tracks discovery separately from source inspection and readiness.


## Batch 387 tenancy and synchronization

See [Batch 387](coverage/batch-387.md) for the source-pinned access-control contract index, isolated D4 declarations, outstanding ADR-010 authority decisions, and verified continuation requirements.


## Batch 388 membership and durable synchronization

The [Batch 388 checkpoint](coverage/batch-388.md) resolves the ADR-010 authority decisions recorded in Batch 387 and indexes client, protocol and provider contracts and remaining conformance work.


## Batch 389 sync wire and consistency

See the [Batch 389 checkpoint](coverage/batch-389.md) for exact sequence encoding, scoped batch identity, durable receipts and provider snapshot rules. The component supplements document versioned API adaptation, legacy replay ordering and offline lifecycle boundaries.


## Batch 390 authority and migration

See [Batch 390](coverage/batch-390.md) for the qualified membership view, strict planner, provider-specific verify semantics and proposed staged sync migration.


## Batch 391 replay and restore

See [Batch 391](coverage/batch-391.md) for cursor dispatch, immutable claim outcomes, protected restore continuity and specimen verification.


## Batch 392 canonical work-package layout

[Batch 392](coverage/batch-392.md) extends the existing architecture files for Book access and sync. Their existing entries in docs/README.md remain the navigation authority. This cumulative archive retains prior component evidence for traceability.


## Batch 393 authority revision gates

[Batch 393](coverage/batch-393.md) extends the existing Book access and sync architecture files. See the existing docs/README.md entries for navigation.


## Batch 394 writer and authority overview

See [Batch 394](coverage/batch-394.md) for inspected authority writers and the scoped provider storage specimen in the already-indexed architecture files.


## Batch 395 live session authority

The [Batch 395 checkpoint](coverage/batch-395.md) links the existing architecture files for verified credentials and revocation ordering. Parallel runtime authorities must reconcile before profile activation.


## Batch 396 protected credential boundary

See [Batch 396](coverage/batch-396.md) for the hosted, direct and local credential evidence divide and the isolated mapper assessment.


## Batch 397 protected signing and session issuance

The [Batch 397 checkpoint](coverage/batch-397.md) links strict signature verification, qualified key publication, and durable session-backed issuance.


## Batch 398 live key fence and provider transactions

The [Batch 398 checkpoint](coverage/batch-398.md) links shared, SQLite and PostgreSQL design supplements for live key eligibility.


## Batch 399 protected provider activation and recovery

The [Batch 399 checkpoint](coverage/batch-399.md) links protected store selection, key publication and recovery, and the API activation boundary.


## Batch 400 key publication and checkpoint

See the [Batch 400 checkpoint](coverage/batch-400.md) for identity command encoding, provider receipts and protected recovery integration.


## Batch 401 per-Book receipt evidence

The [Batch 401 checkpoint](coverage/batch-401.md) links the canonical proof, staged cutover and protected replay specifications.
