//! Lightweight TeX-subset → Unicode renderer for terminal output. No browser,
//! no MathJax, no dependencies. Handles the subset used by the bundled exam
//! papers: fractions, roots, matrices/cases, powers, subscripts, Greek letters,
//! relations, operators and common functions.

pub fn render(input: &str) -> String {
    let mut p = Parser::new(input);
    let out = p.parse_until(None);
    cleanup(&out)
}

fn cleanup(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut last_space = false;
    for ch in s.chars() {
        if ch == '$' {
            continue;
        }
        if ch.is_whitespace() {
            if !last_space && !out.is_empty() {
                out.push(' ');
                last_space = true;
            }
        } else {
            out.push(ch);
            last_space = false;
        }
    }
    while out.ends_with(' ') {
        out.pop();
    }
    let mut out = out.replace(" - ", " − ");
    for (from, to) in [
        ("⌊ ", "⌊"),
        (" ⌋", "⌋"),
        ("⌈ ", "⌈"),
        (" ⌉", "⌉"),
        ("( ", "("),
        (" )", ")"),
        ("[ ", "["),
        (" ]", "]"),
        ("→ ", "→"),
        (" →", "→"),
        ("← ", "←"),
        (" ←", "←"),
    ] {
        while out.contains(from) {
            out = out.replace(from, to);
        }
    }
    out
}

struct Parser {
    chars: Vec<char>,
    pos: usize,
}

impl Parser {
    fn new(s: &str) -> Self {
        Parser {
            chars: s.chars().collect(),
            pos: 0,
        }
    }

    fn peek(&self) -> Option<char> {
        self.chars.get(self.pos).copied()
    }

    fn skip_ws(&mut self) {
        while matches!(self.peek(), Some(c) if c.is_whitespace()) {
            self.pos += 1;
        }
    }

    fn parse_until(&mut self, stop: Option<char>) -> String {
        let mut out = String::new();
        while let Some(c) = self.peek() {
            if Some(c) == stop {
                self.pos += 1;
                break;
            }
            out.push_str(&self.parse_token());
        }
        out
    }

    fn parse_arg(&mut self) -> String {
        self.skip_ws();
        match self.peek() {
            Some('{') => {
                self.pos += 1;
                self.parse_until(Some('}'))
            }
            Some(_) => self.parse_token(),
            None => String::new(),
        }
    }

    fn read_raw_group(&mut self) -> String {
        self.skip_ws();
        if self.peek() != Some('{') {
            return String::new();
        }
        self.pos += 1;
        let mut depth = 1usize;
        let mut out = String::new();
        while let Some(c) = self.peek() {
            self.pos += 1;
            match c {
                '{' => {
                    depth += 1;
                    out.push(c);
                }
                '}' => {
                    depth -= 1;
                    if depth == 0 {
                        break;
                    }
                    out.push(c);
                }
                _ => out.push(c),
            }
        }
        out
    }

    fn read_command_name(&mut self) -> String {
        // assumes the backslash has already been consumed
        match self.peek() {
            Some(c) if c.is_ascii_alphabetic() => {
                let mut name = String::new();
                while let Some(ch) = self.peek() {
                    if ch.is_ascii_alphabetic() {
                        name.push(ch);
                        self.pos += 1;
                    } else {
                        break;
                    }
                }
                name
            }
            Some(c) => {
                self.pos += 1;
                c.to_string()
            }
            None => String::new(),
        }
    }

    fn parse_token(&mut self) -> String {
        let Some(c) = self.peek() else {
            return String::new();
        };
        match c {
            '\\' => {
                self.pos += 1;
                self.parse_command()
            }
            '^' => {
                self.pos += 1;
                let arg = self.parse_arg();
                to_superscript(&arg)
            }
            '_' => {
                self.pos += 1;
                let arg = self.parse_arg();
                to_subscript(&arg)
            }
            '{' => {
                self.pos += 1;
                self.parse_until(Some('}'))
            }
            '}' => {
                self.pos += 1;
                String::new()
            }
            '&' => {
                self.pos += 1;
                " ".to_string()
            }
            '~' => {
                self.pos += 1;
                " ".to_string()
            }
            _ => {
                self.pos += 1;
                c.to_string()
            }
        }
    }

