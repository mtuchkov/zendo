//! A file of code in the colors of a theme: the rows of the layout, which reads no theme
//! (MODEL-7), styled.
use super::inked;
use crate::core::shared::theme::Theme;
use crate::text::markdown::Rendered;

/// The rows of a file in the colors of the theme `t`: each line wrapped at `width`, in the colors
/// of its language. `rows` has the first row of each line, and `starts` the line and the char
/// where each row starts.
pub fn render(lines: &[String], lang: &str, width: usize, t: &Theme) -> Rendered {
    inked(lines, lang, width).themed(t)
}
