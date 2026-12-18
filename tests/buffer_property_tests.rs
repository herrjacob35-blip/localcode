// SPDX-License-Identifier: Apache-2.0
#[cfg(test)]
mod tests {
    #[test]
    fn random_edits_keep_line_index_consistent() {
        let mut seed = 0x5eed_u64;
        let mut next = |limit: usize| {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            (seed as usize) % limit
        };
        let mut buffer = localcode::editor::Buffer::new("start").expect("buffer");
        for _ in 0..200 {
            let text = buffer.text().to_owned();
            let start = next(text.len() + 1);
            let start = buffer.clamp_offset(start);
            let end = buffer.clamp_offset(start + next(text.len().saturating_sub(start) + 1));
            let inserted = if next(3) == 0 { "\n" } else { "x" };
            buffer.replace(start, end, inserted).expect("random edit");
            let index = localcode::editor::LineIndex::rebuild(buffer.text());
            let expected = buffer.text().bytes().filter(|byte| *byte == b'\n').count() + 1;
            assert_eq!(index.line_count(), expected);
        }
    }

    #[test]
    fn undo_sequence_restores_the_original_buffer() {
        let mut buffer = localcode::editor::Buffer::new("original").expect("buffer");
        let mut history = localcode::editor::History::default();
        for _ in 0..20 {
            let start = buffer.len() / 2;
            let removed = buffer.delete(start, start).expect("delete");
            buffer.insert(start, "x").expect("insert");
            history.record(localcode::editor::Edit {
                start,
                inserted: "x".to_owned(),
                removed,
            });
        }
        for _ in 0..20 {
            history.undo(&mut buffer).expect("undo");
        }
        assert_eq!(buffer.text(), "original");
    }
}
