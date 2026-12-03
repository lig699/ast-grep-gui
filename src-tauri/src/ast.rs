use ast_grep_core::{Doc, Node};
use ast_grep_language::{LanguageExt, SupportLang};
use serde::Serialize;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AstNodeDto {
    pub id: u32,
    pub kind: String,
    pub is_named: bool,
    pub text: Option<String>,
    /// UTF-16 character offsets [from, to] for direct CodeMirror 6 selection
    pub from: usize,
    pub to: usize,
    /// 0-based line numbers
    pub start_line: usize,
    pub end_line: usize,
    pub children: Vec<AstNodeDto>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ParseResponse {
    pub tree: AstNodeDto,
    pub node_count: u32,
    pub parse_time_ms: f64,
}

/// Convert UTF-8 byte offset (Tree-sitter) to UTF-16 offset (JS / CodeMirror 6)
fn byte_to_utf16(src: &str, byte_idx: usize) -> usize {
    src.get(..byte_idx)
        .map(|s| s.encode_utf16().count())
        .unwrap_or_else(|| src.encode_utf16().count())
}

fn build_dto<D: Doc>(
    node: Node<'_, D>,
    src: &str,
    next_id: &mut u32,
    include_unnamed: bool,
) -> AstNodeDto {
    let id = *next_id;
    *next_id += 1;

    let range = node.range();
    let from = byte_to_utf16(src, range.start);
    let to = byte_to_utf16(src, range.end);

    let start_line = node.start_pos().line();
    let end_line = node.end_pos().line();

    let children: Vec<AstNodeDto> = node
        .children()
        .filter(|child| include_unnamed || child.is_named())
        .map(|child| build_dto(child, src, next_id, include_unnamed))
        .collect();

    // Only populate text on leaf nodes to keep the JSON payload lightweight
    let text = if children.is_empty() {
        Some(node.text().to_string())
    } else {
        None
    };

    AstNodeDto {
        id,
        kind: node.kind().to_string(),
        is_named: node.is_named(),
        text,
        from,
        to,
        start_line,
        end_line,
        children,
    }
}

#[tauri::command]
pub fn parse_snippet(
    code: String,
    language: String,
    include_unnamed: bool,
) -> Result<ParseResponse, String> {
    let start = std::time::Instant::now();

    let lang: SupportLang = language
        .parse()
        .map_err(|_| format!("Unsupported language: {language}"))?;

    let grep = lang.ast_grep(&code);
    let root = grep.root();

    let mut count: u32 = 0;
    let tree = build_dto(root, &code, &mut count, include_unnamed);
    let parse_time_ms = start.elapsed().as_secs_f64() * 1000.0;

    Ok(ParseResponse {
        tree,
        node_count: count,
        parse_time_ms,
    })
}
