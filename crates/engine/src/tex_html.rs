//! Browser HTML renderer for the bundled TeX subset.
//!
//! One DOM contract for all math typesetting (`.tex-matrix`, `.mat-bracket`,
//! `.mat-grid`, `.mat-cell`, fractions, roots, cases). Legacy `[[a, b], [c, d]]`
//! arrays always become real matrix grids.

pub fn escape_html(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            _ => out.push(ch),
        }
    }
    out
}

fn symbol(cmd: &str) -> Option<&'static str> {
    Some(match cmd {
        "cdot" => "·",
        "times" => "×",
        "div" => "÷",
        "pm" => "±",
        "mp" => "∓",
        "le" | "leq" | "leqslant" => "≤",
        "ge" | "geq" | "geqslant" => "≥",
        "ne" | "neq" => "≠",
        "approx" => "≈",
        "equiv" => "≡",
        "sim" => "∼",
        "propto" => "∝",
        "to" | "rightarrow" => "→",
        "leftarrow" | "gets" => "←",
        "leftrightarrow" => "↔",
        "Longleftrightarrow" | "longleftrightarrow" => "&lt;-&gt;",
        "Rightarrow" | "implies" => "⇒",
        "Leftarrow" => "⇐",
        "iff" | "Leftrightarrow" => "⇔",
        "mapsto" => "↦",
        "longmapsto" => "⟼",
        "uparrow" => "↑",
        "downarrow" => "↓",
        "in" => "∈",
        "notin" => "∉",
        "ni" => "∋",
        "subset" => "⊂",
        "subseteq" => "⊆",
        "supset" => "⊃",
        "supseteq" => "⊇",
        "cup" => "∪",
        "cap" => "∩",
        "setminus" => "∖",
        "emptyset" | "varnothing" => "∅",
        "mid" => " | ",
        "nmid" => " ∤ ",
        "parallel" => "∥",
        "perp" => "⊥",
        "forall" => "∀",
        "exists" => "∃",
        "neg" | "lnot" => "¬",
        "land" | "wedge" => "∧",
        "lor" | "vee" => "∨",
        "oplus" => "⊕",
        "otimes" => "⊗",
        "infty" => "∞",
        "partial" => "∂",
        "nabla" => "∇",
        "sum" => "∑",
        "prod" => "∏",
        "int" => "∫",
        "iint" => "∬",
        "oint" => "∮",
        "ldots" | "dots" | "dotsc" => "…",
        "cdots" => "⋯",
        "vdots" => "⋮",
        "ddots" => "⋱",
        "lfloor" => "⌊",
        "rfloor" => "⌋",
        "lceil" => "⌈",
        "rceil" => "⌉",
        "langle" => "⟨",
        "rangle" => "⟩",
        "vert" | "lvert" | "rvert" => "|",
        "Vert" | "lVert" | "rVert" => "‖",
        "angle" => "∠",
        "triangle" => "△",
        "square" => "□",
        "bullet" => "•",
        "prime" => "′",
        "circ" | "degree" => "°",
        "therefore" => "∴",
        "because" => "∵",
        "alpha" => "α",
        "beta" => "β",
        "gamma" => "γ",
        "delta" => "δ",
        "Delta" => "Δ",
        "epsilon" | "varepsilon" => "ε",
        "zeta" => "ζ",
        "eta" => "η",
        "theta" | "vartheta" => "θ",
        "Theta" => "Θ",
        "iota" => "ι",
        "kappa" => "κ",
        "lambda" => "λ",
        "Lambda" => "Λ",
        "mu" => "μ",
        "nu" => "ν",
        "xi" => "ξ",
        "Xi" => "Ξ",
        "pi" => "π",
        "Pi" => "Π",
        "rho" | "varrho" => "ρ",
        "sigma" => "σ",
        "Sigma" => "Σ",
        "tau" => "τ",
        "upsilon" => "υ",
        "phi" | "varphi" => "φ",
        "Phi" => "Φ",
        "chi" => "χ",
        "psi" => "ψ",
        "Psi" => "Ψ",
        "omega" => "ω",
        "Omega" => "Ω",
        "Gamma" => "Γ",
        "lbrace" => "{",
        "rbrace" => "}",
        _ => return None,
    })
}

