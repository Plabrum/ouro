//! `ouro_rt`: the runtime linked into every Ouro program.
//!
//! Generated code calls these helpers for everything that can fail at run
//! time (integer arithmetic, `int(...)` on a `float`) and for Python-style
//! printing and formatting.
//!
//! **Traps.** A trap prints `runtime error: <what> at <file>:<line>:<col>`
//! to stderr, naming the Ouro source location, and exits with status
//! [`TRAP_EXIT_CODE`] (101).

use std::fmt::Write as _;
use std::io::Write as _;
use std::rc::Rc;

/// Ouro's `str`.
pub type Str = Rc<str>;

/// The exit status of a program that hits a runtime error.
pub const TRAP_EXIT_CODE: i32 = 101;

/// A location in Ouro source, baked into generated code at each operation
/// that can trap.
#[derive(Debug)]
pub struct Loc {
    pub file: &'static str,
    pub line: u32,
    pub col: u32,
}

/// Stop the program with a runtime error at `loc`.
#[cold]
#[inline(never)]
pub fn trap(what: &str, loc: &Loc) -> ! {
    let _ = std::io::stdout().flush();
    eprintln!(
        "runtime error: {what} at {}:{}:{}",
        loc.file, loc.line, loc.col
    );
    std::process::exit(TRAP_EXIT_CODE)
}

#[cold]
#[inline(never)]
fn overflow(loc: &Loc) -> ! {
    trap("integer overflow", loc)
}

// ----- int arithmetic -------------------------------------------------------

#[inline]
pub fn add(a: i64, b: i64, loc: &Loc) -> i64 {
    a.checked_add(b).unwrap_or_else(|| overflow(loc))
}

#[inline]
pub fn sub(a: i64, b: i64, loc: &Loc) -> i64 {
    a.checked_sub(b).unwrap_or_else(|| overflow(loc))
}

#[inline]
pub fn mul(a: i64, b: i64, loc: &Loc) -> i64 {
    a.checked_mul(b).unwrap_or_else(|| overflow(loc))
}

#[inline]
pub fn neg(a: i64, loc: &Loc) -> i64 {
    a.checked_neg().unwrap_or_else(|| overflow(loc))
}

/// Floor division, as in Python. `None` on a zero divisor or overflow.
fn floor_div(a: i64, b: i64) -> Option<i64> {
    let q = a.checked_div(b)?;
    if a % b != 0 && ((a < 0) != (b < 0)) {
        Some(q - 1)
    } else {
        Some(q)
    }
}

/// `a // b`: floor division; traps on a zero divisor or overflow
/// (`-9223372036854775808 // -1`).
#[inline]
pub fn floordiv(a: i64, b: i64, loc: &Loc) -> i64 {
    if b == 0 {
        trap("division by zero", loc);
    }
    floor_div(a, b).unwrap_or_else(|| overflow(loc))
}

/// `a % b`: the remainder has the sign of the divisor, as in Python; traps
/// on a zero divisor.
#[inline]
pub fn modulo(a: i64, b: i64, loc: &Loc) -> i64 {
    if b == 0 {
        trap("modulo by zero", loc);
    }
    floor_mod(a, b)
}

/// Floor remainder for a non-zero `b`; never overflows (`MIN % -1 == 0`).
fn floor_mod(a: i64, b: i64) -> i64 {
    if b == -1 {
        return 0;
    }
    let r = a % b;
    if r != 0 && ((r < 0) != (b < 0)) {
        r + b
    } else {
        r
    }
}

/// `a ** b` on `int`: traps on a negative exponent or overflow.
pub fn pow(a: i64, b: i64, loc: &Loc) -> i64 {
    if b < 0 {
        trap("negative exponent in `**` on `int`", loc);
    }
    match a {
        0 => i64::from(b == 0),
        1 => 1,
        -1 => {
            if b % 2 == 0 {
                1
            } else {
                -1
            }
        }
        _ => u32::try_from(b)
            .ok()
            .and_then(|e| a.checked_pow(e))
            .unwrap_or_else(|| overflow(loc)),
    }
}

pub fn checked_add(a: i64, b: i64) -> Option<i64> {
    a.checked_add(b)
}

pub fn checked_sub(a: i64, b: i64) -> Option<i64> {
    a.checked_sub(b)
}

pub fn checked_mul(a: i64, b: i64) -> Option<i64> {
    a.checked_mul(b)
}

/// Floor division like `//`, but `None` instead of a trap.
pub fn checked_div(a: i64, b: i64) -> Option<i64> {
    floor_div(a, b)
}

/// `%` like the operator, but `None` on a zero divisor instead of a trap.
pub fn checked_mod(a: i64, b: i64) -> Option<i64> {
    if b == 0 {
        None
    } else {
        Some(floor_mod(a, b))
    }
}

/// `**` on `int`, but `None` on a negative exponent or overflow.
pub fn checked_pow(base: i64, exp: i64) -> Option<i64> {
    if exp < 0 {
        return None;
    }
    match base {
        0 => Some(i64::from(exp == 0)),
        1 => Some(1),
        -1 => Some(if exp % 2 == 0 { 1 } else { -1 }),
        _ => u32::try_from(exp).ok().and_then(|e| base.checked_pow(e)),
    }
}

// ----- conversions -----------------------------------------------------------

/// `int(x)` on a `float`: truncates toward zero, as in Python. Traps on
/// `nan` and on values outside the `int` range (an overflow).
pub fn float_to_int(x: f64, loc: &Loc) -> i64 {
    if x.is_nan() {
        trap("can't convert `nan` to `int`", loc);
    }
    let t = x.trunc();
    // -2^63 is exactly representable; 2^63 is the first value too large.
    if !(-9_223_372_036_854_775_808.0..9_223_372_036_854_775_808.0).contains(&t) {
        overflow(loc);
    }
    t as i64
}

pub fn str_concat(a: &Str, b: &Str) -> Str {
    let mut s = String::with_capacity(a.len() + b.len());
    s.push_str(a);
    s.push_str(b);
    Str::from(s)
}

/// `s * n` (JC-018): `s` repeated `n` times; `n <= 0` or an empty `s` gives
/// `""`. A result that overflows or can't be allocated is out of memory.
pub fn str_repeat(s: &Str, n: i64) -> Str {
    if n <= 0 || s.is_empty() {
        return Str::from(String::new());
    }
    let Some(total) = s.len().checked_mul(n as usize) else {
        out_of_memory();
    };
    let mut out = String::new();
    if out.try_reserve_exact(total).is_err() {
        out_of_memory();
    }
    for _ in 0..n {
        out.push_str(s);
    }
    Str::from(out)
}

// ----- lists -------------------------------------------------------------------

/// Ouro's `list[T]`: an immutable view (shared buffer, start offset, length)
/// onto a reference-counted array. Copying a list is an `Rc` increment, and
/// `rest` (the tail after the first element) is an `Rc` increment plus an
/// offset bump, so `case [x, *rest]` recursion is linear. There is no
/// mutation, so a view never needs to be materialized; building a new list
/// copies the elements it keeps.
pub struct List<T> {
    buf: Rc<[T]>,
    start: usize,
    len: usize,
}

