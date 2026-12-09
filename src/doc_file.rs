//! Provider of [`doc_file`][crate::doc_file].

#![doc(hidden)]

/// Include Markdown file as given name module.
///
/// # Examples
///
/// \- `README.md`
///
/// ````text
/// # my_crate
///
/// This crate is ...
///
/// ## Examples
///
/// ```rust
/// assert_eq!(my_crate::some_func(), 42);
/// ```
/// ````
///
/// \- `src/lib.rs`
///
/// ```rust, ignore
/// //! Welcome to my crate API document.
/// //!
/// //! <!-- `README.md` parts begin -->
/// #![doc = doc::sub::examples::all!()]
/// //! <!-- `README.md` parts end -->
///
/// // Imports documents.
/// rustdoc_copy::doc_file!(doc, "README.md#");
///
/// pub fn some_func() -> i32 {
///     42
/// }
/// ```
///
/// ## File path
///
/// Argument file path is relative path from the crate root directory.
///
/// Note, this behavior is different from [`include_str`] which uses
/// relative path from calling file.
///
/// ## Fragment key
///
/// You can specify a fragment key after the file path.
///
/// - If the key is not specified, all document is included.
/// - If the key is `#`, first level 1 section is included.
/// - If the key is `#some-id`, the fragment section is included.
///
/// ## Heading Level adjust
///
/// Heading level adjust works with [fragment key](#fragment-key).\
/// This adjusts target heading of fragment key to level 1.\
/// And adjust levels of subsequent headings relative to it.
///
/// ## Link copy guard
///
/// This mechanism is primarily designed for `README.md`.
///
/// - `copy_guard` argument prevents to copy URLs under the argument value.
/// - `{ver}` in `copy_guard` is replaced version of compiled crate.
/// - If there are no copy guard target link in Markdown,
///   a compile-time warning occurs.
///
/// As a result, the following is achieved.
///
/// - Writing links to `docs.rs` in `README.md`.
/// - Reusing links as Rustdoc API Links
/// - If linked target Rust item is removed, Rustdoc warning occurs.
/// - If linked target version becomes outdated, Rustc warning occurs.
///
/// For example, arrange the files as follows.
///
/// \- `README.md`
///
/// ```text
/// # my_crate
///
/// Welcome to my crate.
///
/// This crate has only one function [`my_func`].
///
/// [`my_func`]: https://docs.rs/my_crate/0.3.0/my_crate/fn.my_func.html
/// ```
///
/// \- `Cargo.toml`
///
/// ```text
/// [package]
/// name = "my_crate"
/// version = "0.3.0"
/// edition = "2024"
///
/// [dependencies]
/// rustdoc_copy = "x.x.x"
/// ```
///
/// \- `src/lib.rs`
///
/// ```rust, ignore
/// //! Welcome to my crate API document.
/// //!
/// //! <!-- `README.md` parts begin -->
/// #![doc = doc::all!()]
/// //! <!-- `README.md` parts end -->
///
/// // Imports documents.
/// rustdoc_copy::doc_file!(doc, "README.md", "https://docs.rs/my_crate/{ver}/");
///
/// pub fn do_etc() {
///     // ... //
/// }
/// ```
#[macro_export]
macro_rules! doc_file {
    ($id:ident, $path:literal) => {
        $crate::rustdoc_copy_macro::doc_file!($id, $path);
    };
    ($id:ident, $path:literal, $copy_guard:literal) => {
        $crate::rustdoc_copy_macro::doc_file!($id, $path, $copy_guard);
    };
}