fn is_operator(cmd: &str) -> bool {
    matches!(
        cmd,
        "sin"
            | "cos"
            | "tan"
            | "cot"
            | "sec"
            | "csc"
            | "arcsin"
            | "arccos"
            | "arctan"
            | "sinh"
            | "cosh"
            | "tanh"
            | "ln"
            | "log"
            | "exp"
            | "lim"
            | "max"
            | "min"
            | "det"
            | "gcd"
            | "lcm"
            | "arg"
            | "deg"
            | "dim"
            | "ker"
            | "rank"
            | "tr"
            | "sup"
            | "inf"
    )
}

fn blackboard(c: char) -> Option<char> {
    Some(match c {
        'Z' => 'ℤ',
        'R' => 'ℝ',
        'N' => 'ℕ',
        'Q' => 'ℚ',
        'C' => 'ℂ',
        'P' => 'ℙ',
        'F' => '𝔽',
        'H' => 'ℍ',
        _ => return None,
    })
}

struct Parser {
    chars: Vec<char>,
    pos: usize,
}

impl Parser {
    fn new(src: &str) -> Self {
        Self {
            chars: src.chars().collect(),
            pos: 0,
        }
    }

    fn peek(&self) -> Option<char> {
        self.chars.get(self.pos).copied()
    }

    fn peek_at(&self, offset: usize) -> Option<char> {
        self.chars.get(self.pos + offset).copied()
    }

    fn bump(&mut self) -> Option<char> {
        let c = self.peek()?;
        self.pos += 1;
        Some(c)
    }

    fn skip_ws(&mut self) {
        while matches!(self.peek(), Some(c) if c.is_whitespace()) {
            self.pos += 1;
        }
    }

    fn read_command_name(&mut self) -> String {
        let mut name = String::new();
        match self.peek() {
            Some(c) if c.is_ascii_alphabetic() => {
                while let Some(ch) = self.peek() {
                    if ch.is_ascii_alphabetic() {
                        name.push(ch);
                        self.pos += 1;
                    } else {
                        break;
                    }
                }
            }
            Some(c) => {
                self.pos += 1;
                name.push(c);
            }
            None => {}
        }
        name
    }