impl<T> Clone for List<T> {
    fn clone(&self) -> Self {
        List {
            buf: self.buf.clone(),
            start: self.start,
            len: self.len,
        }
    }
}

impl<T: PartialEq> PartialEq for List<T> {
    fn eq(&self, other: &Self) -> bool {
        self.as_slice() == other.as_slice()
    }
}

impl<T: std::fmt::Debug> std::fmt::Debug for List<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_list().entries(self.as_slice().iter()).finish()
    }
}

impl<T> List<T> {
    fn from_rc(buf: Rc<[T]>) -> List<T> {
        let len = buf.len();
        List { buf, start: 0, len }
    }

    pub fn from_vec(v: Vec<T>) -> List<T> {
        List::from_rc(Rc::from(v))
    }

    /// `len(xs)`.
    pub fn len(&self) -> i64 {
        self.len as i64
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    pub fn as_slice(&self) -> &[T] {
        &self.buf[self.start..self.start + self.len]
    }

    /// Everything after the first `n` elements, sharing the buffer (empty
    /// when `n` is at least the length).
    pub fn skip(&self, n: usize) -> List<T> {
        let n = n.min(self.len);
        List {
            buf: self.buf.clone(),
            start: self.start + n,
            len: self.len - n,
        }
    }

    /// Everything after the first element, sharing the buffer.
    pub fn rest(&self) -> List<T> {
        self.skip(1)
    }

    /// The elements that dropping this list will free: the whole buffer
    /// (including any a `rest` view has skipped) when this is its last
    /// reference, and nothing when the buffer is shared. `Link::release`
    /// walks these so deep structures are freed without recursion.
    pub fn freed_on_drop(&self) -> &[T] {
        if Rc::strong_count(&self.buf) == 1 {
            &self.buf
        } else {
            &[]
        }
    }
}

impl<T: Clone> List<T> {
    /// `xs[i]`: `None` for a negative or too-large index (no Python-style
    /// negative indexing).
    pub fn get(&self, i: i64) -> Option<T> {
        usize::try_from(i)
            .ok()
            .and_then(|i| self.as_slice().get(i))
            .cloned()
    }

    /// `xs + ys`.
    pub fn concat(a: &List<T>, b: &List<T>) -> List<T> {
        if a.is_empty() {
            return b.clone();
        }
        if b.is_empty() {
            return a.clone();
        }
        a.as_slice()
            .iter()
            .chain(b.as_slice().iter())
            .cloned()
            .collect()
    }

    /// A new list of `f` applied to each element (the compiler's covariant
    /// coercions, such as `list[int]` to `list[int | None]`).
    pub fn map<U>(&self, f: impl FnMut(T) -> U) -> List<U> {
        self.as_slice().iter().cloned().map(f).collect()
    }
}

impl<T> FromIterator<T> for List<T> {
    fn from_iter<I: IntoIterator<Item = T>>(iter: I) -> List<T> {
        List::from_rc(iter.into_iter().collect())
    }
}

/// Goes through a list by value, cloning each element (an `Rc` increment
/// at most).
pub struct ListIter<T> {
    list: List<T>,
    next: usize,
}

impl<T: Clone> Iterator for ListIter<T> {
    type Item = T;

    fn next(&mut self) -> Option<T> {
        let x = self.list.as_slice().get(self.next)?.clone();
        self.next += 1;
        Some(x)
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        let n = self.list.len - self.next;
        (n, Some(n))
    }
}

impl<T: Clone> IntoIterator for List<T> {
    type Item = T;
    type IntoIter = ListIter<T>;

    fn into_iter(self) -> ListIter<T> {
        ListIter {
            list: self,
            next: 0,
        }
    }
}

/// `sum(xs)` on `list[int]`: `0` for an empty list; traps on overflow.
pub fn sum_int(xs: &List<i64>, loc: &Loc) -> i64 {
    xs.as_slice().iter().fold(0, |acc, &x| add(acc, x, loc))
}

/// `sum(xs)` on `list[float]`: `0.0` for an empty list. Uses the same
/// compensated (Neumaier) summation as Python 3.12's `sum`, so results
/// match Python's: `sum([0.1] * 10)` is `1.0`.
pub fn sum_float(xs: &List<f64>) -> f64 {
    let mut total = 0.0f64;
    let mut c = 0.0f64;
    for &x in xs.as_slice().iter() {
        let t = total + x;
        if total.abs() >= x.abs() {
            c += (total - t) + x;
        } else {
            c += (x - t) + total;
        }
        total = t;
    }
    // Keep the sign of a negative zero, and don't turn an infinite or
    // overflowed sum into `nan`.
    if c != 0.0 && c.is_finite() {
        total += c;
    }
    total
}

/// `x in xs`: the first element equal to `x` (`==`), in order. Never fails.
pub fn member<T: PartialEq>(x: &T, xs: &List<T>) -> bool {
    xs.as_slice().iter().any(|y| y == x)
}

/// `join(parts, sep)`: one allocation, no recursion.
pub fn join(parts: List<Str>, sep: Str) -> Str {
    let mut len = 0usize;
    for p in parts.as_slice().iter() {
        len += p.len();
    }
    len += sep.len() * parts.as_slice().len().saturating_sub(1);
    let mut out = String::with_capacity(len);
    for (i, p) in parts.as_slice().iter().enumerate() {
        if i > 0 {
            out.push_str(&sep);
        }
        out.push_str(p);
    }
    Str::from(out)
}

/// `chars(s)`: one single-code-point string per code point.
pub fn chars(s: Str) -> List<Str> {
    s.chars().map(|c| Str::from(c.to_string())).collect()
}

/// `split(s, sep)`: Python's `s.split(sep)`; an empty `sep` gives `chars(s)`.
pub fn split(s: Str, sep: Str) -> List<Str> {
    if sep.is_empty() {
        return chars(s);
    }
    s.split(&*sep).map(Str::from).collect()
}

/// `parse_int(s)`: optional sign, then ASCII digits only. `None` if it isn't
/// one or doesn't fit in an `int`.
pub fn parse_int(s: Str) -> Option<i64> {
    let digits = s.strip_prefix(['-', '+']).unwrap_or(&s);
    if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    s.parse::<i64>().ok()
}

/// `strip(s)`: removes leading and trailing Unicode `White_Space`. Unlike
/// Python it keeps the ASCII separators U+001C..U+001F.
pub fn strip(s: Str) -> Str {
    Str::from(s.trim())
}

/// `max(xs)`: `None` for an empty list. Like Python, the first element that
/// no later one is greater than (`>`), so `nan` behaves as it does there.
pub fn max<T: PartialOrd + Clone>(xs: &List<T>) -> Option<T> {
    let mut it = xs.as_slice().iter();
    let mut best = it.next()?;
    for x in it {
        if x > best {
            best = x;
        }
    }
    Some(best.clone())
}

/// `min(xs)`: `None` for an empty list; see [`max`].
pub fn min<T: PartialOrd + Clone>(xs: &List<T>) -> Option<T> {
    let mut it = xs.as_slice().iter();
    let mut best = it.next()?;
    for x in it {
        if x < best {
            best = x;
        }
    }
    Some(best.clone())
}

/// `max(a, b)`: `b` if `b > a`, else `a` (so a `nan` in either place keeps `a`).
pub fn max2<T: PartialOrd>(a: T, b: T) -> T {
    if b > a {
        b
    } else {
        a
    }
}

/// `min(a, b)`: `b` if `b < a`, else `a`; see [`max2`].
pub fn min2<T: PartialOrd>(a: T, b: T) -> T {
    if b < a {
        b
    } else {
        a
    }
}

/// `range(start, stop)`: `[start, start + 1, ..., stop - 1]`, empty when
/// `stop <= start`. A list too large for memory is an out-of-memory error.
pub fn range(start: i64, stop: i64) -> List<i64> {
    let len = (i128::from(stop) - i128::from(start)).max(0);
    if len > (isize::MAX as i128) / 8 {
        out_of_memory();
    }
    (start..stop).collect()
}

// ----- dates -------------------------------------------------------------------

/// A calendar date (proleptic Gregorian), years 1 to 9999. The fields are
/// in order of significance, so the derived ordering is chronological.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Date {
    year: i32,
    month: u8,
    day: u8,
}

