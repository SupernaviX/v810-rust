use rustc_abi::{CanonAbi, HasDataLayout, TyAbiInterface};

use crate::callconv::{ArgAbi, ComputeCallConv, FnAbi};

fn classify_ret<Ty>(ret: &mut ArgAbi<'_, Ty>) {
    if ret.layout.fields.count() > 2 || ret.layout.size.bits() > 64 {
        ret.make_indirect();
    } else {
        ret.extend_integer_width_to(32);
    }
}

fn classify_arg<Ty>(arg: &mut ArgAbi<'_, Ty>) {
    if !arg.layout.is_sized() {
        return;
    }
    if arg.layout.fields.count() > 4 || arg.layout.size.bits() > 128 {
        arg.make_indirect();
    } else {
        arg.extend_integer_width_to(32);
    }
}

pub(crate) struct V810CallConv;

impl<'a, Ty, C> ComputeCallConv<'a, Ty, C> for V810CallConv
where
    Ty: TyAbiInterface<'a, C> + Copy,
    C: HasDataLayout,
{
    fn new(_cx: &C, _conv: CanonAbi, _c_variadic: bool) -> Self {
        Self
    }

    fn compute_ret_abi(&mut self, _cx: &C, ret: &mut ArgAbi<'a, Ty>) {
        if !ret.is_ignore() {
            classify_ret(ret);
        }
    }

    fn compute_arg_abi(&mut self, _cx: &C, arg: &mut ArgAbi<'a, Ty>, _is_vararg: bool) {
        if !arg.is_ignore() {
            classify_arg(arg);
        }
    }
}
