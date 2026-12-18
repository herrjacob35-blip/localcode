// SPDX-License-Identifier: Apache-2.0
#[cfg(test)]
mod tests {
    #[test]
    fn insert_delete_and_utf8_clamping() {
        let mut buffer = localcode::editor::Buffer::new("héllo").expect("buffer");
        let end = buffer.insert(2, "X").expect("insert");
        assert_eq!(buffer.text(), "hXéllo");
        assert_eq!(buffer.delete(end - 1, end).expect("delete"), "X");
        assert_eq!(buffer.len(), "héllo".len());
    }

    #[test]
    fn line_index_tracks_naive_lines() {
        let buffer = localcode::editor::Buffer::new("a\nbb\nccc").expect("buffer");
        let index = localcode::editor::LineIndex::rebuild(buffer.text());
        assert_eq!(index.line_count(), 3);
        assert_eq!(index.line_start(2), Some(5));
        assert_eq!(index.line_col(5), (2, 0));
    }
}