    fn parse_command(&mut self) -> String {
        let name = self.read_command_name();
        match name.as_str() {
            "frac" | "dfrac" | "tfrac" => {
                let num = self.parse_arg();
                let den = self.parse_arg();
                fraction(&num, &den)
            }
            "binom" | "dbinom" | "tbinom" => {
                let n = self.parse_arg();
                let k = self.parse_arg();
                format!("C({}, {})", n.trim(), k.trim())
            }
            "sqrt" => {
                self.skip_ws();
                let mut index = String::new();
                if self.peek() == Some('[') {
                    self.pos += 1;
                    let mut idx = String::new();
                    while let Some(ch) = self.peek() {
                        self.pos += 1;
                        if ch == ']' {
                            break;
                        }
                        idx.push(ch);
                    }
                    index = cleanup(&idx);
                }
                let arg = self.parse_arg();
                let body = parenthesis_if_needed(&arg);
                if index.is_empty() {
                    format!("√{body}")
                } else {
                    format!("{}{body}", to_superscript(&index))
                }
            }
            "text" | "textrm" | "textbf" | "textit" | "mbox" => self.read_raw_group(),
            "operatorname" | "mathrm" | "mathbf" | "mathit" | "mathsf" => {
                let raw = self.read_raw_group();
                cleanup(&raw)
            }
            "mathbb" | "mathcal" | "mathfrak" => {
                let raw = self.read_raw_group();
                raw.chars()
                    .map(|c| match c {
                        'R' => 'ℝ',
                        'C' => 'ℂ',
                        'H' => 'ℍ',
                        'O' => '𝕆',
                        'Z' => 'ℤ',
                        'N' => 'ℕ',
                        'Q' => 'ℚ',
                        'P' => 'ℙ',
                        _ => c,
                    })
                    .collect()
            }
            "begin" => {
                let env = self.read_raw_group();
                let mut body = String::new();
                let mut depth = 1usize;
                while self.pos < self.chars.len() {
                    if self.chars[self.pos] == '\\' {
                        let save = self.pos;
                        self.pos += 1;
                        let cmd = self.read_command_name();
                        if cmd == "begin" {
                            depth += 1;
                            body.push('\\');
                            body.push_str("begin");
                            let g = self.read_raw_group();
                            body.push('{');
                            body.push_str(&g);
                            body.push('}');
                            continue;
                        }
                        if cmd == "end" {
                            depth -= 1;
                            let end_env = self.read_raw_group();
                            if depth == 0 {
                                let _ = end_env;
                                break;
                            }
                            body.push('\\');
                            body.push_str("end{");
                            body.push_str(&end_env);
                            body.push('}');
                            continue;
                        }
                        self.pos = save;
                    }
                    body.push(self.chars[self.pos]);
                    self.pos += 1;
                }
                render_matrix(&env, &body)
            }
            "end" => {
                let _ = self.read_raw_group();
                String::new()
            }
            "left" | "right" | "bigl" | "bigr" | "Bigl" | "Bigr" | "big" | "Big" | "bigg"
            | "Bigg" => {
                // The delimiter that follows is parsed as a normal token.
                String::new()
            }
            "pmod" => {
                let arg = self.parse_arg();
                format!(" (mod {})", arg.trim())
            }
            "pod" => {
                let arg = self.parse_arg();
                format!(" ({})", arg.trim())
            }
            "bmod" | "mod" => " mod ".to_string(),
            "not" => {
                self.skip_ws();
                if self.peek() == Some('\\') {
                    self.pos += 1;
                    let next = self.read_command_name();
                    match next.as_str() {
                        "mid" => "∤".to_string(),
                        "in" => "∉".to_string(),
                        "equiv" => "≢".to_string(),
                        "subset" | "subseteq" => "⊄".to_string(),
                        "parallel" => "∦".to_string(),
                        _ => format!("¬{}", self.parse_command_named(&next)),
                    }
                } else {
                    match self.peek() {
                        Some('=') => {
                            self.pos += 1;
                            "≠".to_string()
                        }
                        Some('<') => {
                            self.pos += 1;
                            "≮".to_string()
                        }
                        Some('>') => {
                            self.pos += 1;
                            "≯".to_string()
                        }
                        _ => "¬".to_string(),
                    }
                }
            }
            "quad" | "qquad" | "enspace" | "thinspace" | "space" => " ".to_string(),
            "," | ";" | ":" | "!" | " " => {
                if name == "!" {
                    String::new()
                } else {
                    " ".to_string()
                }
            }
            "\\" => "\n".to_string(),
            "{" | "}" | "%" | "&" | "_" | "$" | "#" => name,
            "circ" => "°".to_string(),
            "degree" => "°".to_string(),
            "to" | "rightarrow" => "→".to_string(),
            "leftarrow" | "gets" => "←".to_string(),
            "leftrightarrow" => "↔".to_string(),
            "Longleftrightarrow" | "longleftrightarrow" => "<->".to_string(),
            "Rightarrow" | "implies" => "⇒".to_string(),
            "Leftarrow" => "⇐".to_string(),
            "Leftrightarrow" | "iff" => "⇔".to_string(),
            "mapsto" => "↦".to_string(),
            "uparrow" => "↑".to_string(),
            "downarrow" => "↓".to_string(),
            "cdot" => "·".to_string(),
            "times" => "×".to_string(),
            "div" => "÷".to_string(),
            "pm" => "±".to_string(),
            "mp" => "∓".to_string(),
            "ast" => "∗".to_string(),
            "star" => "⋆".to_string(),
            "le" | "leq" | "leqslant" => "≤".to_string(),
            "ge" | "geq" | "geqslant" => "≥".to_string(),
            "ne" | "neq" => "≠".to_string(),
            "equiv" => "≡".to_string(),
            "approx" => "≈".to_string(),
            "sim" => "∼".to_string(),
            "cong" => "≅".to_string(),
            "propto" => "∝".to_string(),
            "ll" => "≪".to_string(),
            "gg" => "≫".to_string(),
            "in" => "∈".to_string(),
            "notin" => "∉".to_string(),
            "ni" => "∋".to_string(),
            "subset" => "⊂".to_string(),
            "subseteq" => "⊆".to_string(),
            "supset" => "⊃".to_string(),
            "supseteq" => "⊇".to_string(),
            "cup" => "∪".to_string(),
            "cap" => "∩".to_string(),
            "emptyset" | "varnothing" => "∅".to_string(),
            "setminus" => "∖".to_string(),
            "mid" => " | ".to_string(),
            "nmid" => "∤".to_string(),
            "parallel" => "∥".to_string(),
            "perp" => "⊥".to_string(),
            "forall" => "∀".to_string(),
            "exists" => "∃".to_string(),
            "neg" | "lnot" => "¬".to_string(),
            "land" | "wedge" => "∧".to_string(),
            "lor" | "vee" => "∨".to_string(),
            "oplus" => "⊕".to_string(),
            "otimes" => "⊗".to_string(),
            "infty" => "∞".to_string(),
            "partial" => "∂".to_string(),
            "nabla" => "∇".to_string(),
            "sum" => "∑".to_string(),
            "prod" => "∏".to_string(),
            "int" => "∫".to_string(),
            "oint" => "∮".to_string(),
            "ldots" | "dots" | "dotsc" => "…".to_string(),
            "cdots" => "⋯".to_string(),
            "vdots" => "⋮".to_string(),
            "ddots" => "⋱".to_string(),
            "lfloor" => "⌊".to_string(),
            "rfloor" => "⌋".to_string(),
            "lceil" => "⌈".to_string(),
            "rceil" => "⌉".to_string(),
            "langle" => "⟨".to_string(),
            "rangle" => "⟩".to_string(),
            "vert" | "lvert" | "rvert" => "|".to_string(),
            "Vert" | "lVert" | "rVert" => "‖".to_string(),
            "angle" => "∠".to_string(),
            "triangle" => "△".to_string(),
            "square" => "□".to_string(),
            "bullet" => "•".to_string(),
            "prime" => "′".to_string(),
            "alpha" => "α".to_string(),
            "beta" => "β".to_string(),
            "gamma" => "γ".to_string(),
            "delta" => "δ".to_string(),
            "Delta" => "Δ".to_string(),
            "epsilon" | "varepsilon" => "ε".to_string(),
            "zeta" => "ζ".to_string(),
            "eta" => "η".to_string(),
            "theta" | "vartheta" => "θ".to_string(),
            "Theta" => "Θ".to_string(),
            "iota" => "ι".to_string(),
            "kappa" => "κ".to_string(),
            "lambda" | "Lambda" => "λ".to_string(),
            "mu" => "μ".to_string(),
            "nu" => "ν".to_string(),
            "xi" => "ξ".to_string(),
            "pi" => "π".to_string(),
            "Pi" => "Π".to_string(),
            "rho" | "varrho" => "ρ".to_string(),
            "sigma" | "Sigma" => "Σ".to_string(),
            "tau" => "τ".to_string(),
            "upsilon" => "υ".to_string(),
            "phi" | "varphi" => "φ".to_string(),
            "Phi" => "Φ".to_string(),
            "chi" => "χ".to_string(),
            "psi" => "ψ".to_string(),
            "omega" => "ω".to_string(),
            "Omega" => "Ω".to_string(),
            "sin" | "cos" | "tan" | "cot" | "sec" | "csc" | "arcsin" | "arccos" | "arctan"
            | "sinh" | "cosh" | "tanh" | "log" | "ln" | "exp" | "det" | "gcd" | "lcm" | "lim"
            | "max" | "min" | "sup" | "inf" | "arg" | "deg" | "dim" | "ker" | "rank" | "tr" => name,
            "hat" | "bar" | "overline" | "underline" | "vec" | "tilde" | "dot" | "ddot"
            | "widehat" => {
                let arg = self.parse_arg();
                match name.as_str() {
                    "vec" => format!("{arg}⃗"),
                    "hat" | "widehat" => format!("{arg}̂"),
                    "tilde" => format!("{arg}̃"),
                    "dot" => format!("{arg}̇"),
                    "ddot" => format!("{arg}̈"),
                    "bar" | "overline" => format!("{arg}̄"),
                    _ => arg,
                }
            }
            "displaystyle" | "textstyle" | "scriptstyle" | "limits" | "nolimits" => String::new(),
            "label" => {
                let _ = self.read_raw_group();
                String::new()
            }
            _ => {
                if name.is_empty() {
                    String::new()
                } else if name.chars().all(|c| c.is_ascii_alphabetic()) {
                    // Unknown command: drop the backslash and keep readable text.
                    name
                } else {
                    name
                }
            }
        }
    }

