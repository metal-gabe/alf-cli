//! Source file picker modal state

use std::path::{Path, PathBuf};

use super::search::SearchState;

/// Source file picker state (visibility, narrowing query, selection)
#[derive(Debug, Clone, Default)]
pub struct SourcePickerState {
   /// Flag to show/hide the source picker modal
   is_visible: bool,
   /// Text that narrows the listed source files
   query: SearchState,
   /// Distinct source files with their entry counts, in first-seen order
   sources: Vec<(PathBuf, usize)>,
   /// Selected row within the matching rows (row 0 is "All files")
   selected_index: usize,
   /// Source files marked with Space for a multi-file filter
   marked: Vec<PathBuf>,
}

impl SourcePickerState {
   /// Create a new SourcePickerState
   pub fn new() -> Self {
      Self::default()
   }

   /// Get show source picker flag
   pub fn is_visible(&self) -> bool {
      self.is_visible
   }

   /// Get the narrowing query
   pub fn query(&self) -> &str {
      self.query.query()
   }

   /// Get the cursor position in the narrowing query
   pub fn cursor_position(&self) -> usize {
      self.query.cursor_position()
   }

   /// Get the selected row index
   pub fn selected_index(&self) -> usize {
      self.selected_index
   }

   /// Whether the source file is marked
   pub fn is_marked(
      &self,
      path: &Path,
   ) -> bool {
      self.marked.iter().any(|marked| marked == path)
   }

   /// Open the picker with a fresh query, selecting the first current source file or "All files"
   ///
   /// A multi-file filter comes back marked; a single-file filter is only selected.
   pub fn open(
      &mut self,
      sources: Vec<(PathBuf, usize)>,
      current: &[PathBuf],
   ) {
      self.sources = sources;
      self.query.clear();
      self.selected_index = current
         .first()
         .and_then(|current| self.sources.iter().position(|(path, _)| path == current))
         .map_or(0, |position| position + 1);
      self.marked = if current.len() > 1 { current.to_vec() } else { Vec::new() };
      self.is_visible = true;
   }

   /// Close the picker
   pub fn close(&mut self) {
      self.is_visible = false;
   }

   /// Rows matching the query: "All files" (`None`) first, then each source file whose path contains the query
   pub fn matching_rows(&self) -> Vec<Option<(&Path, usize)>> {
      let query = self.query.query().to_lowercase();
      let matching_sources = self
         .sources
         .iter()
         .filter(|(path, _)| path.to_string_lossy().to_lowercase().contains(&query))
         .map(|(path, count)| Some((path.as_path(), *count)));
      std::iter::once(None).chain(matching_sources).collect()
   }

   /// Source files to filter by: the marked files in list order, otherwise the selected row
   ///
   /// Returns `None` when nothing is marked and no row is selectable, and `Some` empty for "All files".
   pub fn chosen_sources(&self) -> Option<Vec<PathBuf>> {
      if !self.marked.is_empty() {
         return Some(self.sources.iter().map(|(path, _)| path).filter(|path| self.is_marked(path)).cloned().collect());
      }
      self
         .matching_rows()
         .get(self.selected_index)
         .map(|row| row.map(|(path, _)| path.to_path_buf()).into_iter().collect())
   }

   /// Toggle the mark on the selected source file, or clear every mark on "All files"
   pub fn toggle_mark(&mut self) {
      let selected_path = match self.matching_rows().get(self.selected_index) {
         Some(Some((path, _))) => path.to_path_buf(),
         Some(None) => {
            self.marked.clear();
            return;
         },
         None => return,
      };
      match self.marked.iter().position(|marked| marked == &selected_path) {
         Some(position) => {
            self.marked.remove(position);
         },
         None => self.marked.push(selected_path),
      }
   }

   /// Insert a character into the query
   pub fn insert_char(
      &mut self,
      c: char,
   ) {
      self.query.insert_char(c);
      self.sync_selection_to_query();
   }

   /// Delete the character before the cursor in the query
   pub fn delete_char(&mut self) {
      self.query.delete_char();
      self.sync_selection_to_query();
   }

   /// Clear the query
   pub fn clear_query(&mut self) {
      self.query.clear();
      self.sync_selection_to_query();
   }

   /// Move the selection up by one row
   pub fn move_up(&mut self) {
      self.selected_index = self.selected_index.saturating_sub(1);
   }

   /// Move the selection down by one row
   pub fn move_down(&mut self) {
      let last_index = self.matching_rows().len().saturating_sub(1);
      self.selected_index = (self.selected_index + 1).min(last_index);
   }

   /// Jump the selection to the first row
   pub fn move_top(&mut self) {
      self.selected_index = 0;
   }

   /// Jump the selection to the last row
   pub fn move_bottom(&mut self) {
      self.selected_index = self.matching_rows().len().saturating_sub(1);
   }

   /// Select the first matching source file while the query narrows the list, otherwise keep the selection within the rows
   fn sync_selection_to_query(&mut self) {
      let last_index = self.matching_rows().len().saturating_sub(1);
      self.selected_index = if self.query.is_empty() { self.selected_index.min(last_index) } else { last_index.min(1) };
   }
}
