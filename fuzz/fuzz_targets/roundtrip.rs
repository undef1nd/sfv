#![no_main]

use libfuzzer_sys::fuzz_target;

#[derive(arbitrary::Arbitrary, Debug)]
enum Input {
    Dictionary(sfv::Dictionary),
    List(sfv::List),
    Item(sfv::Item),
}

fn check<T>(val: &T, is_empty: bool)
where
    T: sfv::FieldType + PartialEq + std::fmt::Debug,
{
    if let Some(serialized) = val.serialize().into() {
        assert!(!is_empty);
        let reparsed = sfv::Parser::new(&serialized).parse::<T>();
        assert_eq!(reparsed.as_ref(), Ok(val));
    } else {
        assert!(is_empty);
    }
}

fuzz_target!(|input: Input| {
    match input {
        Input::Dictionary(dict) => check(&dict, dict.is_empty()),
        Input::List(list) => check(&list, list.is_empty()),
        Input::Item(item) => check(&item, false),
    }
});