fn days_in_month(year: i64, month: i64) -> i64 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        _ if year % 4 == 0 && (year % 100 != 0 || year % 400 == 0) => 29,
        _ => 28,
    }
}

impl Date {
    /// `Date.of(year, month, day)`: `None` unless it is a real date.
    pub fn of(year: i64, month: i64, day: i64) -> Option<Date> {
        if !(1..=9999).contains(&year) || !(1..=12).contains(&month) {
            return None;
        }
        if day < 1 || day > days_in_month(year, month) {
            return None;
        }
        Some(Date {
            year: year as i32,
            month: month as u8,
            day: day as u8,
        })
    }

    pub fn year(&self) -> i64 {
        i64::from(self.year)
    }

    pub fn month(&self) -> i64 {
        i64::from(self.month)
    }

    pub fn day(&self) -> i64 {
        i64::from(self.day)
    }

    /// Monday is 0 and Sunday is 6, as in Python's `date.weekday()`.
    pub fn weekday(&self) -> i64 {
        let (y, m, d) = (
            i64::from(self.year),
            i64::from(self.month),
            i64::from(self.day),
        );
        // Days since 1970-01-01 (Howard Hinnant's days_from_civil).
        let y = if m <= 2 { y - 1 } else { y };
        let era = y.div_euclid(400);
        let yoe = y - era * 400;
        let mp = (m + 9) % 12;
        let doy = (153 * mp + 2) / 5 + d - 1;
        let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
        let days = era * 146097 + doe - 719468;
        // 1970-01-01 was a Thursday (3).
        (days + 3).rem_euclid(7)
    }
}

// ----- formatting ------------------------------------------------------------

/// Python-style text for a value, as `print`, `str(...)` and f-strings show
/// it.
pub trait Show {
    fn show(&self, out: &mut String);
}

impl Show for i64 {
    fn show(&self, out: &mut String) {
        let _ = write!(out, "{self}");
    }
}

impl Show for bool {
    fn show(&self, out: &mut String) {
        out.push_str(if *self { "True" } else { "False" });
    }
}

impl Show for f64 {
    fn show(&self, out: &mut String) {
        format_float(*self, out);
    }
}

impl Show for Str {
    fn show(&self, out: &mut String) {
        out.push_str(self);
    }
}

impl Show for () {
    fn show(&self, out: &mut String) {
        out.push_str("None");
    }
}

impl<T: Show> Show for Option<T> {
    fn show(&self, out: &mut String) {
        match self {
            Some(v) => v.show(out),
            None => out.push_str("None"),
        }
    }
}

impl Show for Date {
    fn show(&self, out: &mut String) {
        let _ = write!(out, "{:04}-{:02}-{:02}", self.year, self.month, self.day);
    }
}

/// A checked f-string format spec `[<|>][0][width][,]` (JC-002). The
/// compiler has already resolved the default alignment and rejected every
/// combination Python would format differently.
pub struct Spec {
    /// Pad on the right (left-align) instead of on the left.
    pub left: bool,
    /// Pad with zeros between the sign and the digits.
    pub zero: bool,
    /// The minimum width in Unicode code points.
    pub width: u64,
    /// A comma every three digits (the value's text is an `int`'s).
    pub grouping: bool,
    /// Digits after the decimal point, used by [`show_spec_fixed`] (`.Nf`).
    pub precision: u32,
}

/// `{x:.Nf}`: a float rounded to `precision` decimals from its exact binary
/// value (ties to even), as Python does. `nan`/`inf` are lowercase.
pub fn show_spec_fixed(x: &f64, spec: &Spec, out: &mut String) {
    let text = if x.is_nan() {
        "nan".to_string()
    } else if x.is_infinite() {
        if *x < 0.0 { "-inf" } else { "inf" }.to_string()
    } else {
        format!("{:.*}", spec.precision as usize, x)
    };
    let len = text.chars().count() as u64;
    let pad = usize::try_from(spec.width.saturating_sub(len)).unwrap_or(usize::MAX);
    if out.try_reserve(pad.saturating_add(text.len())).is_err() {
        out_of_memory();
    }
    if !spec.left {
        out.extend(std::iter::repeat_n(' ', pad));
    }
    out.push_str(&text);
    if spec.left {
        out.extend(std::iter::repeat_n(' ', pad));
    }
}

/// `{x:spec}`: the value's text, grouped and padded exactly as Python's
/// `format(x, spec)` does for the subset [`Spec`] allows.
pub fn show_spec<T: Show + ?Sized>(x: &T, spec: &Spec, out: &mut String) {
    let mut text = String::new();
    x.show(&mut text);
    let (sign, digits) = match text.strip_prefix('-') {
        Some(d) => ("-", d),
        None => ("", text.as_str()),
    };
    let body = if spec.grouping {
        group_thousands(digits)
    } else {
        digits.to_string()
    };
    let len = (sign.len() + body.chars().count()) as u64;
    let pad = usize::try_from(spec.width.saturating_sub(len)).unwrap_or(usize::MAX);
    if out.try_reserve(pad.saturating_add(text.len() + 1)).is_err() {
        out_of_memory();
    }
    if spec.zero {
        out.push_str(sign);
        out.extend(std::iter::repeat_n('0', pad));
        out.push_str(&body);
    } else {
        if !spec.left {
            out.extend(std::iter::repeat_n(' ', pad));
        }
        out.push_str(sign);
        out.push_str(&body);
        if spec.left {
            out.extend(std::iter::repeat_n(' ', pad));
        }
    }
}

/// `"1234567"` -> `"1,234,567"`.
fn group_thousands(digits: &str) -> String {
    let mut out = String::with_capacity(digits.len() + digits.len() / 3);
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    out
}