    /// Re-run a command name that was already consumed (used after `\not`).
    fn parse_command_named(&mut self, name: &str) -> String {
        // Temporarily push the name back is awkward; use a tiny direct map.
        match name {
            "le" | "leq" => "≤".into(),
            "ge" | "geq" => "≥".into(),
            "ne" | "neq" => "≠".into(),
            "to" | "rightarrow" => "→".into(),
            "in" => "∈".into(),
            "equiv" => "≡".into(),
            _ => name.to_string(),
        }
    }
}

fn parenthesis_if_needed(s: &str) -> String {
    let t = s.trim();
    if t.is_empty() {
        return String::new();
    }
    let simple = t
        .chars()
        .all(|c| c.is_alphanumeric() || "²³¹⁰⁴⁵⁶⁷⁸⁹ⁿᵏᵐᵢⱼ".contains(c));
    if simple {
        t.to_string()
    } else {
        format!("({t})")
    }
}

fn fraction(num: &str, den: &str) -> String {
    let n = num.trim();
    let d = den.trim();
    // A simple numerator/denominator needs no extra parentheses: letters,
    // digits, superscripts and balanced function calls like sin(3x) are fine.
    let simple = |s: &str| {
        if s.is_empty() {
            return false;
        }
        let mut depth = 0i32;
        for c in s.chars() {
            match c {
                '(' => depth += 1,
                ')' => {
                    depth -= 1;
                    if depth < 0 {
                        return false;
                    }
                }
                c if depth == 0 && !(c.is_alphanumeric() || "²³¹⁰⁴⁵⁶⁷⁸⁹ⁿᵏᵐᵢⱼ._√".contains(c)) =>
                {
                    return false;
                }
                _ => {}
            }
        }
        depth == 0
    };
    let n_wrap = if simple(n) {
        n.to_string()
    } else {
        format!("({n})")
    };
    let d_wrap = if simple(d) {
        d.to_string()
    } else {
        format!("({d})")
    };
    format!("{n_wrap}/{d_wrap}")
}

