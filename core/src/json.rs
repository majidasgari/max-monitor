/// Minimal, zero-dependency JSON escaping and formatting helpers.
pub fn escape_json_str(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => {
                use std::fmt::Write;
                let _ = write!(out, "\\u{:04x}", c as u32);
            }
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

pub fn fmt_f64(v: f64) -> String {
    if v.is_finite() {
        format!("{v:.2}")
    } else {
        "0.0".to_string()
    }
}

pub fn action_result(ok: bool, error: &str) -> String {
    format!(
        "{{\"ok\":{},\"error\":{}}}",
        if ok { "true" } else { "false" },
        escape_json_str(error)
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn escapes_control_and_quotes() {
        assert_eq!(escape_json_str("a\"b\\c\n"), "\"a\\\"b\\\\c\\n\"");
    }

    #[test]
    fn handles_non_finite_float() {
        assert_eq!(fmt_f64(f64::NAN), "0.0");
        assert_eq!(fmt_f64(12.3456), "12.35");
    }
}
