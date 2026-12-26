//! What names what.

use vimbai_common::errors::CommonError;
use vimbai_common::foundation::Name;
use vimbai_common::primitives::identifiers::{expect_namespace, Identifier, Namespace};

use super::{Answer, Case};

pub fn run(case: &Case) -> Option<Answer> {
    // written kind/scope/key
    let read = |name: &str| -> Result<Identifier, CommonError> {
        let mut parts = case.text(name).splitn(3, '/');
        let mut next = || parts.next().expect("kind/scope/key");
        let namespace = Namespace::within(Name::new(next())?, next())?;
        Ok(Identifier::new(namespace, next())?)
    };
    (|| match case.operation.as_str() {
        "same" => {
            let same = read("a")? == read("b")?;
            Ok(Some(
                if same { "the same" } else { "different" }.to_string(),
            ))
        }
        "expect" => {
            expect_namespace(&read("a")?, read("b")?.namespace())?;
            Ok(Some("belongs".to_string()))
        }
        "key" => Ok(Some(read("a")?.key().to_string())),
        _ => Ok(None),
    })()
    .transpose()
}
