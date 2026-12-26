# Option prices by Black and Scholes

## As built, 2026-12-26

The rules and their tests are in [options.rs](options.rs.md). It prices the right to buy or to sell on one day only, without a dividend. The curve comes from
[normal_curve.rs](../../../common/src/numeric/approximation/normal_curve.rs.md).
