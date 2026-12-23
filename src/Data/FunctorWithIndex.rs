#[inline]
pub fn Data_FunctorWithIndex_mapWithIndexArray(
    function: purust_core::Func2<i64, UnknownType, UnknownType>,
    array: UnknownType,
) -> UnknownType {
    match purust_core::IntItems::from(&array) {
        purust_core::IntItems::Empty => crate::Value::EmptyArray,
        purust_core::IntItems::Ints32(values) => {
            let mut out = Vec::with_capacity(values.len());
            for (index, &value) in values.iter().enumerate() {
                out.push(function(index as i64, crate::Value::Int(value as i64)));
            }
            mk_array(out)
        }
        purust_core::IntItems::Ints(values) => {
            let mut out = Vec::with_capacity(values.len());
            for (index, &value) in values.iter().enumerate() {
                out.push(function(index as i64, crate::Value::Int(value)));
            }
            mk_array(out)
        }
        purust_core::IntItems::Numbers(values) => {
            let mut out = Vec::with_capacity(values.len());
            for (index, &value) in values.iter().enumerate() {
                out.push(function(index as i64, crate::Value::Number(value)));
            }
            mk_array(out)
        }
        purust_core::IntItems::Boxed(values) => {
            let mut out = Vec::with_capacity(values.len());
            for (index, value) in values.iter().enumerate() {
                out.push(function(index as i64, value.clone()));
            }
            mk_array(out)
        }
        purust_core::IntItems::Native(_) => {
            let mut out = Vec::with_capacity(array.array_len());
            for (index, value) in array.array_iter().enumerate() {
                out.push(function(index as i64, value));
            }
            mk_array(out)
        }
    }
}