/// A float the way Python's `repr` writes it: the shortest digits that read
/// back as the same value, in fixed notation when the decimal exponent is in
/// `-4..16` (`0.0001`, `1e+16`, `1.5e-05`), always with a `.0` or exponent.
pub fn format_float(x: f64, out: &mut String) {
    if x.is_nan() {
        out.push_str("nan");
        return;
    }
    if x.is_infinite() {
        out.push_str(if x < 0.0 { "-inf" } else { "inf" });
        return;
    }
    // Rust's `{:e}` gives the shortest round-trip digits: `-1.2345e4`.
    let sci = format!("{x:e}");
    let (mantissa, exp) = sci.split_once('e').expect("`{:e}` has an exponent");
    let exp: i32 = exp.parse().expect("exponent is an integer");
    let (neg, mantissa) = match mantissa.strip_prefix('-') {
        Some(m) => (true, m),
        None => (false, mantissa),
    };
    let digits: String = mantissa.chars().filter(|c| *c != '.').collect();
    if neg {
        out.push('-');
    }
    if (-4..16).contains(&exp) {
        let point = exp + 1; // digits before the decimal point
        if point <= 0 {
            out.push_str("0.");
            out.extend(std::iter::repeat_n('0', (-point) as usize));
            out.push_str(&digits);
        } else {
            let point = point as usize;
            if digits.len() <= point {
                out.push_str(&digits);
                out.extend(std::iter::repeat_n('0', point - digits.len()));
                out.push_str(".0");
            } else {
                out.push_str(&digits[..point]);
                out.push('.');
                out.push_str(&digits[point..]);
            }
        }
    } else {
        out.push_str(&digits[..1]);
        if digits.len() > 1 {
            out.push('.');
            out.push_str(&digits[1..]);
        }
        let _ = write!(
            out,
            "e{}{:02}",
            if exp < 0 { '-' } else { '+' },
            exp.unsigned_abs()
        );
    }
}

/// `str(x)`.
/// `len(s)`: the number of Unicode code points, as in Python.
pub fn str_len(s: &Str) -> i64 {
    s.chars().count() as i64
}

pub fn to_str<T: Show>(x: &T) -> Str {
    let mut s = String::new();
    x.show(&mut s);
    Str::from(s)
}

/// `print(a, b, ...)`: the values separated by spaces, then a newline.
pub fn print(args: &[&dyn Show]) {
    let mut s = String::new();
    for (i, a) in args.iter().enumerate() {
        if i > 0 {
            s.push(' ');
        }
        a.show(&mut s);
    }
    s.push('\n');
    // A closed pipe (`ouro run prog | head`) isn't the program's error.
    let _ = std::io::stdout().lock().write_all(s.as_bytes());
}

// ----- entry point -----------------------------------------------------------

/// The stack size for the thread that runs the Ouro `main`: deep non-tail
/// recursion is ordinary in Ouro.
pub const MAIN_STACK_SIZE: usize = 256 << 20;

/// What a program prints when its recursion uses up the stack. There is no
/// Ouro location: the fault happens in whatever function is deepest.
pub const STACK_OVERFLOW_MESSAGE: &str = "runtime error: stack overflow (recursion too deep)\n";

/// What a program prints when memory runs out.
pub const OUT_OF_MEMORY_MESSAGE: &str = "runtime error: out of memory\n";

/// Run the Ouro `main` on a thread with a large stack and wait for it.
///
/// Stack exhaustion on that thread prints [`STACK_OVERFLOW_MESSAGE`] and
/// exits with [`TRAP_EXIT_CODE`], like any other runtime error (see
/// [`stack_guard`]).
pub fn run_main(main: fn()) {
    // Safety net: if anything inside the program panics, report it as an
    // Ouro runtime error rather than with the implementation's own message.
    std::panic::set_hook(Box::new(|_| {
        let _ = std::io::stdout().flush();
        eprintln!("runtime error: the program stopped unexpectedly");
        std::process::exit(TRAP_EXIT_CODE);
    }));
    stack_guard::install();
    let child = std::thread::Builder::new()
        .name("main".into())
        .stack_size(MAIN_STACK_SIZE)
        .spawn(move || {
            stack_guard::enter_thread();
            main()
        });
    let ok = match child {
        Ok(handle) => handle.join().is_ok(),
        Err(_) => false,
    };
    let _ = std::io::stdout().flush();
    if !ok {
        eprintln!("runtime error: the program could not start or stopped unexpectedly");
        std::process::exit(TRAP_EXIT_CODE);
    }
}

// ----- out of memory -----------------------------------------------------------

/// The system allocator, except that a failed allocation is an Ouro runtime
/// error ([`OUT_OF_MEMORY_MESSAGE`], exit status [`TRAP_EXIT_CODE`]) instead
/// of the default abort with its own message.
pub struct Allocator;

#[cold]
#[inline(never)]
fn out_of_memory() -> ! {
    // Nothing here may allocate. `print` writes whole lines, so standard
    // output has nothing buffered to flush.
    let _ = std::io::stderr().write_all(OUT_OF_MEMORY_MESSAGE.as_bytes());
    std::process::exit(TRAP_EXIT_CODE)
}

// SAFETY: every method forwards to `System` unchanged; a null result never
// returns to the caller.
unsafe impl std::alloc::GlobalAlloc for Allocator {
    unsafe fn alloc(&self, layout: std::alloc::Layout) -> *mut u8 {
        let p = std::alloc::System.alloc(layout);
        if p.is_null() {
            out_of_memory();
        }
        p
    }

    unsafe fn alloc_zeroed(&self, layout: std::alloc::Layout) -> *mut u8 {
        let p = std::alloc::System.alloc_zeroed(layout);
        if p.is_null() {
            out_of_memory();
        }
        p
    }

    unsafe fn realloc(&self, ptr: *mut u8, layout: std::alloc::Layout, new: usize) -> *mut u8 {
        let p = std::alloc::System.realloc(ptr, layout, new);
        if p.is_null() {
            out_of_memory();
        }
        p
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: std::alloc::Layout) {
        std::alloc::System.dealloc(ptr, layout)
    }
}

#[global_allocator]
static ALLOCATOR: Allocator = Allocator;

// ----- stack overflow ------------------------------------------------------------

/// Turning stack exhaustion into an Ouro runtime error.
///
/// The Ouro `main` thread gets an alternate signal stack, and a `SIGSEGV`
/// / `SIGBUS` handler runs on it. If the faulting address is next to the
/// low end of that thread's stack (its guard page), the program prints
/// [`STACK_OVERFLOW_MESSAGE`] and exits with [`TRAP_EXIT_CODE`]. Any other
/// fault restores the default action and returns, so it happens again and
/// stops the program as it would have without the handler. Generated code is
/// compiled with stack probes, so an overflowing frame always touches the
/// guard page first.
///
/// Implemented for Linux on x86-64 and AArch64, with the few C declarations
/// it needs written out here so the runtime has no dependencies. Elsewhere
/// these are no-ops.
#[cfg(all(
    target_os = "linux",
    any(target_arch = "x86_64", target_arch = "aarch64")
))]
pub mod stack_guard {
    use std::sync::atomic::{AtomicUsize, Ordering};

    const SIGBUS: i32 = 7;
    const SIGSEGV: i32 = 11;
    const SA_SIGINFO: i32 = 4;
    const SA_ONSTACK: i32 = 0x0800_0000;
    const SIG_DFL: usize = 0;

