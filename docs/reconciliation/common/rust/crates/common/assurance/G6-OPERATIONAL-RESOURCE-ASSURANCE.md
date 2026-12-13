# Batch 176 — G6 operational and resource assurance

Status: proposed acceptance specification; G6 open. Fresh hash.rs retrieved at pinned commit a8b5ac33941a5a008718c45c6771f0d78de503d3, blob d594ca880ce8314235789b428afc40426067b420. state_for copies input via to_vec, pads the copy and computes (data.len() as u64)*8 without checked multiplication. This is source evidence, not measured performance. Preserve sha256_hex compatibility and qualify streaming separately.

## Controlling contracts
Reuse FC-102 src/validation/resource_budget.rs and RFM-01–08. Runtime owns scheduling, admission and durable orchestration; Common owns local checked computation. No global business cap. Algorithmic limits (including SHA-256 message length) remain mandatory. No claim of recovery from process abort.

| Contract | Proposed executable Rust acceptance | Evidence required |
|---|---|---|
| FC-102 | Reserve child budgets atomically; reject overflow and overcommit; release exactly once | Parent/child accounting trace and cancellation race tests |
| FC-403 benches/accumulation.rs | Compare exact serial and partitioned reductions | Input digest, partition sizes, work count, peak memory |
| FC-404 benches/allocation.rs | Signed conservation and bounded residual work | Recipient count, weight sizes, scale, termination evidence |
| FC-405 benches/encoding.rs | Stream canonical encoding; reject expansion before allocation | Input/output bytes, scratch peak, edition |
| FC-406 benches/hashing.rs | Compare streaming and one-shot digests at padding boundaries; check length before update | Known-answer vectors, chunk sizes, peak memory |
| FC-407 benches/identifiers.rs | Measure generation and validation separately | Concurrency, namespace, collision evidence; no claim of global uniqueness from finite tests |
| FC-408 benches/monetary.rs | Vary coefficient digits and scale; enforce budget before expansion | Exact result, work count, peak memory |
| FC-425 tests/concurrency/cases.rs | Concurrent reservations, cancellation and failed joins | No partial publication or overcommit |
| FC-430 tests/determinism/cases.rs | Vary partitioning and scheduling | Exact results equal; approximate results use qualified reduction order and bounds |
| FC-436 tests/resource_limits/cases.rs | Zero, exact boundary, one-over and overflow budgets | Typed failure; unchanged prior state |

## Operational protocol
Reserve before allocating; account input, scratch and output separately; charge cumulative work independently of elapsed time. Cancellation is cooperative at documented boundaries. A failed child prevents publication of a complete aggregate. Release reservations once on all recoverable paths. Checkpoint binds edition, input prefix digest, cursor and consumed budget; reject mismatch. Never persist secrets in diagnostics. Offline execution requires local qualified inputs; missing reference data is explicit failure. Cache ownership remains outside Common. No durable transaction or ledger commitment is implied by a completed computation.

## Measurement and release
Record revision, Rust toolchain, target, features, workload edition, fixture digest, partitioning, peak memory, work count, elapsed distribution and result. Use caller-approved target-specific thresholds, not invented universal latency or memory targets. Compare baseline and candidate under identical conditions. Test constrained mobile and server targets separately. No benchmark, Rust test or workload execution performed in this batch. All ten contracts remain open; no new paths or dependency edges admitted. Python only for archive processing and checksum verification.
