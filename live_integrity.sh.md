# Ownership

This file owns the safe review boundary for the existing root-level live_integrity diagnostic script. Exact source [live_integrity.sh](live_integrity.sh) at commit ad1ab92eba34d692aa4ab992876ee5d7a72c7b52, SHA-256 673db5164a24503a848d5b444b7b9735821bedd471a71fda867c344a7cee65df.

# Does not own

It does not own authentication, process startup, production data, external service access, posting, account/Book mutation or deployment.

# Invariants

The existing source's observable intent is comparing a synthetic empty-book integrity view with the view after three sample posted journal records. It has process/store side effects and sample authentication material and printed snippets are not assertions or proof of integrity. Do not execute this diagnostic. Ledger Core retains integrity authority.

# Integration

```text
Frozen synthetic diagnostic records
   ↓
live_integrity review contract
   ↓
Read-only engineering acceptance evidence
```

# Scalability

No semantic limit is imposed on scoped legitimate descriptor records. Process bounded pages within configured review budgets; return explicit incomplete evidence rather than silently dropping records.

# Determinism

Pin fixture identity and ordered snapshots or explicit period boundaries; preserve observed owner evidence separately from display labels.

# Resource safety

Use safe Rust owner tooling, checked sizes and bounded metadata inspection, only inert synthetic inputs. Never contact a listed address, operate a service, process live credentials or change business records. Preserve redacted diagnostic metadata.

# Errors

Classify unsafe isolation, syntax errors, incomplete evidence and conflicting scope separately. No process exit or printed success establishes feature readiness.

# Serialization

Retain source checksum, fixture edition, synthetic observation scope and result classification, never credentials, tokens or identifying output.

# Testing

**Proposed; NotRun.** Use frozen synthetic evidence representing an empty baseline and three separately supplied posted-record observations. Require distinct integrity evidence per snapshot; absent or mismatched owner evidence remains unresolved, printed success alone fails. Keep actual script execution NotRun.
