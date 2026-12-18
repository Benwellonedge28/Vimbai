# How to implement and run the Batch 044 acceptance matrix

**Designed / NotRun.** This packet contains **160 authored operation contracts** and **1,600 derived acceptance cases**. Each operation defines its own input, pre-state, qualified owner result/state delta, independent witness, and forbidden effect. For each operation, the matrix specifies ten different controls or observations, with separate expectations for reads and writes. These are not 1,600 individually authored source implementations or executed tests.

Begin with [the Hustle Book build sequence](BATCH-044-HUSTLE-FIRST-HANDOFF.md). Use [the operation register](BATCH-044-OPERATION-INDEX.md) to locate the corresponding acceptance IDs. Use the protection and recovery procedures in [Batch 043](BATCH-043-IMPLEMENTATION-GATES.md).

## Fixture controls

- Recreate a fresh isolated fixture for each case ID. Use its operation seed as the control and change only the case's named condition. Positive control is the seed outcome, including a refusal when the operation explicitly exercises a refusal.
- For a refusal seed, isolate the new case condition at its test seam, using a separately named and qualified near-valid control when the baseline refusal would mask the new check. If that control cannot be modeled for an existing implementation, record Blocked with the missing port or policy; do not waive the gate or claim a rejection proved the second check.
- A read may have approved access logging, cache-local touch or telemetry. It must not alter protected business state, broaden scope, create a write reservation, or expose confidential evidence. A write may be only a draft, queue action or configuration update: its declared owner delta is the maximum permitted effect, not blanket permission to commit money, inventory, external dispatch or posting.
- Substitutions use actual typed namespace (such as Book, module tenant, archive scope, provider configuration, deployment environment or candidate generation). Do not inject a fictitious Book ID into release workflows.
- Read cases identify query semantics with scope, version, sort, selector and frozen source cut; write cases key the stable owner intent, canonical digest and expected generation. Any correlation ID used for diagnostics remains distinct from both.
- Independent witness means a qualified owner endpoint, query or protected internal test observer that does not derive its expected result from the same output under test. Check before and after. For pre-dispatch refusal prove no owner call; for unknown after handoff, correlate original disposition instead of reenacting the operation.
- Pass requires exact candidate artifact, configuration and profile, observed controls, and relevant independent witness. Record not-yet-wired capabilities as NotRun/Blocked, not simulated production success. Run all fixtures locally or in expressly authorized isolated test environments only. No real external provider calls, workflows, customer data or fund movement.

## Why these controls are separate

01 isolates the expected owner seam. 02 distinguishes scope. 03 distinguishes current authority from valid shape. 04 checks supported contract/revision. 05 checks genuine repeat behavior. 06 changes semantic content or query membership and challenges identity equivalence. 07 applies interruption at a controlled stage. 08 tests owner/proof unavailability. 09 exercises representation precision, absence and required metadata. 10 verifies provenance and safe disclosure. Do not count one run or one observed boolean as proof of all ten.

## Publication gate

Any implementation delivery records: contract ID, selected case ID, source commit and callable target/port, owner, candidate digest and profile; pre/post values/readback, documented error/coverage and non-effects; separate proof of safe compatibility where a current user path is affected. Required prerequisites remain a checked readiness list. No code or Green CI assertion is part of this archive.