    /// How close to the stack's low end a fault must be to count as an
    /// overflow. Far more than a guard page, far less than the stack.
    const WINDOW: usize = 1 << 20;
    /// The alternate signal stack the handler runs on.
    const ALT_STACK_SIZE: usize = 64 << 10;

    /// The C `struct sigaction` (glibc and musl, 64-bit Linux).
    #[repr(C)]
    struct SigAction {
        sa_sigaction: usize,
        sa_mask: [u64; 16],
        sa_flags: i32,
        sa_restorer: usize,
    }

    /// The start of the C `siginfo_t`, through `si_addr`.
    #[repr(C)]
    struct SigInfo {
        si_signo: i32,
        si_errno: i32,
        si_code: i32,
        _pad: i32,
        si_addr: usize,
    }

    /// The C `stack_t`.
    #[repr(C)]
    struct StackT {
        ss_sp: *mut u8,
        ss_flags: i32,
        ss_size: usize,
    }

    /// Room for a `pthread_attr_t` on any 64-bit Linux.
    #[repr(C, align(16))]
    struct PthreadAttr([u8; 128]);

    extern "C" {
        fn sigaction(signum: i32, act: *const SigAction, old: *mut SigAction) -> i32;
        fn sigaltstack(ss: *const StackT, old: *mut StackT) -> i32;
        fn write(fd: i32, buf: *const u8, count: usize) -> isize;
        fn _exit(status: i32) -> !;
        fn pthread_self() -> usize;
        fn pthread_getattr_np(thread: usize, attr: *mut PthreadAttr) -> i32;
        fn pthread_attr_getstack(
            attr: *const PthreadAttr,
            addr: *mut usize,
            size: *mut usize,
        ) -> i32;
        fn pthread_attr_destroy(attr: *mut PthreadAttr) -> i32;
    }

    /// The low end of the Ouro `main` thread's stack, or 0 before it starts.
    static STACK_LOW: AtomicUsize = AtomicUsize::new(0);

    fn action(handler: usize, flags: i32) -> SigAction {
        SigAction {
            sa_sigaction: handler,
            sa_mask: [0; 16],
            sa_flags: flags,
            sa_restorer: 0,
        }
    }

    extern "C" fn on_fault(sig: i32, info: *mut SigInfo, _context: *mut u8) {
        // Only async-signal-safe calls from here on.
        // SAFETY: the kernel passes a valid `siginfo_t` to an `SA_SIGINFO`
        // handler.
        let addr = unsafe { (*info).si_addr };
        let low = STACK_LOW.load(Ordering::Relaxed);
        if low != 0 && addr.abs_diff(low) < WINDOW {
            let msg = super::STACK_OVERFLOW_MESSAGE.as_bytes();
            // SAFETY: `write` and `_exit` are async-signal-safe.
            unsafe {
                write(2, msg.as_ptr(), msg.len());
                _exit(super::TRAP_EXIT_CODE);
            }
        }
        // Some other fault: let it happen again with the default action.
        let default = action(SIG_DFL, 0);
        // SAFETY: a valid `sigaction` struct.
        unsafe {
            sigaction(sig, &default, std::ptr::null_mut());
        }
    }

    /// Install the fault handler (process-wide).
    pub fn install() {
        let handler = action(on_fault as usize, SA_SIGINFO | SA_ONSTACK);
        for sig in [SIGSEGV, SIGBUS] {
            // SAFETY: a valid `sigaction` struct; the handler only makes
            // async-signal-safe calls.
            unsafe {
                sigaction(sig, &handler, std::ptr::null_mut());
            }
        }
    }

    /// Call first thing on the thread that runs the Ouro `main`: give it an
    /// alternate signal stack and record where its stack ends.
    pub fn enter_thread() {
        let alt: &'static mut [u8] = Box::leak(vec![0u8; ALT_STACK_SIZE].into_boxed_slice());
        let ss = StackT {
            ss_sp: alt.as_mut_ptr(),
            ss_flags: 0,
            ss_size: alt.len(),
        };
        // SAFETY: `alt` lives for the rest of the program.
        unsafe {
            sigaltstack(&ss, std::ptr::null_mut());
        }
        STACK_LOW.store(stack_low(), Ordering::Relaxed);
    }

    /// The lowest address of the current thread's stack.
    fn stack_low() -> usize {
        let mut attr = PthreadAttr([0; 128]);
        let (mut addr, mut size) = (0usize, 0usize);
        // SAFETY: `attr` has room for a `pthread_attr_t`, and is destroyed
        // only after a successful `pthread_getattr_np`.
        unsafe {
            if pthread_getattr_np(pthread_self(), &mut attr) == 0 {
                let ok = pthread_attr_getstack(&attr, &mut addr, &mut size) == 0;
                pthread_attr_destroy(&mut attr);
                if ok && addr != 0 {
                    return addr;
                }
            }
        }
        // Estimate from where the stack is now: near its top.
        let here = 0u8;
        (&here as *const u8 as usize).saturating_sub(super::MAIN_STACK_SIZE)
    }
}

#[cfg(not(all(
    target_os = "linux",
    any(target_arch = "x86_64", target_arch = "aarch64")
)))]
pub mod stack_guard {
    //! Not implemented on this platform: a stack overflow stops the
    //! program with the platform's own message.
    pub fn install() {}
    pub fn enter_thread() {}
}

#[cfg(test)]
mod tests {
    #[test]
    fn float_keys_put_every_nan_last() {
        let neg_nan = -f64::NAN;
        assert!(neg_nan.is_nan() && neg_nan.is_sign_negative());
        let mut xs = [1.0, neg_nan, f64::NEG_INFINITY, f64::NAN, -0.0, 0.0];
        xs.sort_by(super::Key::key_cmp);
        assert_eq!(xs[..4], [f64::NEG_INFINITY, -0.0, 0.0, 1.0]);
        assert!(xs[0].is_sign_negative() && xs[1].is_sign_negative());
        assert!(xs[4].is_nan() && xs[5].is_nan());
    }

    #[test]
    fn list_methods() {
        let xs = List::from_vec(vec![3i64, 1, 2]);
        let ok = |f: fn(i64) -> bool| move |x: i64| -> Result<bool, &'static str> { Ok(f(x)) };
        let doubled = list_map(&xs, &|x| Ok::<_, ()>(x * 2)).unwrap();
        assert_eq!(doubled.as_slice(), &[6, 2, 4]);
        let all_kept = list_filter(&xs, &ok(|_| true)).unwrap();
        assert_eq!(all_kept.as_slice(), &[3, 1, 2]);
        let big = list_filter(&xs, &ok(|x| x > 1)).unwrap();
        assert_eq!(big.as_slice(), &[3, 2]);
        let folded = list_fold(&xs, String::new(), &|acc, x| {
            Ok::<_, ()>(format!("{acc}{x}"))
        })
        .unwrap();
        assert_eq!(folded, "312");
        assert_eq!(list_find(&xs, &ok(|x| x < 3)), Ok(Some(1)));
        assert_eq!(list_find(&xs, &ok(|x| x > 9)), Ok(None));
        let empty: List<i64> = List::from_vec(vec![]);
        assert_eq!(list_any(&empty, &ok(|_| true)), Ok(false));
        assert_eq!(list_all(&empty, &ok(|_| false)), Ok(true));
        assert_eq!(list_sorted(&xs).as_slice(), &[1, 2, 3]);
    }

