# Adversarial amount vectors

`vectors.json` holds amount texts written to slip past a careless reader: seven places, an exponent, spaces, separators, words,
hexadecimal, digits from another script, doubled points and signs. `tests/security_contracts.rs` checks that every one is refused as an
amount; none is rounded, trimmed or guessed.
