//! Right-click Cut / Copy / Paste / Select All menu for editable, non-terminal editors.
//!
//! The terminal input has its own context menu (built by `TerminalView`), so editors with
//! [`EditorOptions::terminal_clipboard_keys`](super::EditorOptions::terminal_clipboard_keys)
//! never open this one and keep propagating right-clicks to their parents. Read-only editors
//! don't open it either, so right-clicks on them still reach parent menus (e.g. block menus).

use pathfinder_geometry::vector::Vector2F;
use warpui::elements::{
    ChildAnchor, ChildView, OffsetPositioning, ParentAnchor, ParentElement, ParentOffsetBounds,
    Stack,
};
use warpui::{AppContext, Element, ViewContext, ViewHandle};

use super::{EditorAction, EditorView};
use crate::menu::{Event as MenuEvent, Menu, MenuItem, MenuItemFields};

/// State of an editor's clipboard context menu. The menu view is created on first use.
pub(super) struct ClipboardContextMenu {
    menu: ViewHandle<Menu<EditorAction>>,
    /// Where the open menu is anchored, relative to the editor element's origin.
    /// `None` while the menu is closed.
    position: Option<Vector2F>,
}

impl EditorView {
    /// Whether right-clicking this editor opens the clipboard context menu. Matches the
    /// platforms and editors that get standard clipboard keys.
    pub(super) fn clipboard_context_menu_enabled(&self, ctx: &AppContext) -> bool {
        cfg!(not(target_os = "macos")) && !self.terminal_clipboard_keys && self.can_edit(ctx)
    }

    pub(super) fn is_clipboard_context_menu_open(&self) -> bool {
        self.clipboard_context_menu
            .as_ref()
            .is_some_and(|state| state.position.is_some())
    }

    /// Items for the clipboard context menu, reflecting the editor's current selection.
    /// Cut and Copy are disabled without a selection and in password fields.
    pub(super) fn clipboard_context_menu_items(
        &self,
        ctx: &AppContext,
    ) -> Vec<MenuItem<EditorAction>> {
        let can_edit = self.can_edit(ctx);
        let can_copy = !self.is_password && !self.selected_text(ctx).is_empty();

        vec![
            MenuItemFields::new("Cut")
                .with_on_select_action(EditorAction::Cut)
                .with_disabled(!(can_copy && can_edit))
                .into_item(),
            MenuItemFields::new("Copy")
                .with_on_select_action(EditorAction::Copy)
                .with_disabled(!can_copy)
                .into_item(),
            MenuItemFields::new("Paste")
                .with_on_select_action(EditorAction::Paste)
                .with_disabled(!can_edit)
                .into_item(),
            MenuItem::Separator,
            MenuItemFields::new("Select All")
                .with_on_select_action(EditorAction::SelectAll)
                .into_item(),
        ]
    }

    /// Opens the clipboard context menu at `position` (relative to the editor element's
    /// origin), focusing the editor first like a left-click would.
    pub(super) fn open_clipboard_context_menu(
        &mut self,
        position: Vector2F,
        ctx: &mut ViewContext<Self>,
    ) {
        if !self.clipboard_context_menu_enabled(ctx) {
            return;
        }

        // Focus before building the items: `select_all_on_focus` editors change their
        // selection on focus, which decides whether Cut and Copy are enabled.
        ctx.focus_self();
        let items = self.clipboard_context_menu_items(ctx);

        let menu = match &self.clipboard_context_menu {
            Some(state) => state.menu.clone(),
            None => {
                let menu = ctx.add_typed_action_view(|_| {
                    Menu::new()
                        .prevent_interaction_with_other_elements()
                        .with_drop_shadow()
                });
                ctx.subscribe_to_view(&menu, |me, _, event, ctx| {
                    if let MenuEvent::Close { .. } = event {
                        me.close_clipboard_context_menu(ctx);
                    }
                });
                menu
            }
        };
        menu.update(ctx, |menu, ctx| menu.set_items(items, ctx));

        self.clipboard_context_menu = Some(ClipboardContextMenu {
            menu,
            position: Some(position),
        });
        ctx.notify();
    }

    pub(super) fn close_clipboard_context_menu(&mut self, ctx: &mut ViewContext<Self>) {
        if let Some(state) = &mut self.clipboard_context_menu
            && state.position.take().is_some()
        {
            ctx.notify();
        }
    }

    /// Overlays the open clipboard context menu on `editor`, which must be laid out at the
    /// editor element's origin. Returns `editor` unchanged while the menu is closed.
    pub(super) fn render_clipboard_context_menu(
        &self,
        editor: Box<dyn Element>,
    ) -> Box<dyn Element> {
        let Some(ClipboardContextMenu {
            menu,
            position: Some(position),
        }) = &self.clipboard_context_menu
        else {
            return editor;
        };

        let mut stack = Stack::new().with_child(editor);
        stack.add_positioned_overlay_child(
            ChildView::new(menu).finish(),
            OffsetPositioning::offset_from_parent(
                *position,
                ParentOffsetBounds::WindowByPosition,
                ParentAnchor::TopLeft,
                ChildAnchor::TopLeft,
            ),
        );
        stack.finish()
    }
}
