use super::Diagnostics;
use annotate_snippets::*;
use miette::SourceOffset;
use std::collections::{HashMap, HashSet};
use std::ops::Range;
use std::path::{Path, PathBuf};
use std::rc::Rc;

/// A context for reporting diagnostics
#[derive(Clone, Debug, Default)]
pub struct ReportCtx {
    files: HashMap<PathBuf, Rc<String>>,
    seen: HashSet<Diagnostics>,
}

/// Translates a 1-based line and 0-based character column into a byte offset.
fn compute_offset(src: &str, line: usize, col: usize) -> usize {
    SourceOffset::from_location(src, line, col + 1).offset()
}

fn expand_snippet_tabs(source: Rc<String>, range: Range<usize>) -> (Rc<String>, Range<usize>) {
    if !source.contains('\t') {
        return (source, range);
    }

    // annotate-snippets 0.11 displays tabs as four spaces but skips their
    // width when positioning underlines. Expand them before rendering.
    const TAB: &str = "    ";
    let adjusted = |offset| offset + (TAB.len() - 1) * source[..offset].matches('\t').count();
    (
        Rc::new(source.replace('\t', TAB)),
        adjusted(range.start)..adjusted(range.end),
    )
}

#[cfg(test)]
mod tests {
    use super::{compute_offset, expand_snippet_tabs};
    use std::rc::Rc;

    #[test]
    fn offsets_for_character_columns() {
        let src = "let é=1;\n\tlet 中=2;";
        assert_eq!(compute_offset(src, 1, 5), src.find('=').unwrap());
        assert_eq!(compute_offset(src, 2, 1), src.rfind("let").unwrap());
        assert_eq!(compute_offset(src, 2, 6), src.rfind('=').unwrap());
    }

    #[test]
    fn tab_expansion_preserves_the_annotated_text() {
        let src = Rc::new("\tlet é =\t1;\n\tlet 中 = 2;".to_string());
        let start = src.find('é').unwrap();
        let end = src.find('中').unwrap() + '中'.len_utf8();
        let (expanded, range) = expand_snippet_tabs(src, start..end);
        assert_eq!(&expanded[range], "é =    1;\n    let 中");
    }
}

impl ReportCtx {
    /// Read the contents of a file. The result is cached.
    fn file_contents<'a>(&'a mut self, path: PathBuf) -> Rc<String> {
        self.files
            .entry(path.clone())
            .or_insert_with(|| {
                let s =
                    std::fs::read_to_string(&path).expect(&format!("Unable to read file {path:?}"));
                Rc::new(s)
            })
            .clone()
    }

    /// Check if `diagnostic` have been seen already, and mark `diagnostic` as seen.
    pub fn seen_already(&mut self, diagnostic: Diagnostics) -> bool {
        !self.seen.insert(diagnostic)
    }
}

impl Diagnostics {
    /// Converts a `Diagnostics` to a `annotate_snippets::Message`,
    /// which can be accessed via `then`, a callback function.
    pub fn with_message<R, F: for<'a> FnMut(Message<'a>) -> R>(
        &self,
        report_ctx: &mut ReportCtx,
        working_dir: Option<&Path>,
        level: Level,
        mut then: F,
    ) -> R {
        let mut snippets_data = vec![];

        for span in &self.span {
            if let Some(path) = span.filename.to_path() {
                let source = {
                    let mut path = path.to_path_buf();
                    if let Some(working_dir) = working_dir
                        && path.is_relative()
                    {
                        path = working_dir.join(&path);
                    };
                    report_ctx.file_contents(path)
                };
                let start = compute_offset(&source, span.lo.line, span.lo.col);
                let end = compute_offset(&source, span.hi.line, span.hi.col);
                let origin = format!("{}", path.display());
                let (source, range) = expand_snippet_tabs(source, start..end);
                snippets_data.push((source, origin, range));
            };
        }

        let title = format!("[{}] {self}", self.kind.code());
        let message =
            level
                .title(&title)
                .snippets(snippets_data.iter().map(|(source, origin, range)| {
                    Snippet::source(source)
                        .line_start(1)
                        .origin(&origin)
                        .fold(true)
                        .annotation(level.span(range.clone()))
                }));

        then(message)
    }
}
