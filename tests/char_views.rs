use widestring::{U32Str, Utf32Str};

#[test]
fn explicit_char_view_writes_valid_scalars() {
    let mut chars = ['a', '🦀'];
    {
        // SAFETY: every write through this view and its subview comes from a valid char.
        let view = unsafe { U32Str::from_char_slice_mut(&mut chars) };
        view.as_mut_slice()[0] = u32::from('β');
        view.get_mut(1..).unwrap().as_mut_slice()[0] = u32::from('z');
    }
    assert_eq!(chars, ['β', 'z']);
}

#[test]
fn explicit_char_view_preserves_derived_projection_contracts() {
    let mut chars = ['a', 'b', 'c', 'd'];
    {
        // SAFETY: all derived mutable views below write only valid char values as u32.
        let view = unsafe { U32Str::from_char_slice_mut(&mut chars) };
        let (left, right) = view.split_at_mut(2);
        <U32Str as AsMut<[u32]>>::as_mut(left)[0] = u32::from('β');
        left[1..].as_mut_slice()[0] = u32::from('🦀');
        let units: &mut [u32] = right.into();
        units[0] = u32::from('x');
        units[1] = u32::from('y');
    }
    assert_eq!(chars, ['β', '🦀', 'x', 'y']);
}

#[test]
fn explicit_empty_char_view_is_unchanged() {
    let mut chars: [char; 0] = [];
    {
        // SAFETY: the empty view is only inspected and no values are written.
        let view = unsafe { U32Str::from_char_slice_mut(&mut chars) };
        assert!(view.is_empty());
        assert!(view.as_mut_slice().is_empty());
    }
    assert!(chars.is_empty());
}

#[test]
fn shared_char_conversions_stay_safe() {
    let chars = ['a', '🦀'];
    let direct = U32Str::from_char_slice(&chars);
    let converted: &U32Str = chars.as_slice().into();
    assert_eq!(direct.as_slice(), &[u32::from('a'), u32::from('🦀')]);
    assert_eq!(direct, converted);
    assert_eq!(chars, ['a', '🦀']);
}

#[test]
fn typed_mutable_char_conversions_stay_safe() {
    let mut chars = ['a', '🦀'];
    {
        let typed = Utf32Str::from_char_slice_mut(&mut chars);
        typed.as_char_slice_mut()[0] = 'β';
    }
    {
        let typed: &mut Utf32Str = chars.as_mut_slice().into();
        let values: &mut [char] = typed.into();
        values[1] = 'z';
    }
    assert_eq!(chars, ['β', 'z']);
}

#[test]
fn native_u32_slice_conversions_stay_safe() {
    let mut units = [u32::from('a'), u32::from('b')];
    {
        let view: &mut U32Str = units.as_mut_slice().into();
        view.as_mut_slice()[0] = u32::from('β');
        let slice: &mut [u32] = view.into();
        slice[1] = u32::from('🦀');
    }
    assert_eq!(units, [u32::from('β'), u32::from('🦀')]);
}
