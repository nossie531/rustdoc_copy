//! Modules for documentation.

cfg_select! {
    all(feature = "from_rs", feature = "doc_on") => {
        pub mod error_by_macro_visibility {
            #![doc = include_str!("error_by_macro_visibility.md")]
        }
        pub mod wrong_reference_by_keywords {
            #![doc = include_str!("wrong_reference_by_keywords.md")]
        }
    }
    _ => {}
}
