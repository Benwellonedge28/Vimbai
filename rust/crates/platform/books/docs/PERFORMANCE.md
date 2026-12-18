# Performance

**Contract:** TRUST3-BK-17 · **Owner lane:** Books · **Status:** Proposed; runtime verification NotRun.

**Source:** [57. Documentation architecture, line 1926](https://github.com/Benwellonedge28/Vimbai/blob/ddae2b599eecf9032955ce2d6fa2698e358ccd1d/rust/crates/platform/books/BOOKS-DESIGN.md#L1926). The master names this target; the contract below proposes the implementation behavior. Status and outcome labels are semantic names, not claims about existing APIs, Rust types or wire values.

## Implementation behavior

Record workload, clock, provider and hardware; measure phase latency, peak resources and typed outcomes together. Never equate partial results with successful throughput.

## Authority and compatibility

Books owns Book identity, lifecycle and metadata. Tenancy, Security, Documents and Ledger Core retain their authorities. The Hustle profile is declarative and non-custodial, never a second ledger.

Retain all named Book profiles and their legacy aliases; keep encrypted artefact interpretation versioned. No change to the carried-forward Books master.

## Failure and recovery contract

BenchmarkScopeUnqualified prevents extrapolation beyond measured profiles.

If a durable effect may already exist, resolve its original operation and authoritative receipt before attempting another. Do not report an uncommitted or unfalsifiable state as success. Changes affecting interpretation require an explicit version or migration rather than a silent default.

## Acceptance fixture (TRUST3-BK-17-A1)

Budget-exhausted supported mobile run reports refusal and excludes incomplete copies from completed throughput.

**Evidence required:** exact input revisions and build/profile, observed disposition, and before/after state at the named owner or expected no-dispatch boundary. Mark Passed only on matching executed evidence.