    #[test]
    fn list_methods_stop_at_the_first_error_or_answer() {
        let xs = List::from_vec(vec![1i64, 2, 3, 4]);
        let seen = std::cell::RefCell::new(Vec::new());
        let r = list_any(&xs, &|x| {
            seen.borrow_mut().push(x);
            if x == 3 {
                Err("boom")
            } else {
                Ok(x == 2)
            }
        });
        assert_eq!(r, Ok(true));
        assert_eq!(*seen.borrow(), vec![1, 2]);
        seen.borrow_mut().clear();
        let r = list_find(&xs, &|x| {
            seen.borrow_mut().push(x);
            if x == 2 {
                Err("boom")
            } else {
                Ok(false)
            }
        });
        assert_eq!(r, Err("boom"));
        assert_eq!(*seen.borrow(), vec![1, 2]);
        let r = list_map(&xs, &|x| if x == 3 { Err(x) } else { Ok(x) });
        assert_eq!(r.err(), Some(3));
    }

    #[test]
    fn sorting_is_stable_and_total() {
        let words = List::from_vec(
            vec!["bb", "a", "cc", "d"]
                .into_iter()
                .map(Str::from)
                .collect(),
        );
        let by_len = list_sorted_by(&words, &|w: Str| Ok::<_, ()>(w.len() as i64)).unwrap();
        let got: Vec<&str> = by_len.as_slice().iter().map(|s| &**s).collect();
        assert_eq!(got, vec!["a", "d", "bb", "cc"]);
        // Tuple keys compare item by item.
        let ns = List::from_vec(vec![(2i64, 1i64), (1, 5), (2, 0), (1, 2)]);
        let sorted = list_sorted_by(&ns, &|p: (i64, i64)| Ok::<_, ()>((p.0, -p.1))).unwrap();
        assert_eq!(sorted.as_slice(), &[(1, 5), (1, 2), (2, 1), (2, 0)]);
        // `-0.0` sorts before `0.0`, and `nan` after every number.
        let fs = List::from_vec(vec![f64::NAN, 1.0, 0.0, -0.0, f64::NEG_INFINITY]);
        let sorted = list_sorted(&fs);
        let s = sorted.as_slice();
        assert_eq!(s[0], f64::NEG_INFINITY);
        assert!(s[1] == 0.0 && s[1].is_sign_negative());
        assert!(s[2] == 0.0 && s[2].is_sign_positive());
        assert_eq!(s[3], 1.0);
        assert!(s[4].is_nan());
        // `key` runs once per element, in order, before sorting.
        let calls = std::cell::RefCell::new(Vec::new());
        let ns = List::from_vec(vec![3i64, 1, 2]);
        let _ = list_sorted_by(&ns, &|x| {
            calls.borrow_mut().push(x);
            Ok::<_, ()>(x)
        });
        assert_eq!(*calls.borrow(), vec![3, 1, 2]);
    }
    use super::*;

    fn f(x: f64) -> String {
        let mut s = String::new();
        format_float(x, &mut s);
        s
    }

    #[test]
    fn floats_like_python_repr() {
        assert_eq!(f(1.0), "1.0");
        assert_eq!(f(0.1), "0.1");
        assert_eq!(f(-2.5), "-2.5");
        assert_eq!(f(0.0), "0.0");
        assert_eq!(f(-0.0), "-0.0");
        assert_eq!(f(1e16), "1e+16");
        assert_eq!(f(1e15), "1000000000000000.0");
        assert_eq!(f(123456789.125), "123456789.125");
        assert_eq!(f(1.5e16), "1.5e+16");
        assert_eq!(f(0.0001), "0.0001");
        assert_eq!(f(0.00001), "1e-05");
        assert_eq!(f(1.5e-7), "1.5e-07");
        assert_eq!(f(1e100), "1e+100");
        assert_eq!(f(0.1 + 0.2), "0.30000000000000004");
        assert_eq!(f(9.223372036854776e18), "9.223372036854776e+18");
        assert_eq!(f(f64::INFINITY), "inf");
        assert_eq!(f(f64::NEG_INFINITY), "-inf");
        assert_eq!(f(f64::NAN), "nan");
        assert_eq!(f(5e-324), "5e-324");
        assert_eq!(f(1.7976931348623157e308), "1.7976931348623157e+308");
    }

    #[test]
    fn floor_semantics() {
        assert_eq!(floor_div(7, 2), Some(3));
        assert_eq!(floor_div(-7, 2), Some(-4));
        assert_eq!(floor_div(7, -2), Some(-4));
        assert_eq!(floor_div(-7, -2), Some(3));
        assert_eq!(floor_div(-6, 2), Some(-3));
        assert_eq!(floor_div(1, 0), None);
        assert_eq!(floor_div(i64::MIN, -1), None);
        let loc = Loc {
            file: "t.ouro",
            line: 1,
            col: 1,
        };
        assert_eq!(modulo(7, 3, &loc), 1);
        assert_eq!(modulo(-7, 3, &loc), 2);
        assert_eq!(modulo(7, -3, &loc), -2);
        assert_eq!(modulo(-7, -3, &loc), -1);
        assert_eq!(modulo(i64::MIN, -1, &loc), 0);
        assert_eq!(pow(2, 10, &loc), 1024);
        assert_eq!(pow(-1, 1 << 40, &loc), 1);
        assert_eq!(pow(0, 0, &loc), 1);
        assert_eq!(pow(-2, 63, &loc), i64::MIN);
    }

    #[test]
    fn show() {
        assert_eq!(&*to_str(&true), "True");
        assert_eq!(&*to_str(&Some(3i64)), "3");
        assert_eq!(&*to_str(&None::<i64>), "None");
        assert_eq!(&*to_str(&()), "None");
    }

    enum V {
        I(i64),
        F(f64),
        S(&'static str),
    }

    #[test]
    fn dates() {
        let d = Date::of(2026, 2, 14).unwrap();
        assert_eq!((d.year(), d.month(), d.day()), (2026, 2, 14));
        assert!(Date::of(2026, 2, 29).is_none());
        assert!(Date::of(2024, 2, 29).is_some());
        assert!(Date::of(1900, 2, 29).is_none());
        assert!(Date::of(2000, 2, 29).is_some());
        assert!(Date::of(2026, 13, 1).is_none());
        assert!(Date::of(2026, 4, 31).is_none());
        assert!(Date::of(0, 1, 1).is_none());
        assert!(d < Date::of(2026, 3, 1).unwrap());
        assert!(d < Date::of(2027, 1, 1).unwrap());
        let mut out = String::new();
        Date::of(5, 1, 2).unwrap().show(&mut out);
        assert_eq!(out, "0005-01-02");
    }

    #[test]
    fn show_spec_matches_python() {
        let cases: &[(V, bool, bool, u64, bool, &str)] = &include!("show_spec_cases.in");
        for (v, left, zero, width, grouping, want) in cases {
            let spec = Spec {
                left: *left,
                zero: *zero,
                width: *width,
                grouping: *grouping,
                precision: 0,
            };
            let mut got = String::new();
            match v {
                V::I(n) => show_spec(n, &spec, &mut got),
                V::F(x) => show_spec(x, &spec, &mut got),
                V::S(s) => show_spec(&Str::from(*s), &spec, &mut got),
            }
            assert_eq!(
                &got, want,
                "left={left} zero={zero} width={width} grouping={grouping}"
            );
        }
    }

