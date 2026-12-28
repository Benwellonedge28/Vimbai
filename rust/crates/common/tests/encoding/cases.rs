//! JSON, hexadecimal and base64.

use vimbai_common::encoding::binary::{decode_base64, decode_hex, encode_base64, encode_hex};
use vimbai_common::encoding::binary::{Base64, HexCase};
use vimbai_common::encoding::structured::{number_field, read_json};
use vimbai_common::errors::FieldRef;
use vimbai_common::primitives::values::Presence;

use super::{budget, written, Answer, Case};

const LONGEST: usize = 1000;

pub fn run(case: &Case) -> Option<Answer> {
    let budget = &mut budget();
    (|| match case.operation.as_str() {
        "read_json" => Ok(Some(
            read_json(case.text("json").as_bytes(), budget)?.to_string(),
        )),
        "number_field" => {
            let object = read_json(case.text("json").as_bytes(), budget)?;
            let read = number_field(&object, &FieldRef::new("amount")?, budget);
            Ok(Some(match read.map_err(|located| located.error)? {
                Presence::Absent => "absent".to_string(),
                Presence::Null => "null".to_string(),
                Presence::Present(value) => written(&value)?,
            }))
        }
        "hex" => {
            let hex = encode_hex(case.text("text").as_bytes());
            let back = decode_hex(&hex, HexCase::Lower, LONGEST)?;
            assert_eq!(back, case.text("text").as_bytes());
            Ok(Some(hex))
        }
        "read_hex" => {
            let bytes = decode_hex(case.text("hex"), HexCase::Lower, LONGEST)?;
            Ok(Some(String::from_utf8_lossy(&bytes).into_owned()))
        }
        "base64" => {
            let base64 = encode_base64(case.text("text").as_bytes(), Base64::Standard);
            let back = decode_base64(&base64, Base64::Standard, LONGEST)?;
            assert_eq!(back, case.text("text").as_bytes());
            Ok(Some(base64))
        }
        "read_base64" => {
            let bytes = decode_base64(case.text("base64"), Base64::Standard, LONGEST)?;
            Ok(Some(String::from_utf8_lossy(&bytes).into_owned()))
        }
        _ => Ok(None),
    })()
    .transpose()
}
