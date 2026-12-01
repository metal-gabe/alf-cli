//! Source picker modal rendering.
//!
//! Draws the source file picker overlay: a narrowing query line above the list of loaded source files.

use std::path::Path;

use ratatui::layout::{Constraint, Direction, Layout, Rect};
use ratatui::style::{Modifier, Style, Stylize};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, BorderType, Borders, Clear, List, ListItem, ListState, Paragraph};
use ratatui::Frame;

use super::components::render_scrollbar;
use crate::tui::app::App;
use crate::tui::themes::Theme;

/// Rows taken by the query line and the divider below it
const PICKER_HEADER_HEIGHT: u16 = 2;

/// Left column of the selected, unmarked row
const SELECTED_MARKER: &str = "▸ ";

/// Left column of a marked row; it takes precedence over the selected indicator
const MARKED_MARKER: &str = "x ";

/// Left column of an unmarked, unselected row
const BLANK_MARKER: &str = "  ";

/// Draw the source picker modal overlay (60% width, centered) and return the query line area for the cursor
pub fn draw_source_picker_modal(
   frame: &mut Frame,
   app: &App,
   theme: &Theme,
) -> Rect {
   let area = frame.area();
   let picker = app.source_picker();
   let rows = picker.matching_rows();
   let is_empty = rows.len() == 1;
   let list_height = rows.len() as u16 + u16::from(is_empty);

   let modal_width = (area.width as f32 * 0.60) as u16;
   let max_modal_height = (area.height as f32 * 0.70) as u16;
   let modal_height = (list_height + PICKER_HEADER_HEIGHT + 2).min(max_modal_height);

   let modal_area = Rect {
      x: (area.width.saturating_sub(modal_width)) / 2,
      y: (area.height.saturating_sub(modal_height)) / 2,
      width: modal_width,
      height: modal_height,
   };

   frame.render_widget(Clear, modal_area);

   let modal_block = Block::default()
      .borders(Borders::ALL)
      .border_type(BorderType::Double)
      .border_style(Style::default().fg(theme.foreground).bold())
      .title(Span::styled(" Source file (enter: apply · esc: cancel) ", Style::default().fg(theme.foreground).bold()))
      .style(Style::default().bg(theme.background))
      .padding(ratatui::widgets::Padding::horizontal(1));

   let inner_area = modal_block.inner(modal_area);
   frame.render_widget(modal_block, modal_area);

   let chunks = Layout::default()
      .direction(Direction::Vertical)
      .constraints([Constraint::Length(1), Constraint::Length(1), Constraint::Min(0)])
      .split(inner_area);

   let query_line = Line::from(vec![
      Span::styled("> ", Style::default().fg(theme.highlight).bold()),
      Span::styled(picker.query(), Style::default().fg(theme.foreground)),
   ]);
   frame.render_widget(Paragraph::new(query_line), chunks[0]);

   let divider = Line::from(Span::raw("─".repeat(inner_area.width as usize)));
   frame.render_widget(Paragraph::new(divider).style(Style::default().add_modifier(Modifier::DIM)), chunks[1]);

   let home_dir = crate::config::resolve_home_dir();
   let content_width = chunks[2].width.saturating_sub(3) as usize;

   let mut items: Vec<ListItem> = rows
      .iter()
      .enumerate()
      .map(|(index, row)| {
         let marker = if row.is_some_and(|(path, _)| picker.is_marked(path)) {
            Span::styled(MARKED_MARKER, Style::default().fg(theme.highlight).bold())
         } else if index == picker.selected_index() {
            Span::raw(SELECTED_MARKER)
         } else {
            Span::raw(BLANK_MARKER)
         };
         match row {
            None => ListItem::new(Line::from(vec![
               marker,
               Span::styled("* All files", Style::default().fg(theme.foreground)),
            ])),
            Some((path, count)) => {
               let count_text = format!("({})", count);
               let path_max_width = content_width.saturating_sub(count_text.len() + 1);
               let path_text = truncate_path_middle(&display_path(path, home_dir.as_deref()), path_max_width);
               let text_width = path_text.chars().count() + count_text.len();
               let padding_width = content_width.saturating_sub(text_width).max(1);
               ListItem::new(Line::from(vec![
                  marker,
                  Span::styled(path_text, Style::default().fg(theme.foreground)),
                  Span::raw(" ".repeat(padding_width)),
                  Span::styled(count_text, Style::default().add_modifier(Modifier::DIM)),
               ]))
            },
         }
      })
      .collect();

   if is_empty {
      items.push(ListItem::new(Line::from(vec![
         Span::raw(BLANK_MARKER),
         Span::styled("(No matching files)", Style::default().add_modifier(Modifier::DIM)),
      ])));
   }

   let total_lines = items.len();
   let visible_lines = chunks[2].height as usize;

   let list = List::new(items).highlight_style(Style::default().fg(theme.foreground).bg(theme.selection).bold());

   let mut list_state = ListState::default();
   list_state.select(Some(picker.selected_index()));

   frame.render_stateful_widget(list, chunks[2], &mut list_state);

   render_scrollbar(frame, chunks[2], total_lines, visible_lines, list_state.offset(), theme.highlight);

   chunks[0]
}

/// Display a source path with the home directory shortened to `~`
fn display_path(
   path: &Path,
   home_dir: Option<&Path>,
) -> String {
   match home_dir.and_then(|home_dir| path.strip_prefix(home_dir).ok()) {
      Some(rest) => format!("~/{}", rest.display()),
      None => path.display().to_string(),
   }
}

/// Fit a displayed path within `max_width` by replacing the middle of its directory part with `…`
///
/// The file name is always kept whole; when not even `…/` fits before it, only the file name is returned.
fn truncate_path_middle(
   path_text: &str,
   max_width: usize,
) -> String {
   if path_text.chars().count() <= max_width {
      return path_text.to_string();
   }
   let name_start = path_text.rfind(std::path::is_separator).map_or(0, |index| index + 1);
   let (dir_text, name_text) = path_text.split_at(name_start);
   let dir_budget = max_width.saturating_sub(name_text.chars().count());
   if dir_budget < 2 {
      return name_text.to_string();
   }
   let dir_chars: Vec<char> = dir_text.chars().collect();
   let head_width = (dir_budget - 1) / 2;
   let tail_width = dir_budget - 1 - head_width;
   let head: String = dir_chars[..head_width].iter().collect();
   let tail: String = dir_chars[dir_chars.len() - tail_width..].iter().collect();
   format!("{}…{}{}", head, tail, name_text)
}