    #[test]
    fn lists() {
        let xs: List<i64> = List::from_vec(vec![3, 1, 4]);
        assert_eq!(xs.len(), 3);
        assert_eq!(xs.get(0), Some(3));
        assert_eq!(xs.get(2), Some(4));
        assert_eq!(xs.get(3), None);
        assert_eq!(xs.get(-1), None);
        assert_eq!(xs.get(i64::MIN), None);
        let ys = List::concat(&xs, &List::from_vec(vec![1, 5]));
        assert_eq!(ys.as_slice(), &[3, 1, 4, 1, 5]);
        assert_eq!(
            ys.clone().into_iter().collect::<Vec<_>>(),
            vec![3, 1, 4, 1, 5]
        );
        assert_eq!(xs.map(Some).as_slice(), &[Some(3), Some(1), Some(4)]);
        assert!(xs == List::from_vec(vec![3, 1, 4]) && xs != ys);
        assert_eq!(max(&ys), Some(5));
        assert_eq!(min(&ys), Some(1));
        assert_eq!(max(&List::<i64>::from_vec(vec![])), None);
        let words: List<Str> = ["b", "a", "c"].iter().map(|s| Str::from(*s)).collect();
        assert_eq!(max(&words).as_deref(), Some("c"));
        assert_eq!(min(&words).as_deref(), Some("a"));
        assert_eq!(range(0, 4).as_slice(), &[0, 1, 2, 3]);
        assert_eq!(range(2, 2).len(), 0);
        assert_eq!(range(5, 2).len(), 0);
        assert_eq!(range(i64::MAX - 1, i64::MAX).as_slice(), &[i64::MAX - 1]);
        let loc = Loc {
            file: "t.ouro",
            line: 1,
            col: 1,
        };
        assert_eq!(sum_int(&ys, &loc), 14);
        assert_eq!(sum_int(&List::from_vec(vec![]), &loc), 0);
    }

    #[test]
    fn float_sum_and_extremes_match_python() {
        let l = |v: &[f64]| List::from_vec(v.to_vec());
        assert_eq!(sum_float(&l(&[])), 0.0);
        assert_eq!(sum_float(&l(&[0.1; 10])), 1.0);
        assert_eq!(sum_float(&l(&[0.1, 0.2])), 0.30000000000000004);
        assert_eq!(sum_float(&l(&[1e100, 1.0, -1e100])), 1.0);
        assert_eq!(sum_float(&l(&[f64::INFINITY, 1.0])), f64::INFINITY);
        assert!(sum_float(&l(&[f64::INFINITY, f64::NEG_INFINITY])).is_nan());
        // Python: max([1.0, nan]) is 1.0, max([nan, 1.0]) is nan.
        assert_eq!(max(&l(&[1.0, f64::NAN])), Some(1.0));
        assert!(max(&l(&[f64::NAN, 1.0])).unwrap().is_nan());
    }

