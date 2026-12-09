use rustdoc_copy::prelude::*;

#[test]
fn r#const() {
    let asis = doc::all!();
    assert_eq!(asis.trim(), "Test document.");

    /// Test document.
    #[doc_share(doc)]
    #[allow(unused)]
    const TARGET_ITEM: i32 = 42;
}

#[test]
fn r#fn() {
    let asis = doc::all!();
    assert_eq!(asis.trim(), "Test document.");

    /// Test document.
    #[doc_share(doc)]
    #[allow(unused)]
    fn target_item() {}
}

#[test]
fn r#macro() {
    let asis = doc::all!();
    assert_eq!(asis.trim(), "Test document.");

    /// Test document.
    #[doc_share(doc)]
    #[allow(unused)]
    macro_rules! target_item {
        () => {};
    }
}

#[test]
fn r#mod() {
    let asis = doc::all!();
    assert_eq!(asis.trim(), "Test document.");

    /// Test document.
    #[doc_share(doc)]
    #[allow(unused)]
    mod target_item {}
}

#[test]
fn r#static() {
    let asis = doc::all!();
    assert_eq!(asis.trim(), "Test document.");

    /// Test document.
    #[doc_share(doc)]
    #[allow(unused)]
    static TARGET_ITEM: i32 = 42;
}

#[test]
fn r#type() {
    let asis = doc::all!();
    assert_eq!(asis.trim(), "Test document.");

    /// Test document.
    #[doc_share(doc)]
    #[allow(unused)]
    type TargetItem = i32;
}

#[test]
fn r#enum() {
    #[rustfmt::skip]
    let data = [
        (doc::base::all!(), "Test document."),
        (doc::side::Variant1::all!(), "1st item."),
        (doc::side::Variant2::all!(), "2nd item."),
    ];

    for (text, tobe) in data {
        let asis = text.trim();
        assert_eq!(asis, tobe);
    }

    /// Test document.
    #[doc_share(doc)]
    #[allow(unused)]
    enum TargetItem {
        /// 1st item.
        Variant1,
        /// 2nd item.
        Variant2,
    }
}

#[test]
fn impl_inherent() {
    #[rustfmt::skip]
    let data = [
        (doc::base::all!(), "Test document."),
        (doc::side::CONST::all!(), "1st item."),
        (doc::side::method::all!(), "2nd item."),
    ];

    for (text, tobe) in data {
        let asis = text.trim();
        assert_eq!(asis, tobe);
    }

    #[allow(unused)]
    struct SomeType();

    /// Test document.
    #[doc_share(doc)]
    #[allow(unused)]
    impl SomeType {
        /// 1st item.
        const CONST: i32 = 42;
        /// 2nd item.
        fn method() {}
    }
}

#[test]
fn impl_trait() {
    #[rustfmt::skip]
    let data = [
        (doc::base::all!(), "Test document."),
        (doc::side::Type::all!(), "1st item."),
        (doc::side::method::all!(), "2nd item."),
    ];

    for (text, tobe) in data {
        let asis = text.trim();
        assert_eq!(asis, tobe);
    }

    #[allow(unused)]
    struct SomeType();

    #[allow(unused)]
    trait SomeTrait {
        type Type;
        fn method();
    }

    /// Test document.
    #[doc_share(doc)]
    impl SomeTrait for SomeType {
        /// 1st item.
        type Type = i32;
        /// 2nd item.
        fn method() {}
    }
}

#[test]
fn struct_normal() {
    #[rustfmt::skip]
    let data = [
        (doc::base::all!(), "Test document."),
        (doc::side::field1::all!(), "1st item."),
        (doc::side::field2::all!(), "2nd item."),
    ];

    for (text, tobe) in data {
        let asis = text.trim();
        assert_eq!(asis, tobe);
    }

    /// Test document.
    #[doc_share(doc)]
    #[allow(unused)]
    struct TargetItem {
        /// 1st item.
        pub field1: i32,
        /// 2nd item.
        pub field2: i32,
    }
}

#[test]
fn struct_tuple() {
    #[rustfmt::skip]
    let data = [
        (doc::base::all!(), "Test document."),
        (doc::side::v0::all!(), "1st item."),
        (doc::side::v1::all!(), "2nd item."),
    ];

    for (text, tobe) in data {
        let asis = text.trim();
        assert_eq!(asis, tobe);
    }

    /// Test document.
    #[doc_share(doc)]
    #[allow(unused)]
    struct TargetItem(
        /// 1st item.
        pub i32,
        /// 2nd item.
        pub i32,
    );
}

#[test]
fn r#trait() {
    #[rustfmt::skip]
   let data = [
        (doc::base::all!(), "Test document."),
        (doc::side::CONST::all!(), "1st item."),
        (doc::side::Type::all!(), "2nd item."),
        (doc::side::method::all!(), "3rd item."),
    ];

    for (text, tobe) in data {
        let asis = text.trim();
        assert_eq!(asis, tobe);
    }

    /// Test document.
    #[doc_share(doc)]
    #[allow(unused)]
    trait TargetItem {
        /// 1st item.
        const CONST: i32;
        /// 2nd item.
        type Type;
        /// 3rd item.
        fn method();
    }
}
