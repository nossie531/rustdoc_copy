# rustdoc_copy

Rustdoc comment copy helper.

_The author of this crate is not good at English._  
_Forgive me if the document is hard to read._

## Core items

- [`doc_file`] - Copy rustdoc comment from Markdown file.
- [`doc_share`] - Copy rustdoc comment from other rustdoc comment.
- [`doc_on_only`] - Stop documentation for build speed.

## Features

All features are enabled by default.

- `from_md` - Enable [`doc_file`].
- `from_rs` - Enable [`doc_share`].
- `doc_on` - Enable documentation of items with [`doc_on_only`].

## Highlights

😊 Pros

- [Document path][p1] supports partial copy in various methods.
- [Link adjustments][p2] prevents broken links in various situations.
- [`doc_file`] supports heading level adjusting.

[p1]: #document-path
[p2]: #link-adjustments

🤔 Cons

- [No file update detecting at IDE][c1] (expecting future Rust).
- [No root document sharing][c2] (expecting future Rust).
- [Some mysterious troubles][c3] (maybe not a big deal).

[c1]: #no-file-update-detecting-at-ide
[c2]: #no-root-document-sharing
[c3]: #some-mysterious-troubles

## Examples

### Simple copy

```rust
use rustdoc_copy::prelude::*;

/// This is my function.
#[doc_share(doc)]
pub fn my_func() {
    println!("`my_func` is called.");
}

#[doc = doc::all!()]
pub fn my_func_alias() {
    my_func();
}
```

### Partial copy

```rust
use rustdoc_copy::prelude::*;

/// This is my function.
/// 
/// # Some Notes
/// 
/// Message print only.
#[doc_share(doc)]
pub fn my_func() {
    println!("`my_func` is called.");
}

/// This is my function alias.
#[doc = doc::sub::some_notes::all!()]
pub fn my_func_alias() {
    my_func();
}
```

### With members

```rust
use rustdoc_copy::prelude::*;

/// This is my struct.
#[doc_share(doc)]
pub struct MyStruct {
    /// Field 1.
    pub field1: i32,
    /// Field 2.
    pub field2: i32,
}

#[doc_share(doc_impl)]
impl MyStruct {
    /// Method 1.
    fn method1(&self) {}
    /// Method 2.
    fn method2(&self) {}
}

#[doc = doc::base::all!()]
pub struct MyStructAlias {
    #[doc = doc::side::field1::all!()]
    pub field1: i32,
    #[doc = doc::side::field2::all!()]
    pub field2: i32,
}

impl MyStructAlias {
    #[doc = doc_impl::side::method1::all!()]
    fn method1(&self) {}
    #[doc = doc_impl::side::method2::all!()]
    fn method2(&self) {}
}
```

### File copy

\- `src/lib.rs`

```rust, ignore
//! Welcome to my crate API document.
#![doc = doc::sub::examples::all!()]

doc_file!(doc, "README.md#");

use rustdoc_copy::prelude::*;

pub fn some_func() -> i32 {
    42
}
```

\- `README.md`

````text
# my_crate

This crate is ...

## Examples

```rust
use my_crate::some_func;

assert_eq!(some_func(), 42);
```
````

## Tips

### Document path

Partial document is specified by path with following components.

1. **Root module**

   Select root by first argument of [`doc_share`] and [`doc_file`].

2. **Fragment key**

   Select fragment key after file path ([`doc_file`] only).

   See "[Fragment key][doc_file#fragment-key]" section in [`doc_file`]
   for more details.

3. **Item module**

   Select Rust item in target root or fragment.

   | ID                                   | Description        |
   | --                                   | --                 |
   | <em>No selection</em>                | For no member item |
   | <code>base</code>                    | Base item          |
   | <code>side::<var>member</var></code> | Member item        |

4. **Section module**

   Select subsection _recursively_ in target Rust item.

   | ID                                   | Description   |
   | --                                   | --            |
   | <em>No selection</em>                | Root section  |
   | <code>sub::<var>section</var></code> | Named section |

