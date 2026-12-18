// SPDX-License-Identifier: Apache-2.0
#[cfg(test)]
mod tests {
    #[test]
    fn mutating_json_never_panics() {
        let mut seed = 0x1234_5678_u64;
        for index in 0..500 {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            let mut input = String::from(r#"{"a":[1,true,"text"],"n":42}"#);
            for _ in 0..(seed as usize % 8) {
                let position = seed as usize % (input.len() + 1);
                input.insert(
                    position.min(input.len()),
                    char::from_u32((seed as u32 % 95) + 32).unwrap_or('?'),
                );
            }
            let _ = localcode::json::parse(&format!("{input}{index}"));
        }
    }
}