    fn read_raw_group(&mut self) -> String {
        self.skip_ws();
        if self.peek() != Some('{') {
            return String::new();
        }
        self.pos += 1;
        let mut depth = 1usize;
        let mut out = String::new();
        while let Some(c) = self.bump() {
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

    /// Read one TeX argument as raw source (group, command, or single char).
    fn read_arg_raw(&mut self) -> String {
        self.skip_ws();
        match self.peek() {
            Some('{') => self.read_raw_group(),
            Some('\\') => {
                let save = self.pos;
                self.pos += 1;
                let name = self.read_command_name();
                if name.is_empty() {
                    self.pos = save;
                    String::new()
                } else {
                    format!("\\{name}")
                }
            }
            Some(c) => {
                self.pos += 1;
                c.to_string()
            }
            None => String::new(),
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

    fn raw_matrix(&mut self) -> Option<String> {
        let save = self.pos;
        if self.peek() != Some('[') || self.peek_at(1) != Some('[') {
            return None;
        }
        self.pos += 1; // consume outer '['; next char opens the first row
        let mut rows: Vec<Vec<String>> = Vec::new();
        loop {
            self.skip_ws();
            if self.peek() != Some('[') {
                self.pos = save;
                return None;
            }
            self.pos += 1;
            let mut cells: Vec<String> = Vec::new();
            let mut cell = String::new();
            let mut closed = false;
            while let Some(ch) = self.bump() {
                if ch == '[' {
                    self.pos = save;
                    return None;
                }
                if ch == ',' {
                    cells.push(cell.trim().to_string());
                    cell.clear();
                    continue;
                }
                if ch == ']' {
                    cells.push(cell.trim().to_string());
                    closed = true;
                    break;
                }
                cell.push(ch);
            }
            if !closed {
                self.pos = save;
                return None;
            }
            rows.push(cells);
            self.skip_ws();
            match self.peek() {
                Some(',') => {
                    self.pos += 1;
                    self.skip_ws();
                    if self.peek() != Some('[') {
                        self.pos = save;
                        return None;
                    }
                }
                Some(']') => {
                    self.pos += 1;
                    break;
                }
                _ => {
                    self.pos = save;
                    return None;
                }
            }
        }
        if rows.is_empty() {
            self.pos = save;
            return None;
        }
        Some(render_matrix_rows("pmatrix", &rows))
    }

    fn parse_token(&mut self) -> String {
        let Some(c) = self.peek() else {
            return String::new();
        };
        if c == '[' && self.peek_at(1) == Some('[') {
            if let Some(html) = self.raw_matrix() {
                return html;
            }
        }
        match c {
            '\\' => {
                self.pos += 1;
                self.parse_command()
            }
            '^' => {
                self.pos += 1;
                let arg = self.read_arg_raw();
                format!("<sup>{}</sup>", render_math(&arg))
            }
            '_' => {
                self.pos += 1;
                let arg = self.read_arg_raw();
                format!("<sub>{}</sub>", render_math(&arg))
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
                "&amp;".into()
            }
            '~' => {
                self.pos += 1;
                "&nbsp;".into()
            }
            '-' => {
                self.pos += 1;
                "−".into()
            }
            '*' => {
                self.pos += 1;
                "·".into()
            }
            _ => {
                self.pos += 1;
                if matches!(c, '<' | '>' | '"' | '\'') {
                    escape_html(&c.to_string())
                } else {
                    c.to_string()
                }
            }
        }
    }

    fn read_env_body(&mut self, env: &str) -> String {
        // The opening \begin{env} has been consumed; scan balanced until matching \end{env}.
        let mut body = String::new();
        let mut depth = 1usize;
        while let Some(c) = self.bump() {
            if c == '\\' {
                let save = self.pos;
                let name = self.read_command_name();
                if name == "begin" {
                    let g = self.read_raw_group();
                    depth += 1;
                    body.push_str("\\begin{");
                    body.push_str(&g);
                    body.push('}');
                    continue;
                }
                if name == "end" {
                    let g = self.read_raw_group();
                    depth -= 1;
                    if depth == 0 {
                        let _ = env;
                        break;
                    }
                    body.push_str("\\end{");
                    body.push_str(&g);
                    body.push('}');
                    continue;
                }
                self.pos = save;
                body.push('\\');
                continue;
            }
            body.push(c);
        }
        body
    }

    fn parse_command(&mut self) -> String {
        let name = self.read_command_name();
        match name.as_str() {
            "frac" | "dfrac" | "tfrac" => {
                let num = self.read_arg_raw();
                let den = self.read_arg_raw();
                format!(
                    "<span class=\"tex-frac\"><span class=\"tex-num\">{}</span><span class=\"tex-den\">{}</span></span>",
                    render_math(&num),
                    render_math(&den)
                )
            }
            "binom" | "dbinom" | "tbinom" => {
                let n = self.read_arg_raw();
                let k = self.read_arg_raw();
                format!(
                    "<span class=\"tex-binom\"><span class=\"binom-paren\">(</span><span class=\"binom-stack\"><span>{}</span><span>{}</span></span><span class=\"binom-paren\">)</span></span>",
                    render_math(&n),
                    render_math(&k)
                )
            }
            "sqrt" => {
                self.skip_ws();
                if self.peek() == Some('[') {
                    // optional index: consume [..]
                    self.pos += 1;
                    let mut idx = String::new();
                    while let Some(c) = self.bump() {
                        if c == ']' {
                            break;
                        }
                        idx.push(c);
                    }
                    let arg = self.read_arg_raw();
                    format!(
                        "<span class=\"tex-sqrt\"><span class=\"sqrt-sign\"><sup>{}</sup>√</span><span class=\"sqrt-body\">{}</span></span>",
                        render_math(&idx),
                        render_math(&arg)
                    )
                } else {
                    let arg = self.read_arg_raw();
                    format!(
                        "<span class=\"tex-sqrt\"><span class=\"sqrt-sign\">√</span><span class=\"sqrt-body\">{}</span></span>",
                        render_math(&arg)
                    )
                }
            }
            "text" | "textrm" | "textbf" | "textit" | "mbox" => {
                let raw = self.read_raw_group();
                let class = if name == "textbf" {
                    "tex-text strong"
                } else {
                    "tex-text"
                };
                format!("<span class=\"{class}\">{}</span>", escape_html(&raw))
            }
            "operatorname" | "mathrm" => {
                let raw = self.read_raw_group();
                format!("<span class=\"tex-opname\">{}</span>", escape_html(&raw))
            }
            "mathbf" | "boldsymbol" => {
                let raw = self.read_arg_raw();
                format!("<span class=\"tex-bold\">{}</span>", render_math(&raw))
            }
            "mathit" | "mathsf" => {
                let raw = self.read_raw_group();
                format!("<span class=\"tex-text\">{}</span>", escape_html(&raw))
            }
            "vec" | "hat" | "widehat" | "tilde" | "dot" | "ddot" | "bar" | "overline" => {
                let raw = self.read_arg_raw();
                match name.as_str() {
                    "vec" => format!("<span class=\"tex-bold\">{}</span>", render_math(&raw)),
                    "bar" | "overline" => {
                        format!("<span class=\"tex-overline\">{}</span>", render_math(&raw))
                    }
                    _ => render_math(&raw),
                }
            }
            "mathbb" | "mathcal" | "mathfrak" => {
                let raw = self.read_raw_group();
                let mapped: String = raw.chars().map(|c| blackboard(c).unwrap_or(c)).collect();
                format!("<span class=\"tex-bb\">{}</span>", escape_html(&mapped))
            }
            "begin" => {
                let env = self.read_raw_group();
                let body = self.read_env_body(&env);
                render_matrix_env(&env, &body)
            }
            "end" => {
                let _ = self.read_raw_group();
                String::new()
            }
            "left" | "right" | "bigl" | "bigr" | "Bigl" | "Bigr" | "big" | "Big" | "bigg"
            | "Bigg" | "displaystyle" | "textstyle" | "scriptstyle" | "limits" | "nolimits" => {
                String::new()
            }
            "pmod" => {
                let arg = self.read_arg_raw();
                format!(
                    "<span class=\"tex-opname\">&nbsp;(mod&nbsp;{})</span>",
                    render_math(&arg)
                )
            }
            "pod" => {
                let arg = self.read_arg_raw();
                format!(" ({})", render_math(&arg))
            }
            "bmod" | "mod" => "<span class=\"tex-opname\">&nbsp;mod&nbsp;</span>".into(),
            "quad" => "<span class=\"msp quad\"></span>".into(),
            "qquad" => "<span class=\"msp qquad\"></span>".into(),
            "space" | ";" => "<span class=\"msp med\"></span>".into(),
            "," | ":" => "<span class=\"msp thin\"></span>".into(),
            "!" => String::new(),
            " " => "&nbsp;".into(),
            "\\" => "<br>".into(),
            "not" => {
                self.skip_ws();
                if self.peek() == Some('\\') {
                    self.pos += 1;
                    let next = self.read_command_name();
                    match next.as_str() {
                        "mid" => "∤".into(),
                        "in" => "∉".into(),
                        "equiv" => "≢".into(),
                        "subset" | "subseteq" => "⊄".into(),
                        "parallel" => "∦".into(),
                        _ => format!("¬{}", escape_html(&next)),
                    }
                } else {
                    match self.peek() {
                        Some('=') => {
                            self.pos += 1;
                            "≠".into()
                        }
                        Some('<') => {
                            self.pos += 1;
                            "≮".into()
                        }
                        Some('>') => {
                            self.pos += 1;
                            "≯".into()
                        }
                        _ => "¬".into(),
                    }
                }
            }
            "{" | "}" | "%" | "&" | "_" | "$" | "#" => name,
            "|" => "‖".into(),
            _ => {
                if let Some(sym) = symbol(&name) {
                    sym.to_string()
                } else if is_operator(&name) {
                    format!("<span class=\"tex-op\">{name}</span>")
                } else if name.is_empty() {
                    String::new()
                } else {
                    format!("<span class=\"tex-text\">{}</span>", escape_html(&name))
                }
            }
        }
    }
}

fn split_top(body: &str, delim: &str) -> Vec<String> {
    let chars: Vec<char> = body.chars().collect();
    let dchars: Vec<char> = delim.chars().collect();
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut depth = 0i32;
    let mut i = 0usize;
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
            if ok {
                out.push(cur);
                cur = String::new();
                i += dchars.len();
                continue;
            }
        }
        cur.push(c);
        i += 1;
    }
    out.push(cur);
    out
}

pub fn render_matrix_rows(env: &str, rows: &[Vec<String>]) -> String {
    if env == "cases" {
        let rows_html = rows
            .iter()
            .map(|r| {
                let cells = r
                    .iter()
                    .enumerate()
                    .map(|(idx, c)| {
                        if idx == 0 {
                            render_math(c)
                        } else {
                            format!("<span class=\"tex-case-cond\">{}</span>", render_math(c))
                        }
                    })
                    .collect::<Vec<_>>()
                    .join("");
                format!("<span class=\"tex-case-row\">{cells}</span>")
            })
            .collect::<Vec<_>>()
            .join("");
        return format!(
            "<span class=\"tex-cases\"><span class=\"tex-cases-brace\">{{</span><span class=\"tex-cases-rows\">{rows_html}</span></span>"
        );
    }
    let cols = rows.iter().map(|r| r.len()).max().unwrap_or(1).max(1);
    let mut classes = String::from("tex-matrix");
    if matches!(env, "vmatrix" | "Vmatrix") {
        classes.push_str(" is-bars");
    }
    if env == "bmatrix" {
        classes.push_str(" is-bmatrix");
    }
    if cols == 1 && rows.len() > 1 {
        classes.push_str(" is-vector");
    }
    let mut cells = String::new();
    for row in rows {
        for c in 0..cols {
            let cell = row.get(c).map(|s| s.as_str()).unwrap_or("");
            cells.push_str("<span class=\"mat-cell\">");
            cells.push_str(&render_math(cell));
            cells.push_str("</span>");
        }
    }
    format!(
        "<span class=\"{classes}\"><span class=\"mat-bracket left\"></span><span class=\"mat-grid\" style=\"grid-template-columns:repeat({cols},auto)\">{cells}</span><span class=\"mat-bracket right\"></span></span>"
    )
}

fn render_matrix_env(env: &str, body: &str) -> String {
    let rows: Vec<Vec<String>> = split_top(body, "\\\\")
        .iter()
        .map(|row| {
            split_top(row, "&")
                .iter()
                .map(|c| c.trim().to_string())
                .collect::<Vec<_>>()
        })
        .filter(|r: &Vec<String>| !(r.len() == 1 && r[0].trim().is_empty()))
        .collect();
    render_matrix_rows(env, &rows)
}

/// Render a matrix of already-formatted values as the shared grid component.
pub fn value_matrix_html(rows: &[Vec<String>]) -> String {
    let cols = rows.iter().map(|r| r.len()).max().unwrap_or(1).max(1);
    let mut cells = String::new();
    for row in rows {
        for c in 0..cols {
            let cell = row.get(c).map(|s| s.as_str()).unwrap_or("");
            cells.push_str("<span class=\"mat-cell\">");
            cells.push_str(&escape_html(cell));
            cells.push_str("</span>");
        }
    }
    format!(
        "<span class=\"tex-matrix\"><span class=\"mat-bracket left\"></span><span class=\"mat-grid\" style=\"grid-template-columns:repeat({cols},auto)\">{cells}</span><span class=\"mat-bracket right\"></span></span>"
    )
}

/// Render a math-mode string into HTML (same contract as JS `renderMath`).
pub fn render_math(src: &str) -> String {
    let mut p = Parser::new(src);
    p.parse_until(None)
}

/// Find and render a legacy `[[a, b], [c, d]]` matrix at the start of `s`.
fn raw_matrix_str(s: &str, start: usize) -> Option<(Vec<Vec<String>>, usize)> {
    let bytes: Vec<char> = s.chars().collect();
    if bytes.get(start) != Some(&'[') || bytes.get(start + 1) != Some(&'[') {
        return None;
    }
    let mut i = start + 1;
    let mut rows: Vec<Vec<String>> = Vec::new();
    loop {
        while i < bytes.len() && bytes[i].is_whitespace() {
            i += 1;
        }
        if bytes.get(i) != Some(&'[') {
            return None;
        }
        i += 1;
        let mut cells = Vec::new();
        let mut cell = String::new();
        let mut closed = false;
        while i < bytes.len() {
            let ch = bytes[i];
            i += 1;
            if ch == '[' {
                return None;
            }
            if ch == ',' {
                cells.push(cell.trim().to_string());
                cell.clear();
            } else if ch == ']' {
                cells.push(cell.trim().to_string());
                closed = true;
                break;
            } else {
                cell.push(ch);
            }
        }
        if !closed {
            return None;
        }
        rows.push(cells);
        while i < bytes.len() && bytes[i].is_whitespace() {
            i += 1;
        }
        match bytes.get(i) {
            Some(',') => {
                i += 1;
                while i < bytes.len() && bytes[i].is_whitespace() {
                    i += 1;
                }
                if bytes.get(i) != Some(&'[') {
                    return None;
                }
            }
            Some(']') => {
                i += 1;
                break;
            }
            _ => return None,
        }
    }
    if rows.is_empty() {
        None
    } else {
        Some((rows, i))
    }
}

fn render_text_segment(text: &str) -> String {
    let chars: Vec<char> = text.chars().collect();
    let mut out = String::new();
    let mut i = 0usize;
    let mut whitespace = false;
    while i < chars.len() {
        let c = chars[i];
        if c.is_whitespace() {
            if !whitespace {
                out.push(' ');
                whitespace = true;
            }
            i += 1;
            continue;
        }
        whitespace = false;
        if c == '[' && chars.get(i + 1) == Some(&'[') {
            let rest: String = chars[i..].iter().collect();
            if let Some((rows, consumed)) = raw_matrix_str(&rest, 0) {
                out.push_str(&render_matrix_rows("pmatrix", &rows));
                i += consumed;
                continue;
            }
        }
        if c == '`' {
            if let Some(end) = chars[i + 1..].iter().position(|&x| x == '`') {
                let inner: String = chars[i + 1..i + 1 + end].iter().collect();
                out.push_str("<code class=\"m-inline\">");
                out.push_str(&escape_html(&inner));
                out.push_str("</code>");
                i += end + 2;
                continue;
            }
        }
        if c == '*' && chars.get(i + 1) == Some(&'*') {
            let tail: String = chars[i + 2..].iter().collect();
            if let Some(pos) = tail.find("**") {
                let inner = &tail[..pos];
                out.push_str("<strong>");
                out.push_str(&escape_html(inner).replace('\n', " "));
                out.push_str("</strong>");
                i += 2 + pos + 2;
                continue;
            }
        }
        if c == '*' {
            let tail: String = chars[i + 1..].iter().collect();
            if let Some(pos) = tail.find('*') {
                if pos > 0 && !tail[pos..].starts_with("**") {
                    let inner = &tail[..pos];
                    if !inner.contains('\n') {
                        out.push_str("<em>");
                        out.push_str(&escape_html(inner));
                        out.push_str("</em>");
                        i += 1 + pos + 1;
                        continue;
                    }
                }
            }
        }
        if matches!(c, '&' | '<' | '>' | '"' | '\'') {
            out.push_str(&escape_html(&c.to_string()));
        } else {
            out.push(c);
        }
        i += 1;
    }
    out
}

fn tokenize_inline(block: &str) -> Vec<(bool, bool, String)> {
    // returns (is_math, is_display, content)
    let chars: Vec<char> = block.chars().collect();
    let mut tokens = Vec::new();
    let mut buf = String::new();
    let mut i = 0usize;
    let flush = |tokens: &mut Vec<(bool, bool, String)>, buf: &mut String| {
        if !buf.is_empty() {
            tokens.push((false, false, std::mem::take(buf)));
        }
    };
    while i < chars.len() {
        if chars[i] == '\\' && chars.get(i + 1) == Some(&'$') {
            buf.push('$');
            i += 2;
            continue;
        }
        if chars[i] == '$' && chars.get(i + 1) == Some(&'$') {
            flush(&mut tokens, &mut buf);
            let rest: String = chars[i + 2..].iter().collect();
            if let Some(pos) = rest.find("$$") {
                tokens.push((true, true, rest[..pos].trim().to_string()));
                i += 2 + rest[..pos].chars().count() + 2;
                continue;
            }
            buf.push_str("$$");
            i += 2;
            continue;
        }
        if chars[i] == '$' {
            let mut j = i + 1;
            let mut found = None;
            while j < chars.len() {
                if chars[j] == '\\' {
                    j += 2;
                    continue;
                }
                if chars[j] == '$' {
                    found = Some(j);
                    break;
                }
                j += 1;
            }
            if let Some(end) = found {
                flush(&mut tokens, &mut buf);
                let inner: String = chars[i + 1..end].iter().collect();
                tokens.push((true, false, inner));
                i = end + 1;
                continue;
            }
            buf.push('$');
            i += 1;
            continue;
        }
        buf.push(chars[i]);
        i += 1;
    }
    flush(&mut tokens, &mut buf);
    tokens
}

/// Inline rich text (hints, suggestions, list items, formula lines).
pub fn render_inline(src: &str) -> String {
    let tokens = tokenize_inline(&src.replace("\r\n", "\n"));
    let mut out = String::new();
    for (is_math, _display, content) in tokens {
        if is_math {
            out.push_str("<span class=\"tex\">");
            out.push_str(&render_math(&content));
            out.push_str("</span>");
        } else {
            out.push_str(&render_text_segment(&content.replace('\n', " ")));
        }
    }
    out
}

/// Block rich text: paragraphs, display math, inline math, bold, code, matrices.
pub fn render_rich(src: &str) -> String {
    let normalized = src.replace("\r\n", "\n").replace('\r', "\n");
    let mut html = String::new();
    for block in normalized.split("\n\n") {
        let block = block.trim();
        if block.is_empty() {
            continue;
        }
        let tokens = tokenize_inline(block);
        let mut paragraph = String::new();
        let flush = |html: &mut String, paragraph: &mut String| {
            let trimmed = paragraph.trim();
            if !trimmed.is_empty() {
                html.push_str("<p>");
                html.push_str(trimmed);
                html.push_str("</p>");
            }
            paragraph.clear();
        };
        for (is_math, is_display, content) in tokens {
            if is_math && is_display {
                flush(&mut html, &mut paragraph);
                html.push_str("<div class=\"tex-display\">");
                html.push_str(&render_math(&content));
                html.push_str("</div>");
            } else if is_math {
                paragraph.push_str("<span class=\"tex\">");
                paragraph.push_str(&render_math(&content));
                paragraph.push_str("</span>");
            } else {
                paragraph.push_str(&render_text_segment(&content.replace('\n', " ")));
            }
        }
        flush(&mut html, &mut paragraph);
    }
    html
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pmatrix_renders_real_grid_cells() {
        let html = render_math(r"\begin{pmatrix}1 & 2 \\ 3 & 4\end{pmatrix}");
        assert!(html.contains("class=\"tex-matrix\""));
        assert!(html.contains("class=\"mat-bracket left\""));
        assert!(html.contains("grid-template-columns:repeat(2,auto)"));
        assert_eq!(html.matches("class=\"mat-cell\"").count(), 4);
        assert!(!html.contains("[["));
    }

    #[test]
    fn raw_inline_array_becomes_grid() {
        let html = render_inline("A = [[1, 2], [3, 4]] and [[0, -1], [1, 0]].");
        assert!(!html.contains("[["));
        assert_eq!(html.matches("class=\"tex-matrix\"").count(), 2);
        assert_eq!(html.matches("class=\"mat-cell\"").count(), 8);
        let math = render_math("[[2, 1], [3, 4]]");
        assert!(math.contains("tex-matrix"));
    }

    #[test]
    fn rich_text_typesets_inline_and_display_math() {
        let html = render_rich(
            "Let $A=\\begin{pmatrix}1&2\\\\3&4\\end{pmatrix}$ and **bold**.\n\n$$\\frac{1}{2}$$",
        );
        assert!(html.contains("<p>"));
        assert!(html.contains("tex-matrix"));
        assert!(html.contains("<strong>bold</strong>"));
        assert!(html.contains("tex-display"));
        assert!(html.contains("tex-frac"));
        assert!(!html.contains("\\begin"));
    }

    #[test]
    fn long_left_right_arrow_renders_as_ascii_arrow() {
        let html = render_math(r"\det A = 0 \;\Longleftrightarrow\; x");
        assert!(html.contains("&lt;-&gt;"));
        assert!(!html.contains("Longleftrightarrow"));
    }

    #[test]
    fn html_is_escaped() {
        let html = render_inline("<script>alert(1)</script> & $x<y$");
        assert!(html.contains("&lt;script&gt;"));
        assert!(!html.contains("<script>"));
    }
}