fn render_matrix(env: &str, body: &str) -> String {
    let rows = split_top(body, "\\\\");
    let rendered_rows: Vec<Vec<String>> = rows
        .iter()
        .map(|row| {
            split_top(row, "&")
                .iter()
                .map(|cell| cleanup(&render(cell)))
                .collect()
        })
        .filter(|r: &Vec<String>| !(r.len() == 1 && r[0].trim().is_empty()))
        .collect();
    let row_texts: Vec<String> = rendered_rows.iter().map(|cells| cells.join(", ")).collect();
    match env {
        "cases" => format!("{{ {} }}", row_texts.join(" ; ")),
        "pmatrix" => format!("({})", row_texts.join("; ")),
        "bmatrix" => format!("[{}]", row_texts.join("; ")),
        "vmatrix" => format!("|{}|", row_texts.join("; ")),
        "Vmatrix" => format!("‖{}‖", row_texts.join("; ")),
        "Bmatrix" => format!("{{{}}}", row_texts.join("; ")),
        "aligned" | "align" | "align*" | "split" | "gathered" | "array" => row_texts.join(" ; "),
        _ => format!("[{}]", row_texts.join("; ")),
    }
}

/// Split on a literal delimiter at brace depth zero.
fn split_top(body: &str, delim: &str) -> Vec<String> {
    let chars: Vec<char> = body.chars().collect();
    let dchars: Vec<char> = delim.chars().collect();
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut depth = 0i32;
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        if c == '{' {
            depth += 1;
        } else if c == '}' {
            depth -= 1;
        }
        if depth == 0 && c == dchars[0] && i + dchars.len() <= chars.len() {
            let mut ok = true;
            for (k, dc) in dchars.iter().enumerate() {
                if chars[i + k] != *dc {
                    ok = false;
                    break;
                }
            }
            if ok && (dchars.len() > 1 || c == dchars[0]) {
                // For single-char '&' this splits; for '\\\\' (two backslashes) it splits.
                if delim == "&" && c != '&' {
                    ok = false;
                }
                if ok {
                    out.push(cur);
                    cur = String::new();
                    i += dchars.len();
                    continue;
                }
            }
        }
        cur.push(c);
        i += 1;
    }
    out.push(cur);
    out
}

