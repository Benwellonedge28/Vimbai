# Resource and failure model

Status: proposed normative design; no implementation evidence. Applies to every Common component and FC-001–487. Common supplies local computational controls, not runtime scheduling, database rollback or ledger finality.

## RFM-01 — Budget contract
A caller supplies a versioned budget of work units, maximum live bytes, maximum input bytes, precision/scale growth and cancellation capability. Units and accounting method are explicit per algorithm. No universal business amount, currency count or transaction cap is introduced. Reject negative or unrepresentable budgets. Check before allocation, expansion, parsing or iteration; checked counters cannot wrap. A zero budget permits only explicitly zero-cost operations. Host allocation failure may be unrecoverable; never promise recovery from process termination.

## RFM-02 — Numerical growth
Estimate coefficient and exponent growth conservatively before multiplication, exponentiation, alignment or rational denominator expansion. A small encoded exponent can imply huge expanded storage. Reject expansion exceeding supplied budget without converting to binary floats or rounding silently. Exact results are exact; approximations carry method edition, interval and termination reason. No result is certified merely because successive iterates agree.

## RFM-03 — Streaming and cancellation
A streaming operation consumes bounded chunks with explicit framing and cumulative accounting. Check cancellation at deterministic work boundaries; cancellation is distinct from invalid input and exhaustion. Do not publish a digest, aggregate or complete parse until finalization validates the entire input. A resumable checkpoint binds algorithm edition, input prefix digest, cursor, state and consumed budget; resume rejects mismatched inputs. A checkpoint is not a financial commitment receipt.

## RFM-04 — Failure atomicity
Pure operations return a value or typed failure. Mutable accumulators stage changes and publish only after validation; failed update leaves prior state unchanged. Partial results are separately typed, explicitly incomplete, and cannot be converted to successful financial values without completion. External durable rollback and uncertain transaction resolution belong to Database and application orchestration.

## RFM-05 — Concurrency and isolation
Immutable inputs may be shared; mutable state has explicit exclusive ownership or reviewed synchronization. Partitioned work must preserve exact mathematical result and stable reduction order where approximation is order-sensitive. Child budgets cannot collectively exceed parent budget; reservations and release are checked. No hidden global mutable precision, random seed or locale. Runtime owns scheduling and admission.

## RFM-06 — Failure taxonomy
Distinguish invalid input, incompatible identity, unsupported version, missing evidence, ambiguity, domain error, nonconvergence, precision insufficiency, resource exhaustion, cancellation and internal invariant violation. Preserve safe context and causal category without exposing monetary payloads, secrets or identifiers in diagnostics. Retry only with explicit changed conditions; no automatic downgrade to a weaker algorithm.

## RFM-07 — Acceptance matrix
| Case | Expected |
|---|---|
| Huge exponent under small budget | Exhaustion before expansion |
| Failed accumulator update | Prior value unchanged |
| Cancelled digest | No final digest |
| Resume with different prefix | Reject |
| Child budget sum exceeds parent | Reject reservation |
| Solver reaches work limit | Nonconvergence/exhaustion, no certified root |
| Exact result beyond wire scale | Preserve internally; explicit boundary rejection |
| Unknown algorithm edition | Unsupported, no fallback |

## RFM-08 — Qualification
Exercise boundary budgets, injected allocation refusal where recoverable, cancellation at each work boundary, malformed streams, adversarial exponents and parallel partitioning. Record peak resource use and deterministic work counts independently of wall-clock timing. No production readiness claim until executable tests and target-platform measurements pass. Preserve historical semantics and all existing Common contracts.


## Batch 69 scalability reconciliation

Budget estimates cover input, scratch and output independently; cancellation is cooperative and exhaustion never returns a fabricated result. See SP-01,02,09,10.


## Batch 70 — concurrency reconciliation

Partition failure must not publish a complete result. Checkpoint state binds input digest and algorithm version; runtime owns retry and cancellation.

See `assurance/CONCURRENCY-DISTRIBUTED-QUALIFICATION.md` for acceptance and evidence.


## Batch 71 — Operational diagnostics
Budget exhaustion and nonfinite results must be explicit typed outcomes. Diagnostic payload budgets must be independently configurable; never truncate financial values to fit telemetry. See `OBSERVABILITY-DIAGNOSTICS-QUALIFICATION.md`.


## Batch 72 policy qualification
CP-07 requires caller budgets and typed exhaustion without silent precision reduction. See `assurance/CONFIGURATION-POLICY-EXTENSIBILITY-QUALIFICATION.md`.


## Batch 136 — Shared error propagation

Indexed 27 extracted error-family tokens with their referencing contracts and proposed ownership; see `assurance/SHARED-ERROR-PROPAGATION-QUALIFICATION.md`. Typed causes, explicit mathematical outcomes, resource exhaustion and compatibility mapping required. No semantic admission or compilation.


## Batch 137 — Precision and resource propagation

Indexed 15 candidate tokens from the lexical type inventory; proposed shared precision, enclosure, quantization and budget rules in `assurance/PRECISION-UNCERTAINTY-RESOURCE-PROPAGATION.md`. 18225 Python reference assertions passed; no Rust execution or readiness promotion.


## Batch 147 — Undefined arithmetic and fallback elimination

Twelve interface groups reconciled in `assurance/UNDEFINED-ARITHMETIC-FALLBACK-CONTRACT.md`; fresh currencies.rs evidence and inherited source findings separated. Strict failure and optional absence contracts, migration and acceptance vectors proposed. No implementation or readiness promotion.


## Batch 150 — Shared error and resource contracts

Ten canonical anchors refined in `assurance/SHARED-ERROR-RESOURCE-CONTRACT-DECISIONS.md`; proposed single budget owner FC-102, checked reservations and joins, explicit cancellation and typed causes. Python integer model: 1771 conservation cases and 105 refusal predicate checks passed. No Rust or fresh source verification; no gate closure or new edges.


## Batch 176 — G6 operational assurance

See `common/rust/crates/common/assurance/G6-OPERATIONAL-RESOURCE-ASSURANCE.md`. Ten existing contracts qualified for proposed Rust acceptance; fresh pinned hash.rs confirms full input copying and unchecked bit length. Reuse FC-102 and RFM-01–08. No execution, dependency admission or gate closure.
