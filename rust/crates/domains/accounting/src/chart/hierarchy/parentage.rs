//! Parentage: a parent and child must belong to the same chart, be of compatible types, and the edit must name the parent
//! revision it expects.

pub struct Node {
    pub id: String,
    pub chart: String,
    pub category: String,
    pub revision: u32,
}

pub fn attach(child: &Node, parent: &Node, expected_parent_revision: u32) -> Result<(), String> {
    if child.chart != parent.chart {
        return Err("The parent is in another chart.".into());
    }
    if child.category != parent.category {
        return Err(format!(
            "A {} account cannot sit under a {} account.",
            child.category, parent.category
        ));
    }
    if parent.revision != expected_parent_revision {
        return Err(format!(
            "The parent is at revision {}, not {expected_parent_revision}.",
            parent.revision
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn node(id: &str, chart: &str, category: &str) -> Node {
        Node {
            id: id.into(),
            chart: chart.into(),
            category: category.into(),
            revision: 3,
        }
    }

    #[test]
    fn parent_and_child_must_match() {
        assert!(attach(
            &node("bank", "c1", "asset"),
            &node("current", "c1", "asset"),
            3
        )
        .is_ok());
        assert!(attach(
            &node("bank", "c1", "asset"),
            &node("loans", "c1", "liability"),
            3
        )
        .is_err());
        assert!(attach(
            &node("bank", "c1", "asset"),
            &node("current", "c2", "asset"),
            3
        )
        .is_err());
        assert!(attach(
            &node("bank", "c1", "asset"),
            &node("current", "c1", "asset"),
            2
        )
        .is_err());
    }
}
