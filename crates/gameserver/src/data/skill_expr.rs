//! Calculates the `{…}` expressions in the skill files, such as `{base + base / 100 *
//! subIndex}` or `{23+index*3}`.
//!
//! It knows numbers, `+ - * /`, parentheses and the variables `base`, `index` and
//! `subIndex`. Anything else gives `None`, and the row is then left out. The files contain
//! one expression that is cut off.

/// Variables available to a skill-value expression.
#[derive(Debug, Clone, Copy)]
pub struct ExprVars {
    /// The value of the skill without this row. If it is `None`, an expression that uses
    /// `base` gives `None`.
    pub base: Option<f64>,
    /// `(level − fromLevel) + 1`.
    pub index: f64,
    /// `(subLevel − fromSubLevel) + 1`.
    pub sub_index: f64,
}

/// Evaluate `{…}` (braces included) against the variables. `None` on any
/// parse error, unknown identifier, or missing `base`.
pub fn eval_braced(text: &str, vars: ExprVars) -> Option<f64> {
    let inner = text.trim().strip_prefix('{')?.strip_suffix('}')?;
    let mut p = Parser {
        bytes: inner.as_bytes(),
        pos: 0,
        vars,
    };
    let v = p.expr()?;
    p.skip_ws();
    if p.pos != p.bytes.len() {
        return None; // trailing garbage
    }
    v.is_finite().then_some(v)
}

struct Parser<'a> {
    bytes: &'a [u8],
    pos: usize,
    vars: ExprVars,
}

impl Parser<'_> {
    fn skip_ws(&mut self) {
        while self
            .bytes
            .get(self.pos)
            .is_some_and(|b| b.is_ascii_whitespace())
        {
            self.pos += 1;
        }
    }

    fn peek(&mut self) -> Option<u8> {
        self.skip_ws();
        self.bytes.get(self.pos).copied()
    }

    fn expr(&mut self) -> Option<f64> {
        let mut v = self.term()?;
        loop {
            match self.peek() {
                Some(b'+') => {
                    self.pos += 1;
                    v += self.term()?;
                }
                Some(b'-') => {
                    self.pos += 1;
                    v -= self.term()?;
                }
                _ => return Some(v),
            }
        }
    }

    fn term(&mut self) -> Option<f64> {
        let mut v = self.factor()?;
        loop {
            match self.peek() {
                Some(b'*') => {
                    self.pos += 1;
                    v *= self.factor()?;
                }
                Some(b'/') => {
                    self.pos += 1;
                    v /= self.factor()?;
                }
                _ => return Some(v),
            }
        }
    }

    fn factor(&mut self) -> Option<f64> {
        match self.peek()? {
            b'-' => {
                self.pos += 1;
                Some(-self.factor()?)
            }
            b'(' => {
                self.pos += 1;
                let v = self.expr()?;
                if self.peek()? != b')' {
                    return None;
                }
                self.pos += 1;
                Some(v)
            }
            b'0'..=b'9' | b'.' => {
                let start = self.pos;
                while self
                    .bytes
                    .get(self.pos)
                    .is_some_and(|b| b.is_ascii_digit() || *b == b'.')
                {
                    self.pos += 1;
                }
                std::str::from_utf8(&self.bytes[start..self.pos])
                    .ok()?
                    .parse()
                    .ok()
            }
            b'a'..=b'z' | b'A'..=b'Z' => {
                let start = self.pos;
                while self
                    .bytes
                    .get(self.pos)
                    .is_some_and(|b| b.is_ascii_alphanumeric())
                {
                    self.pos += 1;
                }
                match &self.bytes[start..self.pos] {
                    b"base" => self.vars.base,
                    b"index" => Some(self.vars.index),
                    b"subIndex" => Some(self.vars.sub_index),
                    _ => None,
                }
            }
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn v(base: f64) -> ExprVars {
        ExprVars {
            base: Some(base),
            index: 3.0,
            sub_index: 7.0,
        }
    }

    /// One expression of each kind in the files.
    #[test]
    fn dist_expression_shapes_evaluate() {
        assert_eq!(
            eval_braced("{base + base / 100 * subIndex}", v(200.0)),
            Some(214.0)
        );
        assert_eq!(eval_braced("{23+index*3}", v(0.0)), Some(32.0));
        assert_eq!(
            eval_braced("{0.99 - 0.006 * (subIndex - 1)}", v(0.0)),
            Some(0.99 - 0.006 * 6.0)
        );
        assert_eq!(
            eval_braced("{-0.6 - (0.4 * subIndex)}", v(0.0)),
            Some(-0.6 - 0.4 * 7.0)
        );
        assert_eq!(eval_braced("{base - (2 * subIndex)}", v(100.0)), Some(86.0));
        assert_eq!(eval_braced("{1800 + subIndex * 15}", v(0.0)), Some(1905.0));
    }

    /// An expression that is cut off, an unknown name, and `base` without a value.
    #[test]
    fn malformed_expressions_are_none() {
        assert_eq!(eval_braced("{-1 - ((subIndex - 1}", v(1.0)), None);
        assert_eq!(eval_braced("{foo + 1}", v(1.0)), None);
        assert_eq!(
            eval_braced(
                "{base + 1}",
                ExprVars {
                    base: None,
                    index: 1.0,
                    sub_index: 1.0
                }
            ),
            None
        );
        assert_eq!(eval_braced("plain text", v(1.0)), None);
    }
}
