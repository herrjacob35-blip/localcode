// SPDX-License-Identifier: Apache-2.0
#[cfg(test)]
mod tests {
    #[test]
    fn split_and_inset_remain_inside_their_parent() {
        use localcode::gfx::geometry::Rect;
        use localcode::ui::layout::{self, Axis, Insets};
        let rect = Rect::new(10, 20, 300, 200);
        let (first, second) = layout::split(rect, Axis::Horizontal, 100);
        assert_eq!((first.width, second.width), (100, 200));
        let inset = layout::inset(rect, Insets::all(10));
        assert_eq!(
            (inset.x, inset.y, inset.width, inset.height),
            (20, 30, 280, 180)
        );
    }

    #[test]
    fn focus_cycles_and_scroll_clamps() {
        use localcode::ui::focus::FocusManager;
        use localcode::ui::scroll::Scroll;
        let mut focus = FocusManager::new(vec![1, 2, 3]);
        assert_eq!(focus.focused(), Some(1));
        focus.next();
        assert_eq!(focus.focused(), Some(2));
        focus.previous();
        assert_eq!(focus.focused(), Some(1));
        let mut scroll = Scroll::new(20, 100);
        scroll.scroll_by(500);
        assert_eq!(scroll.offset, 80);
        scroll.scroll_by(-500);
        assert_eq!(scroll.offset, 0);
    }

    #[test]
    fn text_widgets_accept_keyboard_and_mouse_state() {
        use localcode::gfx::geometry::Rect;
        use localcode::ui::checkbox::Checkbox;
        use localcode::ui::text_input::TextInput;
        use localcode::ui::widget::{UiEvent, Widget};
        let mut input = TextInput::new(1, Rect::new(0, 0, 100, 20), 256);
        assert!(input.handle_event(UiEvent::Text {
            code_unit: b'a' as u16
        }));
        assert_eq!(input.text, "a");
        let mut checkbox = Checkbox::new(2, "Wrap", Rect::new(0, 0, 100, 20));
        assert!(checkbox.handle_event(UiEvent::Key {
            code: 32,
            pressed: true
        }));
        assert!(checkbox.checked);
    }
}
