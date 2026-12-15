# Distributed execution acceptance contract — batch 018

Normative proposed accounting requirements, subject to upstream contract verification.

- Inputs: canonical economic evidence, Book and organisation references, effective and recording time, selected policy version, trusted actor and permission evidence, snapshot identity and operation identity. Reuse existing types; no invented upstream API.
- Evaluate deterministically; schedule through Runtime. Cancellation before commitment leaves no committed effect. After an uncertain commit, resolve by original operation identity through the established ledger execution path.
- Offline evaluation may be provisional. Only a verified durable receipt establishes commitment; never promote on sync acknowledgement alone.
- Reconcile conflicting policy versions and evidence revisions explicitly. No last-writer-wins financial mutation; corrections return through Accounting and Core validation.
- Snapshots must identify scope, completeness and watermark. Partial or stale views are labelled; no fabricated global totals.
- Book export and restoration delegate encryption and storage to Books and adapters. Verify financial evidence through ledger authorities before exposing restored results.
- Tests: disconnected retry, conflicting operation identity, revoked access, cross-book isolation, policy-version divergence, partial snapshot, interrupted execution, restore and replay, duplicated external evidence, federation partition and eventual reconciliation. Require exact outcomes and preserved audit provenance.

Status: design acceptance criteria only; no executable tests or upstream interface certification.
