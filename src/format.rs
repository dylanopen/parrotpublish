pub fn format_markdown(markdown: &str) -> String {
    expand_pmatrix_nested(markdown)
}

// Thanks to claude this time... (oh no! I'm becoming a vibe coder! Noooooooooooooo)
pub fn expand_pmatrix_nested(input: &str) -> String {
    let mut output = String::new();
    let mut remaining = input;

    while let Some(start_idx) = remaining.find(r"\pmatrix{") {
        // Push everything up to \pmatrix{
        output.push_str(&remaining[..start_idx]);

        // Advance past "\pmatrix{"
        let body_start = start_idx + r"\pmatrix{".len();
        let mut brace_count = 1;
        let mut body_end = body_start;

        // Find the matching closing brace
        for (idx, ch) in remaining[body_start..].char_indices() {
            if ch == '{' {
                brace_count += 1;
            } else if ch == '}' {
                brace_count -= 1;
            }

            if brace_count == 0 {
                body_end = body_start + idx;
                break;
            }
        }

        // Extract the inner content and wrap it
        let matrix_body = &remaining[body_start..body_end];
        output.push_str(&format!(r"\begin{{pmatrix}}{}\end{{pmatrix}}", matrix_body));

        // Move past the closing brace
        remaining = &remaining[body_end + 1..];
    }

    output.push_str(remaining);
    output
}