fn to_superscript(s: &str) -> String {
    let t = s.trim();
    if t == "°" || t == "∘" {
        return "°".to_string();
    }
    let map = |c: char| -> Option<char> {
        Some(match c {
            '0' => '⁰',
            '1' => '¹',
            '2' => '²',
            '3' => '³',
            '4' => '⁴',
            '5' => '⁵',
            '6' => '⁶',
            '7' => '⁷',
            '8' => '⁸',
            '9' => '⁹',
            '+' => '⁺',
            '-' | '−' => '⁻',
            '=' => '⁼',
            '(' => '⁽',
            ')' => '⁾',
            'a' => 'ᵃ',
            'b' => 'ᵇ',
            'c' => 'ᶜ',
            'd' => 'ᵈ',
            'e' => 'ᵉ',
            'f' => 'ᶠ',
            'g' => 'ᵍ',
            'h' => 'ʰ',
            'i' => 'ⁱ',
            'j' => 'ʲ',
            'k' => 'ᵏ',
            'l' => 'ˡ',
            'm' => 'ᵐ',
            'n' => 'ⁿ',
            'o' => 'ᵒ',
            'p' => 'ᵖ',
            'r' => 'ʳ',
            's' => 'ˢ',
            't' => 'ᵗ',
            'u' => 'ᵘ',
            'v' => 'ᵛ',
            'w' => 'ʷ',
            'x' => 'ˣ',
            'y' => 'ʸ',
            'z' => 'ᶻ',
            'θ' => 'ᶿ',
            'A' => 'ᴬ',
            'B' => 'ᴮ',
            'D' => 'ᴰ',
            'E' => 'ᴱ',
            'G' => 'ᴳ',
            'H' => 'ᴴ',
            'I' => 'ᴵ',
            'J' => 'ᴶ',
            'K' => 'ᴷ',
            'L' => 'ᴸ',
            'M' => 'ᴹ',
            'N' => 'ᴺ',
            'O' => 'ᴼ',
            'P' => 'ᴾ',
            'R' => 'ᴿ',
            'T' => 'ᵀ',
            'U' => 'ᵁ',
            'V' => 'ⱽ',
            'W' => 'ᵂ',
            _ => return None,
        })
    };
    if t.is_empty() {
        return String::new();
    }
    let mut out = String::new();
    for c in t.chars() {
        match map(c) {
            Some(m) => out.push(m),
            None => return format!("^({t})"),
        }
    }
    out
}

