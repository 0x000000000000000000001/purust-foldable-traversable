#[inline]
pub fn Data_Foldable_foldrArray(
    f: purust_core::Func2<UnknownType, UnknownType, UnknownType>,
    init: UnknownType,
    xs: UnknownType,
) -> UnknownType {
    let mut acc = init;
    for item in xs.array_iter().rev() {
        acc = f(item, acc);
    }
    acc
}

#[inline]
pub fn Data_Foldable_foldlArray(
    f: purust_core::Func2<UnknownType, UnknownType, UnknownType>,
    init: UnknownType,
    xs: UnknownType,
) -> UnknownType {
    let mut acc = init;
    for item in xs.array_iter() {
        acc = f(acc, item);
    }
    acc
}
