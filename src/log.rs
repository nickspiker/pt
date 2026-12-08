//! PT's words to its host's log: a message template as plain text, and every value beside it typed, so a number is never turned into text on its way to storage.
//! PT writes no log of its own: the host installs a sink once ([`set_sink`]), and until it does every line is dropped.
//! The value types are the ones the host's own `logf!` captures with, so one vocabulary serves both.

use std::sync::OnceLock;

/// One captured log value, typed.
pub enum LogValue {
    U(u128),
    I(i128),
    F(f64),
    B(bool),
    T(String),
    Addr(std::net::SocketAddr),
    /// A version component, kept apart from a plain integer.
    Z(u128),
}

/// Capture wrapper for `logf!` arguments.
/// The inherent impl (numbers, bools, addresses) outranks the [`CapDisplay`] blanket at method resolution, so typed capture is automatic and everything else becomes text.
pub struct Cap<T>(pub T);

/// Lowest-priority capture: anything `Display` becomes text.
/// Implemented on `&Cap<T>` so the typed inherent impl on `Cap<&T>` wins the method probe without ambiguity.
pub trait CapDisplay {
    fn cap(self) -> LogValue;
}
impl<T: std::fmt::Display> CapDisplay for &Cap<T> {
    fn cap(self) -> LogValue {
        LogValue::T(self.0.to_string())
    }
}

/// Typed capture, one impl per primitive, under ONE generic inherent impl on [`Cap`] so integer-literal inference resolves.
pub trait CapPrim: Copy {
    fn to_log(self) -> LogValue;
}
macro_rules! cap_prim {
    ($($t:ty => $variant:ident as $conv:ty),* $(,)?) => {
        $(impl CapPrim for $t {
            fn to_log(self) -> LogValue { LogValue::$variant(self as $conv) }
        })*
    };
}
cap_prim! {
    u8 => U as u128, u16 => U as u128, u32 => U as u128, u64 => U as u128, u128 => U as u128, usize => U as u128,
    i8 => I as i128, i16 => I as i128, i32 => I as i128, i64 => I as i128, i128 => I as i128, isize => I as i128,
    f32 => F as f64, f64 => F as f64,
}
impl CapPrim for bool {
    fn to_log(self) -> LogValue {
        LogValue::B(self)
    }
}
impl CapPrim for std::net::SocketAddr {
    fn to_log(self) -> LogValue {
        LogValue::Addr(self)
    }
}
impl<T: CapPrim> Cap<&T> {
    pub fn cap(self) -> LogValue {
        (*self.0).to_log()
    }
}

/// Where a line goes: the template and its values.
pub type Sink = fn(&str, Vec<LogValue>);

static SINK: OnceLock<Sink> = OnceLock::new();

/// The host names its log, once; a second call changes nothing.
pub fn set_sink(sink: Sink) {
    SINK.get_or_init(|| sink);
}

/// One line to the host's log, or nowhere when the host named none.
pub fn emit(template: &str, vals: Vec<LogValue>) {
    if let Some(sink) = SINK.get() {
        sink(template, vals);
    }
}

/// A `format!`-shaped line to the host's log: `logf!("RX {} bytes from {}", n, addr)` hands over the template as text and `n`, `addr` as typed values.
#[macro_export]
macro_rules! logf {
    ($fmt:expr $(, $arg:expr)* $(,)?) => {{
        #[allow(unused_imports)]
        use $crate::log::CapDisplay as _;
        $crate::log::emit($fmt, vec![$($crate::log::Cap(&$arg).cap()),*]);
    }};
}