fn to_subscript(s: &str) -> String {
    let t = s.trim();
    let map = |c: char| -> Option<char> {
        Some(match c {
            '0' => '₀',
            '1' => '₁',
            '2' => '₂',
            '3' => '₃',
            '4' => '₄',
            '5' => '₅',
            '6' => '₆',
            '7' => '₇',
            '8' => '₈',
            '9' => '₉',
            '+' => '₊',
            '-' | '−' => '₋',
            '=' => '₌',
            '(' => '₍',
            ')' => '₎',
            'a' => 'ₐ',
            'e' => 'ₑ',
            'h' => 'ₕ',
            'i' => 'ᵢ',
            'j' => 'ⱼ',
            'k' => 'ₖ',
            'l' => 'ₗ',
            'm' => 'ₘ',
            'n' => 'ₙ',
            'o' => 'ₒ',
            'p' => 'ₚ',
            'r' => 'ᵣ',
            's' => 'ₛ',
            't' => 'ₜ',
            'u' => 'ᵤ',
            'v' => 'ᵥ',
            'x' => 'ₓ',
            _ => return None,
        })
    };
    if t.is_empty() {
        return String::new();
    }
    let mut out = String::new();
    for c in t.chars() {
        match map(c) {
            Some(m) => out.push(m),
            None => return format!("_({t})"),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fractions_roots_and_powers() {
        assert_eq!(render(r"\frac{1}{6}"), "1/6");
        assert_eq!(
            render(r"\frac{1}{x} + \frac{1}{y} = \frac{1}{6}"),
            "1/x + 1/y = 1/6"
        );
        assert_eq!(render(r"x^2 + \frac{1}{x^2}"), "x² + 1/x²");
        assert_eq!(render(r"7^{100}"), "7¹⁰⁰");
        assert_eq!(render(r"\sqrt{x^2 + 1}"), "√(x² + 1)");
        assert_eq!(render(r"\frac{2^n - 1}{3}"), "(2ⁿ − 1)/3");
    }

    #[test]
    fn matrices_and_cases() {
        assert_eq!(
            render(r"\begin{pmatrix} 1 & 2 \\ 3 & 4 \end{pmatrix}"),
            "(1, 2; 3, 4)"
        );
        assert_eq!(
            render(r"\begin{cases} 2x + 3y = 12 \\ x - y = 1 \end{cases}"),
            "{ 2x + 3y = 12 ; x − y = 1 }"
        );
        assert_eq!(
            render(r"\det\begin{pmatrix}a&b\\c&d\end{pmatrix} = ad - bc"),
            "det(a, b; c, d) = ad − bc"
        );
        assert_eq!(
            render(r"\begin{vmatrix} 2 & -1 & 3 \\ 0 & 4 & -2 \\ 1 & 5 & 1 \end{vmatrix}"),
            "|2, -1, 3; 0, 4, -2; 1, 5, 1|"
        );
    }

    #[test]
    fn symbols_relations_and_functions() {
        assert_eq!(render(r"n^2 \equiv 1 \pmod 8"), "n² ≡ 1 (mod 8)");
        assert_eq!(
            render(r"\lim_{x \to 0} \frac{\sin(3x)}{x}"),
            "lim_(x→0) sin(3x)/x"
        );
        assert_eq!(render(r"\left\lfloor \frac{n}{2} \right\rfloor"), "⌊n/2⌋");
        assert_eq!(
            render(r"a \not\mid b \text{ and } c \nmid d"),
            "a ∤ b and c ∤ d"
        );
        assert_eq!(render(r"\binom{5}{2} = 10"), "C(5, 2) = 10");
        assert_eq!(
            render(r"x \le 1 \iff x \in (-\infty, 1]"),
            "x ≤ 1 ⇔ x ∈ (-∞, 1]"
        );
        assert_eq!(
            render(r"e^{i\theta} = \cos\theta + i\sin\theta"),
            "eⁱᶿ = cosθ + isinθ"
        );
    }
}
