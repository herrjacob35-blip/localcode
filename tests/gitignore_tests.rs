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

    #[test]
    fn mutation_never_panics() {
        let mut seed = 0xfeed_u64;
        for _ in 0..500 {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            let length = seed as usize % 256;
            let mut text = String::with_capacity(length);
            for index in 0..length {
                text.push(
                    char::from_u32((seed.wrapping_add(index as u64) as u32) % 128).unwrap_or('?'),
                );
            }
            let rules = localcode::fs::ignore::IgnoreRules::parse(&text);
            let _ = rules.ignored(&text);
        }
    }
}