5. **Parts macro**

   Select block parts in target section.

   | ID      | Description                                   |
   | --      | --                                            |
   | `head!` | First block (Mrakdown heading fits this part) |
   | `body!` | Contents blocks                               |
   | `defs!` | Definitions (Root only)                       |
   | `subs!` | All sub sections                              |
   | `top!`  | `head!` + `body!`                             |
   | `all!`  | `top!` + `subs!` + `defs!`                    |

### Title ID

Section identification by title has two subtly different styles.

- _**Common rule**_

  - All uppercase characters are converted to lowercase.
  - Special characters like punctuation and Emoji are ignored.

- **Global style**

  - This style is used in fragment key in [`doc_file`].
  - This style follows heading anchor rule of GFM.
  - Spaces in the titles are replaced into hyphen ('`-`').
  - Sequential numbers are used if same titles exist in the one document.

- **Local style**
  
  - This style is used in section ID in [document path](#document-path).
  - This style follows naming rule of Rust module.
  - Spaces in the titles are replaced into underscore ('`_`').
  - Sequential numbers are used if same title exists in sibling sections.
  - Long ID or path can shorten with `use` and `as` keywords.

### Link adjustments

To prevent broken links, following mechanisms are supported.

- **Link embedding**

  In case of partial copy, reference style link is converted to inline style.

  (In contrast, footnotes are not adjusted. Because they lack embedding ability.
  So, use `defs!` macro instead.)

- **Copy guard**

  In case of situations like API links at `README.md`, copy guard is supported.

  See ["Link copy guard"][doc_file#link-copy-guard] section in [`doc_file`]
  document for more detail.

## Troubleshooting

### No file update detecting at IDE

At `doc_file`, argument file is not tracked on real time from IDE. Therefore,
error detection and autocompletion at IDE is based on old Markdown headings.
This state will remain until rebuild. (I wonder this issue will be resolved
by [`proc_macro::tracked::path`][ptp] in the future.)

[ptp]: https://doc.rust-lang.org/proc_macro/tracked/fn.path.html

### No root document sharing

At `doc_share`, root documents of Rust files are not supported. This is because
notation like `#![doc_share(doc)]` are not supported. (I wonder this issue will
be resolved by [inner macro attribute][rust_issues_54726] in the future.)

[rust_issues_54726]: https://github.com/rust-lang/rust/issues/54726

### Some mysterious troubles

Following troubles maybe a bit tough.

- [Error by macro visibility][docs::error_by_macro_visibility]
- [Wrong reference by keywords][docs::wrong_reference_by_keywords]

## History

See [CHANGELOG](CHANGELOG.md).

<!-- links -->

[`doc_share`]: https://docs.rs/rustdoc_copy/0.3.0/rustdoc_copy/attr.doc_share.html
[`doc_file`]: https://docs.rs/rustdoc_copy/0.3.0/rustdoc_copy/macro.doc_file.html
[`doc_on_only`]: https://docs.rs/rustdoc_copy/0.3.0/rustdoc_copy/attr.doc_on_only.html
[docs::normal_path_error]: https://docs.rs/rustdoc_copy/0.3.0/rustdoc_copy/docs/normal_path_error/index.html
[docs::self_path_warning]: https://docs.rs/rustdoc_copy/0.3.0/rustdoc_copy/docs/self_path_error/index.html
[doc_file#fragment-key]: https://docs.rs/rustdoc_copy/0.3.0/rustdoc_copy/macro.doc_file.html#fragment-key
[doc_file#link-copy-guard]: https://docs.rs/rustdoc_copy/0.3.0/rustdoc_copy/macro.doc_file.html#link-copy-guard
[doc_share#doc-share-self]: https://docs.rs/rustdoc_copy/0.3.0/rustdoc_copy/attr.doc_share.html#doc-share-self
