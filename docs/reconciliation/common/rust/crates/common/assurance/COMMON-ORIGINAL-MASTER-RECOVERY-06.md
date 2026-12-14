# Common original master recovery 06 — Batch 255

Source: rust/crates/common/COMMON-DESIGN.md, commit 20489782b237c1f0b01303cb5a7a3be3f03eb7d7, blob 20b75c7e5d886b8e054936f8b787249acbd42aaf. Repository offset 54001, next offset 63001, total 77963 characters. Sections 32.1–43.1 (partial). Extracted requirements, not verbatim recovery.

## Reconciliation dispositions (proposed)

- Packaging: retain single vimbai_common as default pending owner approval; specialist modules logically isolated. Independent packages require measurable benefit, ADR-003/R1 reconciliation, xtask classification and cycle checks. No graph edges admitted.
- Integration: Common supplies exact values, identifiers, digests, stable encodings and reproducible primitives; transaction atomicity, isolation, durability, journal invariants, idempotency enforcement, audit and recovery remain with authoritative external components. No consumer registration or reverse imports.
- Accounting: arbitrary valid intervals; no period-close prerequisite. Immediate processing and continuous statements remain Accounting responsibilities.
- Database: lossless persistence and cross-backend equivalence are external obligations; no drivers, schemas, locks, transactions or recovery in Common.
- Identity/security: valid representation is not proof of trust, identity or permission.
- Runtime: explicit resource/precision contexts; no internal worker pool, scheduler or distributed execution framework. Cancellation interface must remain generic.
- Concurrency: immutable values where practical, versioned reference snapshots, no hidden mutable calculation state; exact associative merges equivalent to sequential execution; approximate methods declare reproducibility tolerance.
- Scalability: arbitrary precision, incremental iterators, streaming hashing, efficient keyed aggregation, deterministic ordering; evaluate legacy vector-search replay replacement. No arbitrary business cardinality limits.
- Resource protection: explicit input-size, allocation-work, temporary-memory, parsing-depth and iteration budgets. Mathematical, cryptographic and calendar constants are not business limits. Exhaustion is typed failure or explicitly incomplete result, never success.
- Offline sovereignty: all authoritative primitive operations local; pinned offline reference editions; equivalent authoritative results for identical inputs and versions across deployments.
- Resilience: typed invalid amount, division by zero, precision loss, sequence exhaustion, invalid date, clock failure, unsupported encoding, resource exhaustion and invalid reference data. No transaction retries or infrastructure recovery.
- Compatibility: preserve public interfaces; isolate legacy float and payload behavior, delegate to authoritative exact internals where compatible. Original section 43.1 is incomplete; resume at offset 63001 before finalizing file dispositions.

## Proposed independent acceptance checks

Exact partition sums 100.25 + 200.50 - 50.75 = 250.00; partition merge equals sequential result. Exhausted budget yields typed failure, not zero. Identical pinned offline data yields equivalent results without network. Valid identifier alone grants no authority. Arbitrary valid intervals do not require period closure. No consumer-specific imports or registration. No tests executed.

## Status

63000/77963 characters inspected cumulatively (nominal repository offsets). Original specialist full recovery, physical ownership, signatures, normative precedence and owner approval pending. Preserve OVL-001–300, CO-01–20, DA-01–36, FC-001–487 and 126 G3 routes; all seven implementation gates open. Accounting and Ledger Core unchanged. No Rust implementation or dependency admission.
