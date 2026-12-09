Wrong reference by keywords.

Rustdoc keywords for link `Self`, `self`, `super`, `crate` is
relative at base item. Therefore, the reference is misplaced
at the copy destination.

To avoid this problem, use item name or absolute module path.

# Examples

Following code generate wrong document **without** warning.

```rust
use rustdoc_copy::prelude::*;

/// My function.
/// 
/// This function calls [`my_func_body`].
/// 
#[doc = doc_my_func_body::sub::notes::all!()]
pub fn my_func() {
    my_func_body();
}

/// Body of my function.
/// 
/// # Notes
/// 
/// [`my_func_body`][Self] has no actions.
#[doc_share(doc_my_func_body)]
pub fn my_func_body() {
    // nop.
}
```

Following code generate wrong document **with** warning.

```rust
use rustdoc_copy::prelude::*;

/// Use option.
/// 
/// See option fields for more details.
/// 
#[doc = doc_option::base::all!()]
pub fn use_option(value: Option) {
    _ = value;
}

/// Option.
/// 
/// # Option Fields
/// 
/// - [`field1`][Self::field1]
/// - [`field2`][Self::field2]
#[doc_share(doc_option)]
pub struct Option {
    pub field1: bool,
    pub field2: bool,
}
```
