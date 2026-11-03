//! Tests for the right-click Cut/Copy/Paste/Select All menu on non-terminal editors.

use pathfinder_geometry::vector::vec2f;
use warpui::platform::WindowStyle;
use warpui::{App, ViewHandle};

use super::tests::initialize_app;
use super::*;
use crate::menu::MenuItem;

const FORM_TEXT: &str = "hello world";

fn add_editor(app: &mut App, options: EditorOptions) -> ViewHandle<EditorView> {
    let (_, editor) = app.add_window(WindowStyle::NotStealFocus, |ctx| {
        EditorView::new_with_base_text(FORM_TEXT, options, ctx)
    });
    editor
}

/// Each item as `(label, enabled)`, with separators as `("---", false)`.
fn describe(items: &[MenuItem<EditorAction>]) -> Vec<(String, bool)> {
    items
        .iter()
        .map(|item| match item.fields() {
            Some(fields) => (fields.label().to_owned(), !fields.is_disabled()),
            None if item.is_separator() => ("---".to_owned(), false),
            None => panic!("unexpected menu item kind"),
        })
        .collect()
}

fn menu_items(app: &App, editor: &ViewHandle<EditorView>) -> Vec<(String, bool)> {
    editor.read(app, |editor, ctx| {
        describe(&editor.clipboard_context_menu_items(ctx))
    })
}

fn open_menu(app: &mut App, editor: &ViewHandle<EditorView>) -> bool {
    editor.update(app, |editor, ctx| {
        editor.handle_action(&EditorAction::OpenClipboardContextMenu(vec2f(4., 4.)), ctx);
        editor.is_clipboard_context_menu_open()
    })
}

fn items(entries: &[(&str, bool)]) -> Vec<(String, bool)> {
    entries
        .iter()
        .map(|(label, enabled)| (label.to_string(), *enabled))
        .collect()
}

#[test]
fn menu_items_with_selection_are_all_enabled() {
    App::test((), |mut app| async move {
        initialize_app(&mut app);
        let editor = add_editor(&mut app, Default::default());
        editor.update(&mut app, |editor, ctx| editor.select_all(ctx));

        assert_eq!(
            menu_items(&app, &editor),
            items(&[
                ("Cut", true),
                ("Copy", true),
                ("Paste", true),
                ("---", false),
                ("Select All", true),
            ])
        );
    });
}

#[test]
fn menu_items_without_selection_disable_cut_and_copy() {
    App::test((), |mut app| async move {
        initialize_app(&mut app);
        let editor = add_editor(&mut app, Default::default());

        assert_eq!(
            menu_items(&app, &editor),
            items(&[
                ("Cut", false),
                ("Copy", false),
                ("Paste", true),
                ("---", false),
                ("Select All", true),
            ])
        );
    });
}

#[test]
fn menu_items_in_password_field_disable_cut_and_copy() {
    App::test((), |mut app| async move {
        initialize_app(&mut app);
        let options = EditorOptions {
            is_password: true,
            ..Default::default()
        };
        let editor = add_editor(&mut app, options);
        editor.update(&mut app, |editor, ctx| editor.select_all(ctx));

        assert_eq!(
            menu_items(&app, &editor),
            items(&[
                ("Cut", false),
                ("Copy", false),
                ("Paste", true),
                ("---", false),
                ("Select All", true),
            ])
        );
    });
}

#[test]
fn menu_opens_in_form_editor_and_escape_closes_it() {
    App::test((), |mut app| async move {
        initialize_app(&mut app);
        let editor = add_editor(&mut app, Default::default());

        assert!(open_menu(&mut app, &editor));

        editor.update(&mut app, |editor, ctx| {
            editor.handle_action(&EditorAction::Escape, ctx);
            assert!(!editor.is_clipboard_context_menu_open());
        });
    });
}

#[test]
fn menu_does_not_open_in_terminal_editor() {
    App::test((), |mut app| async move {
        initialize_app(&mut app);
        let options = EditorOptions {
            terminal_clipboard_keys: true,
            ..Default::default()
        };
        let editor = add_editor(&mut app, options);

        // The terminal input has its own context menu; right-clicks must reach it.
        assert!(!open_menu(&mut app, &editor));
        editor.read(&app, |editor, ctx| {
            assert!(!editor.clipboard_context_menu_enabled(ctx));
        });
    });
}

#[test]
fn menu_does_not_open_in_read_only_editor() {
    App::test((), |mut app| async move {
        initialize_app(&mut app);
        let editor = add_editor(&mut app, Default::default());
        editor.update(&mut app, |editor, ctx| {
            editor.set_interaction_state(InteractionState::Selectable, ctx);
        });

        // Read-only editors leave right-clicks to their parents (e.g. block menus).
        assert!(!open_menu(&mut app, &editor));
    });
}
