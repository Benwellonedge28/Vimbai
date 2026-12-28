#![forbid(unsafe_code)]

//! Writing numbers and reading them back.

mod timing;

use timing::{conditions, time};
use vimbai_common::encoding::canonical::{read_stated, write_stated};
use vimbai_common::encoding::structured::read_json;
use vimbai_common::numeric::decimal::{parse_decimal, Decimal};
use vimbai_common::numeric::precision::Scale;
use vimbai_common::validation::{WorkBudget, WorkCost};

fn main() {
    conditions("writing a decimal and reading it back; reading JSON");
    for size in [24, 1_000, 10_000] {
        let digits = "12345678901234567890".repeat(size / 20 + 1);
        let coefficient = digits[..size].parse().expect("digits");
        let value = Decimal::from_parts(coefficient, Scale::new(4));
        time("write_stated, read_stated", size, &value, |budget| {
            read_stated(&write_stated(&value, budget)?, budget)
        });
    }
    for size in [10, 1_000, 10_000] {
        let rows = vec![r#"{"amount":"12345678901234567890.0001","party":"p-1"}"#; size];
        let json = format!("[{}]", rows.join(","));
        let last =
            parse_decimal("12345678901234567890.0001", &mut everything()).expect("a decimal");
        time("read_json", size, &last, |budget| {
            let read = read_json(json.as_bytes(), budget)?;
            let last = read[size - 1]["amount"].as_str().unwrap_or_default();
            parse_decimal(last, budget)
        });
    }
}

fn everything() -> WorkBudget {
    WorkBudget::new(WorkCost {
        work: u64::MAX,
        bytes: u64::MAX,
    })
}
