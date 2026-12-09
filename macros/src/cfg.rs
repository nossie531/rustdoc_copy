//! Crate's configurations.

/// For feature gate `doc_on`.
macro_rules! doc_on {
    ($tc:block else $fc:block) => {
        cfg_select! {
            feature = "doc_on" => {
                $tc
            }
            _ => {
                $fc
            }
        }
    };
    ($($tt:tt)*) => {
        cfg_select! {
            feature = "doc_on" => {
                $($tt)*
            }
            _ => {}
        }
    };
}

/// For feature gate `from_md`.
macro_rules! from_md {
    ($($tt:tt)*) => {
        cfg_select! {
            feature = "from_md" => {
                $($tt)*
            }
            _ => {}
        }
    };
}

/// For feature gate `from_rs`.
macro_rules! from_rs {
    ($($tt:tt)*) => {
        cfg_select! {
            feature = "from_rs" => {
                $($tt)*
            }
            _ => {}
        }
    };
}

pub(crate) use doc_on;
pub(crate) use from_md;
pub(crate) use from_rs;
