# Overview

**Contract:** TRUST4-RT-05 · **Owner lane:** Runtime · **Status:** Proposed; runtime verification NotRun.

**Source:** [47. Documentation architecture, line 2021](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/runtime/RUNTIME-DESIGN.md#L2021). The master names this target; the contract below proposes the implementation behavior. Status and outcome labels are semantic names, not claims about existing APIs, Rust types or wire values.

## Implementation behavior

Define one asynchronous runtime coordination boundary with native Safe Rust design, runtime-neutral effect ports and scoped accounting. Jobs remain domain-neutral and no domain rules enter scheduler.

## Authority and compatibility

Runtime owns coordination and resource accounting only; it never grants domain authority or creates a posting. This path is a design proposal for the pinned layout.

Use safe Rust for future implementation. Preserve task identity, scoped leases and classified outcomes through compatible changes.

## Failure and recovery contract

RuntimeCapabilityUnsupported prevents admission for unmet contract, leaving existing jobs observable.

If a durable effect may already exist, resolve its original operation and authoritative receipt before attempting another. Do not report an uncommitted or unfalsifiable state as success. Changes affecting interpretation require an explicit version or migration rather than a silent default.

## Acceptance fixture (TRUST4-RT-05-A1)

Select environment without required persistent lease support: protected durable jobs are refused and local eligible jobs still run.

**Evidence required:** exact input revisions and build/profile, observed disposition, and before/after state at the named owner or expected no-dispatch boundary. Mark Passed only on matching executed evidence.


## Readiness is not measured performance

### Ownership

This file owns capability-specific readiness and runtime observation separation.

### Does not own

This file does not own certifying a backend or activating a policy from performance alone.

### Invariants

A latency measurement stays a measurement for its workload and cut; health, readiness and admission are independently classified. Unproven durable provider blocks that capability despite good timing; rejected tuning trial cannot replace prior approved configuration.

### Integration

~~~text
Scoped provider readiness and measured observations
   ↓
Readiness is not measured performance
   ↓
Supervisor, deployment and workload admission
~~~

### Scalability

Report capability-specific readings independently of global health or one measurement.

### Determinism

Pin fixture, configuration edition and independent evidence cutoff.

### Resource safety

Apply only admitted reversible adjustments and never silently fall back.

### Errors

CapabilityNotReady, MeasurementUnrepresentative, TuningRevisionRefused.

### Serialization

Capability ID, health, readiness, performance measurement and separate editions.

### Testing

**Proposed; NotRun.** Latency target is met without durable backend evidence: report measurement and Not Ready. Unapproved tuning leaves prior edition active.
