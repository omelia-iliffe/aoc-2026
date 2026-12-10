pub mod template;

// Use this file to add helper functions and additional modules.

/// Like `dbg!`, but prints byte slices as ASCII (non-ASCII bytes are escaped as `\xNN`).
/// Accepts anything that is `AsRef<[u8]>` and returns the value.
#[macro_export]
macro_rules! dbg_ascii {
    ($val:expr $(,)?) => {
        match $val {
            tmp => {
                ::std::eprintln!(
                    "[{}:{}:{}] {} = b\"{}\"",
                    ::std::file!(),
                    ::std::line!(),
                    ::std::column!(),
                    ::std::stringify!($val),
                    ::std::convert::AsRef::<[u8]>::as_ref(&tmp).escape_ascii()
                );
                tmp
            }
        }
    };
    ($($val:expr),+ $(,)?) => {
        ($($crate::dbg_ascii!($val)),+,)
    };
}
