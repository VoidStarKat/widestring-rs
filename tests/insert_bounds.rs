#![cfg(feature = "alloc")]
#![forbid(unsafe_code)]

use std::panic::{catch_unwind, AssertUnwindSafe};
use widestring::{utf16str, utf32str, Utf16String, Utf32String};

fn utf32_value() -> Utf32String {
    Utf32String::from_vec(vec!['a' as u32, '🦀' as u32, 'z' as u32]).unwrap()
}

#[test]
fn utf32_insert_char_at_start_middle_and_end() {
    for (index, expected) in [(0, "βa🦀z"), (1, "aβ🦀z"), (3, "a🦀zβ")] {
        let mut value = utf32_value();
        value.insert(index, 'β');
        assert_eq!(value.to_string(), expected);
    }
    let mut empty = Utf32String::new();
    empty.insert(0, '🦀');
    assert_eq!(empty.to_string(), "🦀");
}

#[test]
fn utf32_insert_string_at_start_middle_and_end() {
    for (index, expected) in [(0, "β🦀a🦀z"), (1, "aβ🦀🦀z"), (3, "a🦀zβ🦀")] {
        let mut value = utf32_value();
        value.insert_utfstr(index, utf32str!("β🦀"));
        assert_eq!(value.to_string(), expected);
    }
    let mut empty = Utf32String::new();
    empty.insert_utfstr(0, utf32str!("β🦀"));
    assert_eq!(empty.to_string(), "β🦀");
}

#[test]
fn utf32_empty_insert_preserves_valid_positions() {
    for index in [0, 1, 3] {
        let mut value = utf32_value();
        value.insert_utfstr(index, utf32str!(""));
        assert_eq!(value.to_string(), "a🦀z");
    }
    let mut empty = Utf32String::new();
    empty.insert_utfstr(0, utf32str!(""));
    assert!(empty.is_empty());
}

fn assert_rejected_without_mutation(
    mut value: Utf32String,
    index: usize,
    insert: impl FnOnce(&mut Utf32String, usize),
) {
    let before = value.as_slice().to_vec();
    let capacity = value.capacity();
    assert!(catch_unwind(AssertUnwindSafe(|| insert(&mut value, index))).is_err());
    assert_eq!(value.as_slice(), before);
    assert_eq!(value.capacity(), capacity);
}

#[test]
fn utf32_insert_char_rejects_invalid_indices_before_reserving() {
    let mut value = utf32_value();
    value.reserve(1);
    let beyond_capacity = value.capacity() + 1;
    assert!(beyond_capacity < 64);
    assert_rejected_without_mutation(value, beyond_capacity, |value, index| {
        value.insert(index, 'β');
    });
    let mut value = utf32_value();
    value.reserve(8);
    assert_rejected_without_mutation(value, 4, |value, index| {
        value.insert(index, 'β');
    });
    assert_rejected_without_mutation(Utf32String::new(), 1, |value, index| {
        value.insert(index, 'β');
    });
}

#[test]
fn utf32_insert_string_rejects_invalid_indices_before_reserving() {
    for source in [utf32str!("β🦀"), utf32str!("")] {
        let mut value = utf32_value();
        value.reserve(1);
        let beyond_capacity = value.capacity() + 1;
        assert!(beyond_capacity < 64);
        assert_rejected_without_mutation(value, beyond_capacity, |value, index| {
            value.insert_utfstr(index, source);
        });
        let mut value = utf32_value();
        value.reserve(8);
        assert_rejected_without_mutation(value, 4, |value, index| {
            value.insert_utfstr(index, source);
        });
        assert_rejected_without_mutation(Utf32String::new(), 1, |value, index| {
            value.insert_utfstr(index, source);
        });
    }
}

#[test]
fn utf16_insert_keeps_character_boundaries() {
    for (index, expected) in [(0, "βa🦀z"), (1, "aβ🦀z"), (3, "a🦀βz"), (4, "a🦀zβ")] {
        let mut value = Utf16String::from_str("a🦀z");
        value.insert(index, 'β');
        assert_eq!(value.to_string(), expected);
    }
    let mut empty = Utf16String::new();
    empty.insert(0, '🦀');
    assert_eq!(empty.to_string(), "🦀");
}

#[test]
fn utf16_insert_string_keeps_character_boundaries_and_empty_sources() {
    for (index, expected) in [
        (0, "β🦀a🦀z"),
        (1, "aβ🦀🦀z"),
        (3, "a🦀β🦀z"),
        (4, "a🦀zβ🦀"),
    ] {
        let mut value = Utf16String::from_str("a🦀z");
        value.insert_utfstr(index, utf16str!("β🦀"));
        assert_eq!(value.to_string(), expected);
        value.insert_utfstr(index, utf16str!(""));
        assert_eq!(value.to_string(), expected);
    }
    let mut empty = Utf16String::new();
    empty.insert_utfstr(0, utf16str!(""));
    empty.insert_utfstr(0, utf16str!("β🦀"));
    assert_eq!(empty.to_string(), "β🦀");
}
