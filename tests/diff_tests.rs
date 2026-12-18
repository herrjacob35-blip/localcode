// SPDX-License-Identifier: Apache-2.0
#[cfg(test)]
mod tests {
    #[test]
    fn line_diff_preserves_equal_delete_and_insert_operations() {
        use localcode::diff::{diff_lines, DiffOp};
        let diff = diff_lines("a\nb\nc", "a\nx\nc").expect("diff");
        assert!(diff.iter().any(|line| line.op == DiffOp::Equal));
        assert!(diff.iter().any(|line| line.op == DiffOp::Delete));
        assert!(diff.iter().any(|line| line.op == DiffOp::Insert));
    }

    #[test]
    fn inline_and_hunk_review_are_deterministic() {
        use localcode::diff::inline::inline_diff;
        use localcode::diff::patch::{Hunk, PatchDecision};
        let inline = inline_diff("abc", "axc");
        assert!(!inline.is_empty());
        let mut hunk = Hunk {
            old_start: 0,
            old_lines: vec!["old".to_owned()],
            new_lines: vec!["new".to_owned()],
            decision: PatchDecision::Accepted,
        };
        assert_eq!(hunk.apply("old\n").expect("apply"), "new\n");
        hunk.decision = PatchDecision::Rejected;
        assert_eq!(hunk.apply("old\n").expect("reject"), "old\n");
    }
}
