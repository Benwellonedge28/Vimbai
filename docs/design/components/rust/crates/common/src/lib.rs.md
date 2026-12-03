# src/lib.rs — implementation contract

Status: D2 candidate; unclaimed local design, not frozen.
Source: `rust/crates/common/src/lib.rs`; commit `0801fdb6807c99f985a6a8ace878cf9de42345c6`; blob `73ad8040a697df04af553b24bb660f5b624d1a4a`. Complete source inspected. Proposed interfaces below are not existing APIs.

## Authority and existing exports
Exports twelve modules (clock, currencies, dates, document_money, fx, hash, ids, iso_currencies, ledger, money, normal, numbers), plus service_id, Money and MoneyError. py_round/py_round2 duplicate numeric helpers; favorable_adverse classifies zero and NaN as Adverse; py_float_repr is compatibility formatting. with_id overwrites object id and silently ignores nonobjects. secret_from selects first nonempty trimmed VIMBAI_JWT_SECRET then JWT_SECRET; secret_from_environment reads process state. No key provenance, strength or rotation validation here.

## Proposed public boundary
Keep common as dependency-light shared vocabulary and pure computation. Reexport canonical validated types only after their owning contracts stabilize. Delegate approximate rounding to numbers, exact rounding to Money. Introduce explicit variance direction policy and typed Neutral/Invalid outcomes; preserve legacy labels only in versioned presentation adapters. with_id becomes fallible projection of committed identity; reject mismatched existing id and nonobject input. No authorization or persistence proof from JSON stamping. Move secret resolution to deployment bootstrap/key authority; common may expose opaque key reference interface only if dependency graph permits. Legacy environment adapter detects conflicting aliases, rejects invalid configured values, preserves secret bytes rather than silently trimming, redacts diagnostics, and resolves once at startup. Engine and sync consume same immutable key snapshot and rotation policy, not independent environment reads. Missing keys with existing state require recovery, not implicit regeneration.

## Integration and migration
Inventory all public symbols and downstream imports before deprecation; compatibility shims must be marked non-authoritative and cannot bypass verified financial or security paths. No reverse dependency on adapters, services or runtime. Compile-fail checks prevent construction of privileged evidence through common. Offline startup uses local authorized key provider. Fail closed on unavailable key, preserve unrelated calculation functionality. Resource budgets passed explicitly; no process-wide mutable policy. D4 blocked by consumer and nested instruction audit.

## Acceptance criteria
1. Public export inventory matches source and approved migration map.
2. Exact posting never uses py_round2.
3. Approximate rounding has one implementation authority.
4. Neutral and invalid variance inputs distinguishable.
5. Identity projection rejects conflicting IDs.
6. Nonobject projection fails explicitly.
7. Conflicting secret aliases fail startup without revealing values.
8. Engine and sync agree on key revision during rotation.
9. Common builds without storage or network dependency.
10. Legacy adapters cannot construct privileged verified evidence.
