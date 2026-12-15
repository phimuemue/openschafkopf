pub struct TupleIndex<const I: usize>;

pub trait ContainsComponentOfType<T, Index> {
    fn get_component_of_type(self) -> T;
    fn get_component_of_type_ref(&self) -> &T;
}
pub trait GetByType {
    fn get_by_type<T, Index>(self) -> T
        where Self: ContainsComponentOfType<T, Index> + Sized
    {
        get_by_type::<T, Index>(self)
    }
    fn get_ref_by_type<T, Index>(&self) -> &T
        where Self: ContainsComponentOfType<T, Index> + Sized
    {
        get_ref_by_type::<T, Index>(self)
    }
}

pub fn get_by_type<T, Index>(tuple: impl ContainsComponentOfType<T, Index>) -> T { // TODO eliminate Index
    tuple.get_component_of_type()
}
pub fn get_ref_by_type<T, Index>(tuple: &impl ContainsComponentOfType<T, Index>) -> &T { // TODO eliminate Index
    tuple.get_component_of_type_ref()
}

macro_rules! ignore_ident{($ident:ident, $($tt:tt)*) => { $($tt)* }}

macro_rules! impl_for_tuples_of_certain_length {
    ($($component:ident)+) => {
        impl<$($component,)+> GetByType for ($($component,)+) {
        }
        impl_for_tuples_of_certain_length!(@p1 /*pre*/[] /*current+post*/[$($component)+]);
    };
    (@p1 [$($pre:ident)*] []) => {};
    (@p1 [$($pre:ident)*] [$cur:ident $($post:ident)*]) => {
        impl<$($pre,)* $cur, $($post,)*> ContainsComponentOfType<$cur, TupleIndex<{ 0 $(+ ignore_ident!($pre, 1))* }>> for ($($pre,)* $cur, $($post,)*) {
            fn get_component_of_type(self) -> $cur {
                let ($(ignore_ident!($pre, _),)* x, $(ignore_ident!($post, _),)*) = self;
                x
            }
            fn get_component_of_type_ref(&self) -> &$cur {
                let ($(ignore_ident!($pre, _),)* x, $(ignore_ident!($post, _),)*) = self;
                x
            }
        }
        impl_for_tuples_of_certain_length!(@p1 [$($pre)* $cur] [$($post)*]);
    };
}

impl_for_tuples_of_certain_length!(T0);
impl_for_tuples_of_certain_length!(T0 T1);
impl_for_tuples_of_certain_length!(T0 T1 T2);

pub struct TypeContainsItselfAsComponentIndex;
impl<T> ContainsComponentOfType<T, TypeContainsItselfAsComponentIndex> for T {
    fn get_component_of_type(self) -> T {
        self
    }
    fn get_component_of_type_ref(&self) -> &T {
        self
    }
}
