//! Regression tests for standard clipboard keys in non-terminal editors on Linux and Windows.
//!
//! Before this fix, Ctrl+C in any `EditorView` (settings forms, modals, ...) cleared the buffer
//! and Ctrl+V was not bound at all, so form fields could neither copy nor paste with the
//! standard keys. These tests dispatch real keystrokes through the keymap, so they cover the
//! binding precedence (editable `editor_view:clear_buffer` vs. the fixed copy/paste bindings),
//! not just the action handlers.

use warpui::clipboard::ClipboardContent;
use warpui::keymap::Keystroke;
use warpui::platform::WindowStyle;
use warpui::{App, ViewHandle, WindowId};

use super::tests::initialize_app;
use super::*;

const FORM_TEXT: &str = "hello world";
const CLIPBOARD_TEXT: &str = "from clipboard";

/// Registers the editor bindings the way the app does on Linux/Windows: custom triggers
/// (e.g. `CustomAction::ClearEditor` -> `ctrl-c`) are converted to keystrokes first.
fn initialize_bindings(app: &mut App) {
    app.update(|ctx| {
        ctx.convert_custom_triggers_to_keystroke_triggers(
            crate::util::bindings::custom_tag_to_keystroke,
        );
        super::init(ctx);
    });
}

fn add_editor(app: &mut App, options: EditorOptions) -> (WindowId, ViewHandle<EditorView>) {
    app.add_window(WindowStyle::NotStealFocus, |ctx| {
        EditorView::new_with_base_text(FORM_TEXT, options, ctx)
    })
}

fn terminal_editor_options() -> EditorOptions {
    EditorOptions {
        terminal_clipboard_keys: true,
        ..Default::default()
    }
}

/// Dispatches `keystroke` to `editor` through the keymap. Returns whether a binding handled it.
fn press(app: &App, window_id: WindowId, editor: &ViewHandle<EditorView>, keystroke: &str) -> bool {
    app.dispatch_keystroke(
        window_id,
        &[editor.id()],
        &Keystroke::parse(keystroke).expect("valid keystroke"),
        false,
    )
    .expect("keystroke dispatch should succeed")
}

fn buffer_text(app: &App, editor: &ViewHandle<EditorView>) -> String {
    editor.read(app, |editor, ctx| editor.buffer_text(ctx))
}

fn clipboard_text(app: &mut App) -> String {
    app.update(|ctx| ctx.clipboard().read().plain_text)
}

fn write_clipboard(app: &mut App, text: &str) {
    app.update(|ctx| {
        ctx.clipboard()
            .write(ClipboardContent::plain_text(text.to_owned()))
    });
}

#[test]
fn ctrl_c_in_form_editor_copies_selection_and_keeps_buffer() {
    App::test((), |mut app| async move {
        initialize_app(&mut app);
        initialize_bindings(&mut app);
        write_clipboard(&mut app, "stale");

        let (window_id, editor) = add_editor(&mut app, Default::default());
        editor.update(&mut app, |editor, ctx| editor.select_all(ctx));

        assert!(press(&app, window_id, &editor, "ctrl-c"));

        assert_eq!(buffer_text(&app, &editor), FORM_TEXT);
        assert_eq!(clipboard_text(&mut app), FORM_TEXT);
    });
}

#[test]
fn ctrl_c_in_form_editor_without_selection_keeps_buffer() {
    App::test((), |mut app| async move {
        initialize_app(&mut app);
        initialize_bindings(&mut app);
        write_clipboard(&mut app, "untouched");

        let (window_id, editor) = add_editor(&mut app, Default::default());

        press(&app, window_id, &editor, "ctrl-c");

        // Before the fix, Ctrl+C cleared the field; settings pages that save on blur then
        // persisted the empty value.
        assert_eq!(buffer_text(&app, &editor), FORM_TEXT);
        assert_eq!(clipboard_text(&mut app), "untouched");
    });
}

#[test]
fn ctrl_v_in_form_editor_pastes() {
    App::test((), |mut app| async move {
        initialize_app(&mut app);
        initialize_bindings(&mut app);
        write_clipboard(&mut app, CLIPBOARD_TEXT);

        let (window_id, editor) = add_editor(&mut app, Default::default());
        editor.update(&mut app, |editor, ctx| editor.select_all(ctx));

        assert!(press(&app, window_id, &editor, "ctrl-v"));

        assert_eq!(buffer_text(&app, &editor), CLIPBOARD_TEXT);
    });
}

#[test]
fn ctrl_shift_v_in_form_editor_still_pastes() {
    App::test((), |mut app| async move {
        initialize_app(&mut app);
        initialize_bindings(&mut app);
        write_clipboard(&mut app, CLIPBOARD_TEXT);

        let (window_id, editor) = add_editor(&mut app, Default::default());
        editor.update(&mut app, |editor, ctx| editor.select_all(ctx));

        assert!(press(&app, window_id, &editor, "ctrl-shift-V"));

        assert_eq!(buffer_text(&app, &editor), CLIPBOARD_TEXT);
    });
}

#[test]
fn ctrl_c_in_terminal_editor_still_clears_buffer() {
    App::test((), |mut app| async move {
        initialize_app(&mut app);
        initialize_bindings(&mut app);
        write_clipboard(&mut app, "untouched");

        let (window_id, editor) = add_editor(&mut app, terminal_editor_options());
        editor.update(&mut app, |editor, ctx| editor.select_all(ctx));

        assert!(press(&app, window_id, &editor, "ctrl-c"));

        assert_eq!(buffer_text(&app, &editor), "");
        assert_eq!(clipboard_text(&mut app), "untouched");
    });
}

#[test]
fn ctrl_v_in_terminal_editor_does_not_paste() {
    App::test((), |mut app| async move {
        initialize_app(&mut app);
        initialize_bindings(&mut app);
        write_clipboard(&mut app, CLIPBOARD_TEXT);

        let (window_id, editor) = add_editor(&mut app, terminal_editor_options());
        editor.update(&mut app, |editor, ctx| editor.select_all(ctx));

        assert!(!press(&app, window_id, &editor, "ctrl-v"));

        assert_eq!(buffer_text(&app, &editor), FORM_TEXT);
    });
}

#[test]
fn ctrl_c_in_vim_mode_form_editor_does_not_copy() {
    App::test((), |mut app| async move {
        // `initialize_app` turns the vim mode setting on.
        initialize_app(&mut app);
        initialize_bindings(&mut app);
        write_clipboard(&mut app, "untouched");

        let options = EditorOptions {
            supports_vim_mode: true,
            ..Default::default()
        };
        let (window_id, editor) = add_editor(&mut app, options);
        editor.update(&mut app, |editor, ctx| editor.select_all(ctx));

        // Vim-mode editors keep their own Ctrl+C handling (clear / interrupt), so the copy
        // binding must not match.
        press(&app, window_id, &editor, "ctrl-c");

        assert_eq!(clipboard_text(&mut app), "untouched");
    });
}
