//! Source picker modal keybinds (narrowing query and row selection).

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

use crate::tui::app::App;

/// Handle key events while the source picker modal is open
pub fn handle_source_picker_mode(
   app: &mut App,
   key: KeyEvent,
) {
   match key.code {
      KeyCode::Esc => app.close_source_picker(),
      KeyCode::Enter => app.apply_source_picker(),

      KeyCode::Char('j') | KeyCode::Char('n') if key.modifiers.contains(KeyModifiers::CONTROL) => {
         app.source_picker_move_down()
      },
      KeyCode::Char('k') | KeyCode::Char('p') if key.modifiers.contains(KeyModifiers::CONTROL) => {
         app.source_picker_move_up()
      },
      KeyCode::Char('u') if key.modifiers.contains(KeyModifiers::CONTROL) => app.source_picker_clear_query(),
      KeyCode::Down => app.source_picker_move_down(),
      KeyCode::Up => app.source_picker_move_up(),
      KeyCode::Home => app.source_picker_move_top(),
      KeyCode::End => app.source_picker_move_bottom(),

      KeyCode::Char(' ') => app.source_picker_toggle_mark(),
      KeyCode::Char(c) if !key.modifiers.intersects(KeyModifiers::CONTROL | KeyModifiers::ALT) => {
         app.source_picker_insert_char(c)
      },
      KeyCode::Backspace => app.source_picker_delete_char(),

      _ => {},
   }
}
