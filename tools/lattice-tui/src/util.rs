//! Small shared text helpers.

/// Word-wrap plain text to `width` columns (char-count based). Preserves blank
/// lines and splits long tokens that exceed a line.
pub fn wrap_plain(text: &str, width: usize) -> Vec<String> {
    let width = width.max(8);
    let mut out = Vec::new();
    for raw_line in text.split('\n') {
        let line = raw_line.trim_end();
        if line.trim().is_empty() {
            out.push(String::new());
            continue;
        }
        let mut current = String::new();
        let mut cur_len = 0usize;
        for word in line.split_whitespace() {
            let wlen = word.chars().count();
            if cur_len == 0 {
                if wlen <= width {
                    current.push_str(word);
                    cur_len = wlen;
                } else {
                    let mut chunk = String::new();
                    for ch in word.chars() {
                        chunk.push(ch);
                        if chunk.chars().count() >= width {
                            out.push(std::mem::take(&mut chunk));
                        }
                    }
                    current = chunk;
                    cur_len = current.chars().count();
                }
            } else if cur_len + 1 + wlen <= width {
                current.push(' ');
                current.push_str(word);
                cur_len += 1 + wlen;
            } else {
                out.push(std::mem::take(&mut current));
                if wlen <= width {
                    current.push_str(word);
                    cur_len = wlen;
                } else {
                    let mut chunk = String::new();
                    for ch in word.chars() {
                        chunk.push(ch);
                        if chunk.chars().count() >= width {
                            out.push(std::mem::take(&mut chunk));
                        }
                    }
                    current = chunk;
                    cur_len = current.chars().count();
                }
            }
        }
        out.push(current);
    }
    out
}

/// Center a plain line in `width` columns.
pub fn center_plain(line: &str, width: usize) -> String {
    let len = line.chars().count();
    if len >= width {
        return line.to_string();
    }
    let pad = (width - len) / 2;
    format!("{}{}", " ".repeat(pad), line)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wraps_words() {
        let lines = wrap_plain("the quick brown fox jumps over the lazy dog", 16);
        assert!(lines.iter().all(|l| l.chars().count() <= 16));
        assert_eq!(
            lines.join(" "),
            "the quick brown fox jumps over the lazy dog"
        );
    }
}