    #[test]
    fn str_len_counts_code_points() {
        assert_eq!(str_len(&Str::from("")), 0);
        assert_eq!(str_len(&Str::from("abc")), 3);
        assert_eq!(str_len(&Str::from("héllo")), 5);
        assert_eq!(str_len(&Str::from("日本")), 2);
        assert_eq!(str_len(&Str::from("👍🏽")), 2);
    }
}

/// Keeps optionals flat inside generic code. `T | None` is `Option<T>`, so at
/// an optional `T` it would nest; `canon` turns the nested `Some(None)` into
/// `None` (and `Some(())` into `None` when `T` is `None`), so equal values
/// have equal representations. Every Ouro type implements it; only
/// `Option<T>` and `()` change anything.
pub trait Nullable: Sized {
    fn canon(o: Option<Self>) -> Option<Self> {
        o
    }
}

impl Nullable for i64 {}
impl Nullable for bool {}
impl Nullable for f64 {}
impl Nullable for Str {}
impl Nullable for Date {}
impl<T> Nullable for List<T> {}
impl Nullable for () {
    fn canon(_: Option<()>) -> Option<()> {
        None
    }
}
impl<T> Nullable for Option<T> {
    fn canon(o: Option<Option<T>>) -> Option<Option<T>> {
        match o {
            Some(None) => None,
            o => o,
        }
    }
}

macro_rules! nullable_tuples {
    ($(($($t:ident),+))+) => { $(impl<$($t),+> Nullable for ($($t,)+) {})+ };
}
nullable_tuples! { (A) (A, B) (A, B, C) (A, B, C, D) (A, B, C, D, E) (A, B, C, D, E, F) (A, B, C, D, E, F, G) (A, B, C, D, E, F, G, H) (A, B, C, D, E, F, G, H, I) (A, B, C, D, E, F, G, H, I, J) (A, B, C, D, E, F, G, H, I, J, K) (A, B, C, D, E, F, G, H, I, J, K, L) }

// ----- functions -------------------------------------------------------------

/// A function value: `Func<dyn Fn(A, B) -> Result<R, crate::__Raised>>`.
/// Every function value returns a `Result`, whatever it raises. Cloning is an
/// `Rc` increment.
pub struct Func<F: ?Sized>(pub Rc<F>);

impl<F: ?Sized> Clone for Func<F> {
    fn clone(&self) -> Self {
        Func(self.0.clone())
    }
}

impl<F: ?Sized> Nullable for Func<F> {}

/// Sort-key order: total, so a sort never fails.
pub trait Key {
    fn key_cmp(&self, other: &Self) -> std::cmp::Ordering;
}

impl Key for i64 {
    fn key_cmp(&self, o: &Self) -> std::cmp::Ordering {
        self.cmp(o)
    }
}

/// IEEE total order (`-0.0` before `0.0`), except that every `nan` sorts
/// after every number whatever its sign bit. `total_cmp` alone puts a
/// negative `nan` (from `-x`, or `inf - inf` on x86) before `-inf`.
impl Key for f64 {
    fn key_cmp(&self, o: &Self) -> std::cmp::Ordering {
        match (self.is_nan(), o.is_nan()) {
            (true, true) => std::cmp::Ordering::Equal,
            (true, false) => std::cmp::Ordering::Greater,
            (false, true) => std::cmp::Ordering::Less,
            (false, false) => self.total_cmp(o),
        }
    }
}

impl Key for Str {
    fn key_cmp(&self, o: &Self) -> std::cmp::Ordering {
        (**self).cmp(&**o)
    }
}

impl Key for Date {
    fn key_cmp(&self, o: &Self) -> std::cmp::Ordering {
        self.cmp(o)
    }
}

macro_rules! key_tuples {
    ($(($($t:ident $i:tt),+))+) => {
        $(impl<$($t: Key),+> Key for ($($t,)+) {
            fn key_cmp(&self, o: &Self) -> std::cmp::Ordering {
                std::cmp::Ordering::Equal$(.then_with(|| self.$i.key_cmp(&o.$i)))+
            }
        })+
    };
}
key_tuples! {
    (A 0)
    (A 0, B 1)
    (A 0, B 1, C 2)
    (A 0, B 1, C 2, D 3)
    (A 0, B 1, C 2, D 3, E 4)
    (A 0, B 1, C 2, D 3, E 4, F 5)
    (A 0, B 1, C 2, D 3, E 4, F 5, G 6)
    (A 0, B 1, C 2, D 3, E 4, F 5, G 6, H 7)
    (A 0, B 1, C 2, D 3, E 4, F 5, G 6, H 7, I 8)
    (A 0, B 1, C 2, D 3, E 4, F 5, G 6, H 7, I 8, J 9)
    (A 0, B 1, C 2, D 3, E 4, F 5, G 6, H 7, I 8, J 9, K 10)
    (A 0, B 1, C 2, D 3, E 4, F 5, G 6, H 7, I 8, J 9, K 10, L 11)
}

/// `xs.map(f)`: `f` runs on each element in order; its first error stops the
/// method.
pub fn list_map<T: Clone, U, E>(xs: &List<T>, f: &dyn Fn(T) -> Result<U, E>) -> Result<List<U>, E> {
    let mut out = Vec::with_capacity(xs.as_slice().len());
    for x in xs.as_slice() {
        out.push(f(x.clone())?);
    }
    Ok(List::from_vec(out))
}

/// `xs.filter(f)`. A list that keeps every element is shared, not copied.
pub fn list_filter<T: Clone, E>(
    xs: &List<T>,
    f: &dyn Fn(T) -> Result<bool, E>,
) -> Result<List<T>, E> {
    let mut out = Vec::new();
    for x in xs.as_slice() {
        if f(x.clone())? {
            out.push(x.clone());
        }
    }
    if out.len() == xs.as_slice().len() {
        return Ok(xs.clone());
    }
    Ok(List::from_vec(out))
}

/// `xs.fold(init, f)`: `f(acc, x)` for each element in order.
pub fn list_fold<T: Clone, A, E>(
    xs: &List<T>,
    init: A,
    f: &dyn Fn(A, T) -> Result<A, E>,
) -> Result<A, E> {
    let mut acc = init;
    for x in xs.as_slice() {
        acc = f(acc, x.clone())?;
    }
    Ok(acc)
}

/// `xs.any(f)`: stops at the first element `f` accepts.
pub fn list_any<T: Clone, E>(xs: &List<T>, f: &dyn Fn(T) -> Result<bool, E>) -> Result<bool, E> {
    for x in xs.as_slice() {
        if f(x.clone())? {
            return Ok(true);
        }
    }
    Ok(false)
}

/// `xs.all(f)`: stops at the first element `f` rejects.
pub fn list_all<T: Clone, E>(xs: &List<T>, f: &dyn Fn(T) -> Result<bool, E>) -> Result<bool, E> {
    for x in xs.as_slice() {
        if !f(x.clone())? {
            return Ok(false);
        }
    }
    Ok(true)
}

/// `xs.find(f)`: the first element `f` accepts.
pub fn list_find<T: Clone, E>(
    xs: &List<T>,
    f: &dyn Fn(T) -> Result<bool, E>,
) -> Result<Option<T>, E> {
    for x in xs.as_slice() {
        if f(x.clone())? {
            return Ok(Some(x.clone()));
        }
    }
    Ok(None)
}

/// `xs.sorted()`: a stable sort of the elements themselves.
pub fn list_sorted<T: Clone + Key>(xs: &List<T>) -> List<T> {
    let mut v: Vec<T> = xs.as_slice().to_vec();
    v.sort_by(|a, b| a.key_cmp(b));
    List::from_vec(v)
}

/// `xs.sorted(key=f)`: `f` runs once per element, in order, before the
/// stable sort.
pub fn list_sorted_by<T: Clone, K: Key, E>(
    xs: &List<T>,
    key: &dyn Fn(T) -> Result<K, E>,
) -> Result<List<T>, E> {
    let mut keyed: Vec<(K, T)> = Vec::with_capacity(xs.as_slice().len());
    for x in xs.as_slice() {
        keyed.push((key(x.clone())?, x.clone()));
    }
    keyed.sort_by(|a, b| a.0.key_cmp(&b.0));
    Ok(keyed.into_iter().map(|(_, x)| x).collect())
}

/// The `Rc` inside a generated recursive enum or record. It never drops
/// its contents by itself: the owning wrapper's `Drop` calls [`Link::release`],
/// which frees a chain of same-type values in a loop instead of recursing, so
/// freeing a long linked structure uses constant stack.
pub struct Link<D>(std::mem::ManuallyDrop<Rc<D>>);

impl<D> Link<D> {
    pub fn new(d: D) -> Link<D> {
        Link(std::mem::ManuallyDrop::new(Rc::new(d)))
    }

    /// A new reference to the same value.
    pub fn rc(&self) -> Rc<D> {
        Rc::clone(&self.0)
    }

    /// Gives up this reference; call it only from the owner's `Drop`. If it
    /// was the last one, `children` pushes a reference to every same-type
    /// value held directly inside, and those are freed in turn, each only if
    /// that was its last reference too.
    pub fn release(&mut self, children: impl Fn(&D, &mut Vec<Rc<D>>)) {
        // SAFETY: the owner is being dropped, so `self.0` is never used again.
        let first = unsafe { std::mem::ManuallyDrop::take(&mut self.0) };
        let mut stack: Vec<Rc<D>> = Vec::new();
        let mut next = Some(first);
        while let Some(rc) = next.take().or_else(|| stack.pop()) {
            if let Ok(d) = Rc::try_unwrap(rc) {
                children(&d, &mut stack);
            }
        }
    }
}

/// Pending frees for types that hold each other (A holds B holds A): each
/// item frees one value and may push more.
#[derive(Default)]
pub struct Work(Vec<WorkItem>);

/// One pending free in a [`Work`] list.
pub type WorkItem = Box<dyn FnOnce(&mut Work)>;

impl Work {
    pub fn push(&mut self, item: WorkItem) {
        self.0.push(item);
    }
}

impl<D> Link<D> {
    /// Like [`Link::release`], for a group of types that hold each other.
    /// `reap` frees one value if the given reference was the last, pushing
    /// closures for the group's values held inside it onto the worklist.
    pub fn release_group(&mut self, reap: fn(Rc<D>, &mut Work)) {
        // SAFETY: the owner is being dropped, so `self.0` is never used again.
        let first = unsafe { std::mem::ManuallyDrop::take(&mut self.0) };
        let mut work = Work::default();
        reap(first, &mut work);
        while let Some(item) = work.0.pop() {
            item(&mut work);
        }
    }
}

impl<D> Clone for Link<D> {
    fn clone(&self) -> Self {
        Link(std::mem::ManuallyDrop::new(Rc::clone(&self.0)))
    }
}

impl<D> std::ops::Deref for Link<D> {
    type Target = D;
    fn deref(&self) -> &D {
        &self.0
    }
}

impl<D: PartialEq> PartialEq for Link<D> {
    fn eq(&self, other: &Self) -> bool {
        **self == **other
    }
}
