//! Rendered markdown preview with styled text output.

use std::fs;
use std::path::Path;

use pulldown_cmark::{Event, HeadingLevel, Options, Parser, Tag, TagEnd};

use super::{PreviewContent, PreviewLine, PreviewProvider, StyledSpan};

/// Markdown rendered preview provider.
#[derive(Debug, Default)]
pub struct MarkdownPreview;

/// Header colors by level (RGB).
const HEADER_COLORS: [(u8, u8, u8); 6] = [
    (129, 162, 190), // H1 — light blue
    (160, 190, 140), // H2 — green
    (235, 203, 139), // H3 — yellow
    (208, 135, 112), // H4 — orange
    (180, 142, 173), // H5 — purple
    (191, 97, 106),  // H6 — red
];

/// Color for inline code.
const CODE_COLOR: (u8, u8, u8) = (235, 203, 139);

/// Color for links.
const LINK_COLOR: (u8, u8, u8) = (129, 162, 190);

/// Color for blockquote bar.
const QUOTE_COLOR: (u8, u8, u8) = (100, 100, 100);

impl PreviewProvider for MarkdownPreview {
    fn name(&self) -> &str {
        "markdown"
    }

    fn can_preview(&self, path: &Path) -> bool {
        path.extension()
            .and_then(|e| e.to_str())
            .is_some_and(|ext| matches!(ext.to_lowercase().as_str(), "md" | "markdown" | "mkd"))
    }

