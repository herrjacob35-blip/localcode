// SPDX-License-Identifier: Apache-2.0
#[cfg(test)]
mod tests {
    #[test]
    fn ignore_and_negation_rules_match() {
        let rules = localcode::fs::ignore::IgnoreRules::parse("*.tmp\nbuild/\n!important.tmp\n");
        assert!(rules.ignored("cache.tmp"));
        assert!(rules.ignored("build/output"));
        assert!(!rules.ignored("important.tmp"));
    }
}