    fn load_preview(&self, path: &Path) -> anyhow::Result<PreviewContent> {
        let source = fs::read_to_string(path)?;

        let options = Options::ENABLE_STRIKETHROUGH
            | Options::ENABLE_TABLES
            | Options::ENABLE_TASKLISTS;
        let parser = Parser::new_ext(&source, options);

        let mut lines: Vec<PreviewLine> = Vec::new();
        let mut current_spans: Vec<StyledSpan> = Vec::new();
        let mut line_num: usize = 0;

        // Style state
        let mut in_heading: Option<usize> = None; // heading level (0-indexed)
        let mut bold = false;
        let mut italic = false;
        let mut in_link = false;
        let mut link_url: Option<String> = None;
        let mut in_blockquote = false;
        let mut list_depth: usize = 0;
        let mut ordered_list_index: Option<u64> = None;
        let mut in_code_block = false;

        let flush_line =
            |spans: &mut Vec<StyledSpan>, lines: &mut Vec<PreviewLine>, line_num: &mut usize| {
                *line_num += 1;
                if spans.is_empty() {
                    lines.push(PreviewLine::plain(*line_num, ""));
                } else {
                    lines.push(PreviewLine::styled(*line_num, std::mem::take(spans)));
                }
            };

        for event in parser {
            match event {
                Event::Start(tag) => match tag {
                    Tag::Heading { level, .. } => {
                        let lvl = match level {
                            HeadingLevel::H1 => 0,
                            HeadingLevel::H2 => 1,
                            HeadingLevel::H3 => 2,
                            HeadingLevel::H4 => 3,
                            HeadingLevel::H5 => 4,
                            HeadingLevel::H6 => 5,
                        };
                        in_heading = Some(lvl);
                        // Add heading prefix
                        let prefix = "#".repeat(lvl + 1) + " ";
                        let (r, g, b) = HEADER_COLORS[lvl];
                        current_spans.push(StyledSpan::colored(prefix, r, g, b).with_bold());
                    }
                    Tag::Strong => bold = true,
                    Tag::Emphasis => italic = true,
                    Tag::Link { dest_url, .. } => {
                        in_link = true;
                        link_url = Some(dest_url.to_string());
                    }
                    Tag::BlockQuote(_) => {
                        in_blockquote = true;
                    }
                    Tag::List(start) => {
                        list_depth += 1;
                        ordered_list_index = start;
                    }
                    Tag::Item => {
                        let indent = "  ".repeat(list_depth.saturating_sub(1));
                        let bullet = if let Some(ref mut idx) = ordered_list_index {
                            let s = format!("{}{}. ", indent, idx);
                            *idx += 1;
                            s
                        } else {
                            format!("{}\u{2022} ", indent) // bullet •
                        };
                        if in_blockquote {
                            let (r, g, b) = QUOTE_COLOR;
                            current_spans
                                .push(StyledSpan::colored("\u{2502} ", r, g, b));
                        }
                        current_spans.push(StyledSpan::dim(bullet));
                    }
                    Tag::CodeBlock(_) => {
                        in_code_block = true;
                        // Add a blank separator line
                        flush_line(&mut current_spans, &mut lines, &mut line_num);
                    }
                    Tag::Paragraph => {
                        if in_blockquote {
                            let (r, g, b) = QUOTE_COLOR;
                            current_spans
                                .push(StyledSpan::colored("\u{2502} ", r, g, b));
                        }
                    }
                    _ => {}
                },

                Event::End(tag_end) => match tag_end {
                    TagEnd::Heading(_) => {
                        in_heading = None;
                        flush_line(&mut current_spans, &mut lines, &mut line_num);
                        // Add blank line after heading
                        flush_line(&mut current_spans, &mut lines, &mut line_num);
                    }
                    TagEnd::Strong => bold = false,
                    TagEnd::Emphasis => italic = false,
                    TagEnd::Link => {
                        // Append the URL after the link text
                        if let Some(url) = link_url.take() {
                            let (r, g, b) = LINK_COLOR;
                            current_spans.push(StyledSpan::colored(
                                format!(" ({})", url),
                                r,
                                g,
                                b,
                            ));
                        }
                        in_link = false;
                    }
                    TagEnd::BlockQuote(_) => {
                        in_blockquote = false;
                        flush_line(&mut current_spans, &mut lines, &mut line_num);
                    }
                    TagEnd::List(_) => {
                        list_depth = list_depth.saturating_sub(1);
                        if list_depth == 0 {
                            ordered_list_index = None;
                        }
                        flush_line(&mut current_spans, &mut lines, &mut line_num);
                    }
                    TagEnd::Item => {
                        flush_line(&mut current_spans, &mut lines, &mut line_num);
                    }
                    TagEnd::Paragraph => {
                        flush_line(&mut current_spans, &mut lines, &mut line_num);
                        // Blank line after paragraph
                        flush_line(&mut current_spans, &mut lines, &mut line_num);
                    }
                    TagEnd::CodeBlock => {
                        in_code_block = false;
                        flush_line(&mut current_spans, &mut lines, &mut line_num);
                    }
                    _ => {}
                },

                Event::Text(text) => {
                    // Split text on newlines so each line becomes a separate PreviewLine
                    let parts: Vec<&str> = text.split('\n').collect();
                    for (pi, part) in parts.iter().enumerate() {
                        if pi > 0 {
                            flush_line(&mut current_spans, &mut lines, &mut line_num);
                            // Re-add blockquote prefix for continuation lines
                            if in_blockquote && !in_code_block {
                                let (r, g, b) = QUOTE_COLOR;
                                current_spans.push(StyledSpan::colored(
                                    "\u{2502} ",
                                    r,
                                    g,
                                    b,
                                ));
                            }
                            if in_code_block {
                                current_spans.push(StyledSpan::dim("    "));
                            }
                        }

                        if part.is_empty() {
                            continue;
                        }

                        let mut span = if let Some(lvl) = in_heading {
                            let (r, g, b) = HEADER_COLORS[lvl];
                            StyledSpan::colored(*part, r, g, b).with_bold()
                        } else if in_code_block {
                            let (r, g, b) = CODE_COLOR;
                            if current_spans.is_empty() {
                                current_spans.push(StyledSpan::dim("    "));
                            }
                            StyledSpan::colored(*part, r, g, b)
                        } else if in_link {
                            let (r, g, b) = LINK_COLOR;
                            StyledSpan::colored(*part, r, g, b).with_underline()
                        } else {
                            StyledSpan::plain(*part)
                        };

                        if bold {
                            span = span.with_bold();
                        }
                        if italic {
                            span = span.with_italic();
                        }

                        current_spans.push(span);
                    }
                }

                Event::Code(code) => {
                    let (r, g, b) = CODE_COLOR;
                    current_spans.push(StyledSpan::colored(
                        format!("`{}`", code),
                        r,
                        g,
                        b,
                    ));
                }

                Event::SoftBreak => {
                    current_spans.push(StyledSpan::plain(" "));
                }

                Event::HardBreak => {
                    flush_line(&mut current_spans, &mut lines, &mut line_num);
                }

                Event::Rule => {
                    flush_line(&mut current_spans, &mut lines, &mut line_num);
                    current_spans.push(StyledSpan::dim(
                        "\u{2500}".repeat(40),
                    ));
                    flush_line(&mut current_spans, &mut lines, &mut line_num);
                }

                Event::TaskListMarker(checked) => {
                    let marker = if checked { "[\u{2713}] " } else { "[ ] " };
                    current_spans.push(StyledSpan::plain(marker));
                }

                _ => {}
            }
        }

        // Flush any remaining content
        if !current_spans.is_empty() {
            flush_line(&mut current_spans, &mut lines, &mut line_num);
        }

        Ok(PreviewContent::StyledText(lines))
    }
}
