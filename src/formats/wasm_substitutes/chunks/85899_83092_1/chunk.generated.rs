// SPDX-License-Identifier: AGPL-3.0-or-later
/*
This file is part of Collective Toolbox, a database and document workspace and utilities.
Copyright (C) 2026 Collective Toolbox Developers
Contact: info@collectivetoolbox.com

This program is free software: you can redistribute it and/or modify it under
the terms of the GNU Affero General Public License as published by the Free
Software Foundation, either version 3 of the License, or (at your option) any
later version.

This program is distributed in the hope that it will be useful, but WITHOUT ANY
WARRANTY; without even the implied warranty of MERCHANTABILITY or FITNESS FOR
A PARTICULAR PURPOSE.  See the GNU Affero General Public License for more details.

You should have received a copy of the GNU Affero General Public License along
with this program.  If not, see <https://www.gnu.org/licenses/>.
*/

//! Generated native Rust WebAssembly substitute chunk `85899_83092_1`.
//! Do not edit by hand; regenerate via `./scripts/generate-wasm-substitutes`.

use ctb_wasm_substitute_rt::{
    SubstituteVm, WasmSubstituteHost, WasmTrap, ops,
};

/// Signature-normalized deduplicated WebAssembly functions first defined in this `.ctbnodes` chunk.
pub struct ChunkFns;

impl ChunkFns {
    #[inline(never)]
    pub fn f_6e1e5a640697_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut l10: i32 = 0i32;
    let mut l11: i32 = 0i32;
    let mut l12: i32 = 0i32;
    let mut l13: i32 = 0i32;
    let mut l14: i32 = 0i32;
    let mut l15: i32 = 0i32;
    let mut l16: i32 = 0i32;
    let mut l17: i32 = 0i32;
    let mut l18: i32 = 0i32;
    let mut l19: i32 = 0i32;
    let mut l20: i32 = 0i32;
    let mut l21: i32 = 0i32;
    let mut l22: i32 = 0i32;
    let mut l23: i32 = 0i32;
    let mut l24: i32 = 0i32;
    let mut l25: i32 = 0i32;
    let mut l26: i32 = 0i32;
    let mut l27: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load8_u(vm, 0, l0, 0u32)?;
    l2 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l1, 0u32)?;
    l3 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
    l5 = s_i32_0;
    l6 = l2;
    l7 = l3;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l6, l7, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l8 = l2;
            l9 = l4;
            l10 = l5;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l9, l10, host)?;
            l11 = s_i32_0;
            let __t0 = l8;
            let __t1 = l11;
            return dispatch.tail_step_p_i32_i32_ret_i32(c_map, 3usize, __t0, __t1);
        } else {
            l12 = l4;
            l13 = l5;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l12, l13, host)?;
            l14 = s_i32_0;
            l15 = l14;
            l16 = 0i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l15, l16, host)?;
            'blk_2: {
                if s_i32_0 != 0 {
                    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
                } else {
                    l17 = l14;
                    l18 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l17, l18, host)?;
                    'blk_3: {
                        if s_i32_0 != 0 {
                            l19 = l2;
                            l20 = l4;
                            l21 = l5;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l20, l21, host)?;
                            l22 = s_i32_0;
                            let __t2 = l19;
                            let __t3 = l22;
                            return dispatch.tail_step_p_i32_i32_ret_i32(c_map, 3usize, __t2, __t3);
                        } else {
                            l23 = l3;
                            l24 = l5;
                            l25 = l4;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l24, l25, host)?;
                            l26 = s_i32_0;
                            let __t4 = l23;
                            let __t5 = l26;
                            return dispatch.tail_step_p_i32_i32_ret_i32(c_map, 3usize, __t4, __t5);
                        }
                    }
                    return Err(WasmTrap::Unreachable);
                }
            }
        }
    }
    l27 = s_i32_0;
    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l27));
    }

    #[inline(never)]
    pub fn f_6e1e5a640697(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_6e1e5a640697_step(vm, dispatch, g_map, c_map, p0, p1, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_0565e4414869_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l2 = l0;
    l3 = l1;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l3, host)?;
    l4 = s_i32_0;
    let __t0 = l2;
    let __t1 = l4;
    return dispatch.tail_step_p_i32_i32_ret_i32(c_map, 2usize, __t0, __t1);
    }

    #[inline(never)]
    pub fn f_0565e4414869(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_0565e4414869_step(vm, dispatch, g_map, c_map, p0, p1, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_50506651af81_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load8_u(vm, 0, l0, 0u32)?;
    l2 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l1, 0u32)?;
    l3 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l2, l3, host)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l5 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
    l6 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l5, l6, host)?;
    l7 = s_i32_0;
    let __t0 = l4;
    let __t1 = l7;
    return dispatch.tail_step_p_i32_i32_ret_i32(c_map, 3usize, __t0, __t1);
    }

    #[inline(never)]
    pub fn f_50506651af81(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_50506651af81_step(vm, dispatch, g_map, c_map, p0, p1, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_8b65e7f8efcf(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i64 = 0i64;
    let mut l3: i32 = 0i32;
    let mut l4: i64 = 0i64;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i64 = 0i64;
    let mut l9: i64 = 0i64;
    let mut l10: i64 = 0i64;
    let mut l11: i64 = 0i64;
    let mut l12: i64 = 0i64;
    let mut l13: i32 = 0i32;
    let mut l14: i64 = 0i64;
    let mut l15: i32 = 0i32;
    let mut l16: i32 = 0i32;
    let mut l17: i64 = 0i64;
    let mut l18: i32 = 0i32;
    let mut l19: i32 = 0i32;
    let mut l20: i32 = 0i32;
    let mut l21: i32 = 0i32;
    let mut l22: i32 = 0i32;
    let mut l23: i32 = 0i32;
    let mut l24: i32 = 0i32;
    let mut l25: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l1, host)?;
    l2 = s_i64_0;
    l3 = l0;
    l4 = l2;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l3, l4, host)?;
    l5 = s_i32_0;
    l6 = 0i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l5, l6, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l7 = 1i32;
            return Ok(l7);
        } else {
        }
    }
    l8 = l2;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            l9 = l8;
            l10 = 0i64;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 4usize, l9, l10, host)?;
            if ops::i32_eqz(s_i32_0) != 0 {
                break 'blk_2;
            }
            l11 = l8;
            l12 = 1i64;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l11, l12, host)?;
            l8 = s_i64_0;
            l13 = l0;
            l14 = l8;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l13, l14, host)?;
            l15 = s_i32_0;
            l16 = l1;
            l17 = l8;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l16, l17, host)?;
            l18 = s_i32_0;
            l19 = l15;
            l20 = l18;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l19, l20, host)?;
            'blk_4: {
                if s_i32_0 != 0 {
                    l21 = 1i32;
                    return Ok(l21);
                } else {
                }
            }
            l22 = l15;
            l23 = l18;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l22, l23, host)?;
            'blk_5: {
                if s_i32_0 != 0 {
                    l24 = 0i32;
                    return Ok(l24);
                } else {
                }
            }
            continue 'blk_3;
            break 'blk_3;
        }
    }
    l25 = 1i32;
    return Ok(l25);
    }

    #[inline(never)]
    pub fn f_05d695297584(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut l10: i32 = 0i32;
    let mut l11: i32 = 0i32;
    let mut l12: i32 = 0i32;
    let mut l13: i32 = 0i32;
    let mut l14: i32 = 0i32;
    let mut l15: i32 = 0i32;
    let mut l16: i32 = 0i32;
    let mut l17: i32 = 0i32;
    let mut l18: i32 = 0i32;
    let mut l19: i32 = 0i32;
    let mut l20: i32 = 0i32;
    let mut l21: i64 = 0i64;
    let mut l22: i64 = 0i64;
    let mut l23: i64 = 0i64;
    let mut l24: i64 = 0i64;
    let mut l25: i32 = 0i32;
    let mut l26: i64 = 0i64;
    let mut l27: i64 = 0i64;
    let mut l28: i32 = 0i32;
    let mut l29: i64 = 0i64;
    let mut l30: i32 = 0i32;
    let mut l31: i64 = 0i64;
    let mut l32: i64 = 0i64;
    let mut l33: i64 = 0i64;
    let mut l34: i64 = 0i64;
    let mut l35: i64 = 0i64;
    let mut l36: i64 = 0i64;
    let mut l37: i64 = 0i64;
    let mut l38: i32 = 0i32;
    let mut l39: i64 = 0i64;
    let mut l40: i32 = 0i32;
    let mut l41: i64 = 0i64;
    let mut l42: i64 = 0i64;
    let mut l43: i64 = 0i64;
    let mut l44: i32 = 0i32;
    let mut l45: i64 = 0i64;
    let mut l46: i64 = 0i64;
    let mut l47: i64 = 0i64;
    let mut l48: i32 = 0i32;
    let mut l49: i64 = 0i64;
    let mut l50: i64 = 0i64;
    let mut l51: i64 = 0i64;
    let mut l52: i64 = 0i64;
    let mut l53: i32 = 0i32;
    let mut l54: i32 = 0i32;
    let mut l55: i32 = 0i32;
    let mut l56: i32 = 0i32;
    let mut l57: i32 = 0i32;
    let mut l58: i32 = 0i32;
    let mut l59: i32 = 0i32;
    let mut l60: i32 = 0i32;
    let mut l61: i32 = 0i32;
    let mut l62: i32 = 0i32;
    let mut l63: i64 = 0i64;
    let mut l64: i32 = 0i32;
    let mut l65: i32 = 0i32;
    let mut l66: i64 = 0i64;
    let mut l67: i64 = 0i64;
    let mut l68: i64 = 0i64;
    let mut l69: i32 = 0i32;
    let mut l70: i32 = 0i32;
    let mut l71: i64 = 0i64;
    let mut l72: i64 = 0i64;
    let mut l73: i64 = 0i64;
    let mut l74: i32 = 0i32;
    let mut l75: i32 = 0i32;
    let mut l76: i32 = 0i32;
    let mut l77: i64 = 0i64;
    let mut l78: i64 = 0i64;
    let mut l79: i64 = 0i64;
    let mut l80: i64 = 0i64;
    let mut l81: i64 = 0i64;
    let mut l82: i64 = 0i64;
    let mut l83: i64 = 0i64;
    let mut l84: i64 = 0i64;
    let mut l85: i64 = 0i64;
    let mut l86: i64 = 0i64;
    let mut l87: i64 = 0i64;
    let mut l88: i64 = 0i64;
    let mut l89: i64 = 0i64;
    let mut l90: i32 = 0i32;
    let mut l91: i64 = 0i64;
    let mut l92: i64 = 0i64;
    let mut l93: i64 = 0i64;
    let mut l94: i32 = 0i32;
    let mut l95: i32 = 0i32;
    let mut l96: i64 = 0i64;
    let mut l97: i32 = 0i32;
    let mut l98: i32 = 0i32;
    let mut l99: i32 = 0i32;
    let mut l100: i32 = 0i32;
    let mut l101: i32 = 0i32;
    let mut l102: i32 = 0i32;
    let mut l103: i64 = 0i64;
    let mut l104: i64 = 0i64;
    let mut l105: i64 = 0i64;
    let mut l106: i32 = 0i32;
    let mut l107: i64 = 0i64;
    let mut l108: i32 = 0i32;
    let mut l109: i32 = 0i32;
    let mut l110: i32 = 0i32;
    let mut l111: i32 = 0i32;
    let mut l112: i32 = 0i32;
    let mut l113: i64 = 0i64;
    let mut l114: i32 = 0i32;
    let mut l115: i32 = 0i32;
    let mut l116: i32 = 0i32;
    let mut l117: i32 = 0i32;
    let mut l118: i32 = 0i32;
    let mut l119: i32 = 0i32;
    let mut l120: i32 = 0i32;
    let mut l121: i64 = 0i64;
    let mut l122: i64 = 0i64;
    let mut l123: i32 = 0i32;
    let mut l124: i32 = 0i32;
    let mut l125: i64 = 0i64;
    let mut l126: i64 = 0i64;
    let mut l127: i64 = 0i64;
    let mut l128: i64 = 0i64;
    let mut l129: i32 = 0i32;
    let mut l130: i64 = 0i64;
    let mut l131: i64 = 0i64;
    let mut l132: i32 = 0i32;
    let mut l133: i64 = 0i64;
    let mut l134: i64 = 0i64;
    let mut l135: i64 = 0i64;
    let mut l136: i64 = 0i64;
    let mut l137: i64 = 0i64;
    let mut l138: i64 = 0i64;
    let mut l139: i32 = 0i32;
    let mut l140: i64 = 0i64;
    let mut l141: i64 = 0i64;
    let mut l142: i64 = 0i64;
    let mut l143: i32 = 0i32;
    let mut l144: i32 = 0i32;
    let mut l145: i64 = 0i64;
    let mut l146: i64 = 0i64;
    let mut l147: i64 = 0i64;
    let mut l148: i64 = 0i64;
    let mut l149: i64 = 0i64;
    let mut l150: i32 = 0i32;
    let mut l151: i64 = 0i64;
    let mut l152: i64 = 0i64;
    let mut l153: i32 = 0i32;
    let mut l154: i64 = 0i64;
    let mut l155: i32 = 0i32;
    let mut l156: i64 = 0i64;
    let mut l157: i64 = 0i64;
    let mut l158: i64 = 0i64;
    let mut l159: i32 = 0i32;
    let mut l160: i32 = 0i32;
    let mut l161: i64 = 0i64;
    let mut l162: i32 = 0i32;
    let mut l163: i64 = 0i64;
    let mut l164: i32 = 0i32;
    let mut l165: i32 = 0i32;
    let mut l166: i32 = 0i32;
    let mut l167: i32 = 0i32;
    let mut l168: i32 = 0i32;
    let mut l169: i32 = 0i32;
    let mut l170: i32 = 0i32;
    let mut l171: i32 = 0i32;
    let mut l172: i32 = 0i32;
    let mut l173: i32 = 0i32;
    let mut l174: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l2 = l0;
    l3 = l1;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l2, l3, host)?;
    l4 = s_i32_0;
    l5 = l4;
    l6 = 0i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l5, l6, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l7 = s_i32_0;
            ops::i32_store(vm, 0, l7, 0u32, ops::i32_add(l7, 16i32))?;
            ops::i32_store(vm, 0, l7, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l7, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l7, 12u32, 1i32)?;
            l8 = l7;
            l9 = l0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
            l10 = s_i32_0;
            ops::i32_store(vm, 0, l10, 0u32, l8)?;
            ops::i32_store(vm, 0, l10, 4u32, l9)?;
            l11 = l10;
            return Ok(l11);
        } else {
        }
    }
    l12 = l4;
    l13 = 0i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l12, l13, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            l14 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 20i32, host)?;
            l15 = s_i32_0;
            ops::i32_store(vm, 0, l15, 0u32, ops::i32_add(l15, 16i32))?;
            ops::i32_store(vm, 0, l15, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l15, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l15, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l15, 16u32, l14)?;
            l16 = l15;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l17 = s_i32_0;
            ops::i32_store(vm, 0, l17, 0u32, ops::i32_add(l17, 16i32))?;
            ops::i32_store(vm, 0, l17, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l17, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l17, 12u32, 1i32)?;
            l18 = l17;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
            l19 = s_i32_0;
            ops::i32_store(vm, 0, l19, 0u32, l16)?;
            ops::i32_store(vm, 0, l19, 4u32, l18)?;
            l20 = l19;
            return Ok(l20);
        } else {
        }
    }
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 5usize, l0, host)?;
    l21 = s_i64_0;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 5usize, l1, host)?;
    l22 = s_i64_0;
    l23 = l22;
    l24 = 1i64;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 6usize, l23, l24, host)?;
    'blk_3: {
        if s_i32_0 != 0 {
            l25 = l1;
            l26 = 0i64;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l25, l26, host)?;
            s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 8usize, s_i32_0, host)?;
            l27 = s_i64_0;
            l28 = 0i32;
            l29 = l21;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l28, l29, host)?;
            l30 = s_i32_0;
            l31 = 0i64;
            l32 = l21;
            'blk_4: {
                'blk_5: loop {
                    vm.deduct_1(host)?;
                    l33 = l32;
                    l34 = 0i64;
                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 10usize, l33, l34, host)?;
                    if ops::i32_eqz(s_i32_0) != 0 {
                        break 'blk_4;
                    }
                    l35 = l32;
                    l36 = 1i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 11usize, l35, l36, host)?;
                    l32 = s_i64_0;
                    l37 = l31;
                    l38 = 32i32;
                    s_i64_0 = dispatch.call_p_i64_i32_ret_i64(vm, c_map, 12usize, l37, l38, host)?;
                    l39 = s_i64_0;
                    l40 = l0;
                    l41 = l32;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l40, l41, host)?;
                    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 8usize, s_i32_0, host)?;
                    l42 = s_i64_0;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 13usize, l39, l42, host)?;
                    l43 = s_i64_0;
                    l44 = l30;
                    l45 = l32;
                    l46 = l43;
                    l47 = l27;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 14usize, l46, l47, host)?;
                    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 15usize, s_i64_0, host)?;
                    l48 = s_i32_0;
                    dispatch.call_p_i32_i64_i32_ret_void(vm, c_map, 16usize, l44, l45, l48, host)?;
                    l49 = l43;
                    l50 = l27;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 17usize, l49, l50, host)?;
                    l31 = s_i64_0;
                    continue 'blk_5;
                    break 'blk_5;
                }
            }
            l51 = l31;
            l52 = 0i64;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 6usize, l51, l52, host)?;
            'blk_6: {
                if s_i32_0 != 0 {
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l53 = s_i32_0;
                    ops::i32_store(vm, 0, l53, 0u32, ops::i32_add(l53, 16i32))?;
                    ops::i32_store(vm, 0, l53, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l53, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l53, 12u32, 1i32)?;
                    s_i32_0 = l53;
                } else {
                    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 15usize, l31, host)?;
                    l54 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 20i32, host)?;
                    l55 = s_i32_0;
                    ops::i32_store(vm, 0, l55, 0u32, ops::i32_add(l55, 16i32))?;
                    ops::i32_store(vm, 0, l55, 4u32, 1i32)?;
                    ops::i32_store(vm, 0, l55, 8u32, 1i32)?;
                    ops::i32_store(vm, 0, l55, 12u32, 1i32)?;
                    ops::i32_store(vm, 0, l55, 16u32, l54)?;
                    s_i32_0 = l55;
                }
            }
            l56 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 18usize, l30, host)?;
            l57 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 19usize, l57, host)?;
            l58 = s_i32_0;
            l59 = l56;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
            l60 = s_i32_0;
            ops::i32_store(vm, 0, l60, 0u32, l58)?;
            ops::i32_store(vm, 0, l60, 4u32, l59)?;
            l61 = l60;
            return Ok(l61);
        } else {
        }
    }
    l62 = 0i32;
    l63 = l21;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l62, l63, host)?;
    l64 = s_i32_0;
    l65 = 0i32;
    l66 = l22;
    l67 = 1i64;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 20usize, l66, l67, host)?;
    l68 = s_i64_0;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l65, l68, host)?;
    l69 = s_i32_0;
    l70 = l0;
    l71 = l21;
    l72 = 1i64;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 11usize, l71, l72, host)?;
    l73 = s_i64_0;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l70, l73, host)?;
    l74 = s_i32_0;
    l75 = 32i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 21usize, l74, host)?;
    l76 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 22usize, l75, l76, host)?;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 8usize, s_i32_0, host)?;
    l77 = s_i64_0;
    l79 = l21;
    l80 = 1i64;
    vm.deduct_1(host)?;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 11usize, l79, l80, host)?;
    l81 = s_i64_0;
    l82 = 32i64;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 23usize, l81, l82, host)?;
    l83 = s_i64_0;
    l84 = l77;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 20usize, l83, l84, host)?;
    l78 = s_i64_0;
    'blk_7: {
        'blk_8: loop {
            vm.deduct_1(host)?;
            l85 = l78;
            l86 = 0i64;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 10usize, l85, l86, host)?;
            if ops::i32_eqz(s_i32_0) != 0 {
                break 'blk_7;
            }
            l87 = l78;
            l88 = 1i64;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 11usize, l87, l88, host)?;
            l78 = s_i64_0;
            l89 = l78;
            l90 = 5i32;
            s_i64_0 = dispatch.call_p_i64_i32_ret_i64(vm, c_map, 24usize, l89, l90, host)?;
            l91 = s_i64_0;
            l92 = l78;
            l93 = 31i64;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 25usize, l92, l93, host)?;
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 15usize, s_i64_0, host)?;
            l94 = s_i32_0;
            l95 = l0;
            l96 = l91;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l95, l96, host)?;
            l97 = s_i32_0;
            l98 = l94;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 26usize, l97, l98, host)?;
            l99 = s_i32_0;
            l100 = 1i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 27usize, l99, l100, host)?;
            l101 = s_i32_0;
            l102 = l101;
            l103 = 0i64;
            'blk_9: {
                'blk_10: loop {
                    vm.deduct_1(host)?;
                    l104 = l103;
                    l105 = l22;
                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 28usize, l104, l105, host)?;
                    if ops::i32_eqz(s_i32_0) != 0 {
                        break 'blk_9;
                    }
                    l106 = l69;
                    l107 = l103;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 29usize, l106, l107, host)?;
                    l108 = s_i32_0;
                    l109 = l108;
                    l110 = 31i32;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 26usize, l109, l110, host)?;
                    l111 = s_i32_0;
                    l112 = l69;
                    l113 = l103;
                    l114 = l108;
                    l115 = 2147483647i32;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 27usize, l114, l115, host)?;
                    l116 = s_i32_0;
                    l117 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 30usize, l116, l117, host)?;
                    l118 = s_i32_0;
                    l119 = l102;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 31usize, l118, l119, host)?;
                    l120 = s_i32_0;
                    dispatch.call_p_i32_i64_i32_ret_void(vm, c_map, 16usize, l112, l113, l120, host)?;
                    l102 = l111;
                    l121 = l103;
                    l122 = 1i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 20usize, l121, l122, host)?;
                    l103 = s_i64_0;
                    continue 'blk_10;
                    break 'blk_10;
                }
            }
            l123 = l69;
            l124 = l1;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 32usize, l123, l124, host)?;
            'blk_11: {
                if s_i32_0 != 0 {
                    l125 = 0i64;
                    l126 = 0i64;
                    'blk_12: {
                        'blk_13: loop {
                            vm.deduct_1(host)?;
                            l127 = l126;
                            l128 = l22;
                            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 33usize, l127, l128, host)?;
                            if ops::i32_eqz(s_i32_0) != 0 {
                                break 'blk_12;
                            }
                            l129 = l69;
                            l130 = l126;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 29usize, l129, l130, host)?;
                            s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 8usize, s_i32_0, host)?;
                            l131 = s_i64_0;
                            l132 = l1;
                            l133 = l126;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l132, l133, host)?;
                            s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 8usize, s_i32_0, host)?;
                            l134 = s_i64_0;
                            l135 = l125;
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 20usize, l134, l135, host)?;
                            l136 = s_i64_0;
                            l137 = l131;
                            l138 = l136;
                            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 34usize, l137, l138, host)?;
                            'blk_14: {
                                if s_i32_0 != 0 {
                                    l139 = l69;
                                    l140 = l126;
                                    l141 = l131;
                                    l142 = l136;
                                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 11usize, l141, l142, host)?;
                                    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 15usize, s_i64_0, host)?;
                                    l143 = s_i32_0;
                                    dispatch.call_p_i32_i64_i32_ret_void(vm, c_map, 16usize, l139, l140, l143, host)?;
                                    l125 = 0i64;
                                } else {
                                    l144 = l69;
                                    l145 = l126;
                                    l146 = l131;
                                    l147 = 4294967296i64;
                                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 20usize, l146, l147, host)?;
                                    l148 = s_i64_0;
                                    l149 = l136;
                                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 11usize, l148, l149, host)?;
                                    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 15usize, s_i64_0, host)?;
                                    l150 = s_i32_0;
                                    dispatch.call_p_i32_i64_i32_ret_void(vm, c_map, 16usize, l144, l145, l150, host)?;
                                    l125 = 1i64;
                                }
                            }
                            l151 = l126;
                            l152 = 1i64;
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 20usize, l151, l152, host)?;
                            l126 = s_i64_0;
                            continue 'blk_13;
                            break 'blk_13;
                        }
                    }
                    l153 = l69;
                    l154 = l22;
                    l155 = l69;
                    l156 = l22;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 29usize, l155, l156, host)?;
                    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 8usize, s_i32_0, host)?;
                    l157 = s_i64_0;
                    l158 = l125;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 11usize, l157, l158, host)?;
                    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 15usize, s_i64_0, host)?;
                    l159 = s_i32_0;
                    dispatch.call_p_i32_i64_i32_ret_void(vm, c_map, 16usize, l153, l154, l159, host)?;
                    l160 = l64;
                    l161 = l91;
                    l162 = l64;
                    l163 = l91;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 29usize, l162, l163, host)?;
                    l164 = s_i32_0;
                    l165 = 1i32;
                    l166 = l94;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 30usize, l165, l166, host)?;
                    l167 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 31usize, l164, l167, host)?;
                    l168 = s_i32_0;
                    dispatch.call_p_i32_i64_i32_ret_void(vm, c_map, 16usize, l160, l161, l168, host)?;
                } else {
                }
            }
            continue 'blk_8;
            break 'blk_8;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 18usize, l64, host)?;
    l169 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 19usize, l169, host)?;
    l170 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 18usize, l69, host)?;
    l171 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 19usize, l171, host)?;
    l172 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
    l173 = s_i32_0;
    ops::i32_store(vm, 0, l173, 0u32, l170)?;
    ops::i32_store(vm, 0, l173, 4u32, l172)?;
    l174 = l173;
    return Ok(l174);
    }

    #[inline(never)]
    pub fn f_e43f43288c7a(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut l10: i32 = 0i32;
    let mut l11: i32 = 0i32;
    let mut l12: i32 = 0i32;
    let mut l13: i32 = 0i32;
    let mut l14: i32 = 0i32;
    let mut l15: i32 = 0i32;
    let mut l16: i32 = 0i32;
    let mut l17: i32 = 0i32;
    let mut l18: i32 = 0i32;
    let mut l19: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l2 = l1;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l2, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l3 = 0i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
            l4 = s_i32_0;
            s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
            l5 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l6 = s_i32_0;
            ops::i32_store8(vm, 0, l6, 0u32, l3)?;
            ops::i32_store(vm, 0, l6, 4u32, l4)?;
            ops::i32_store8(vm, 0, l6, 8u32, l5)?;
            l7 = l6;
            return Ok(l7);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l8 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
    l9 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l8, l9, host)?;
    l10 = s_i32_0;
    l11 = 1i32;
    s_i32_0 = ops::i32_load8_u(vm, 0, l0, 0u32)?;
    l12 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l1, 0u32)?;
    l13 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l12, l13, host)?;
    l14 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l10, 0u32)?;
    l15 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l14, l15, host)?;
    l16 = s_i32_0;
    l17 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
    l18 = s_i32_0;
    ops::i32_store8(vm, 0, l18, 0u32, l11)?;
    ops::i32_store(vm, 0, l18, 4u32, l16)?;
    ops::i32_store8(vm, 0, l18, 8u32, l17)?;
    l19 = l18;
    return Ok(l19);
    }

    #[inline(never)]
    pub fn f_0cc895eb398f(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut l10: i32 = 0i32;
    let mut l11: i32 = 0i32;
    let mut l12: i32 = 0i32;
    let mut l13: i32 = 0i32;
    let mut l14: i32 = 0i32;
    let mut l15: i32 = 0i32;
    let mut l16: i32 = 0i32;
    let mut l17: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l2 = l1;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l2, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l3 = 0i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
            l4 = s_i32_0;
            s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
            l5 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l6 = s_i32_0;
            ops::i32_store8(vm, 0, l6, 0u32, l3)?;
            ops::i32_store(vm, 0, l6, 4u32, l4)?;
            ops::i32_store8(vm, 0, l6, 8u32, l5)?;
            l7 = l6;
            return Ok(l7);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l8 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
    l9 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l8, l9, host)?;
    l10 = s_i32_0;
    l11 = 1i32;
    s_i32_0 = ops::i32_load8_u(vm, 0, l0, 0u32)?;
    l12 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l10, 4u32)?;
    l13 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l12, l13, host)?;
    l14 = s_i32_0;
    l15 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
    l16 = s_i32_0;
    ops::i32_store8(vm, 0, l16, 0u32, l11)?;
    ops::i32_store(vm, 0, l16, 4u32, l14)?;
    ops::i32_store8(vm, 0, l16, 8u32, l15)?;
    l17 = l16;
    return Ok(l17);
    }

    #[inline(never)]
    pub fn f_cc9f3ba29873(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut l10: i32 = 0i32;
    let mut l11: i32 = 0i32;
    let mut l12: i32 = 0i32;
    let mut l13: i32 = 0i32;
    let mut l14: i32 = 0i32;
    let mut l15: i32 = 0i32;
    let mut l16: i32 = 0i32;
    let mut l17: i32 = 0i32;
    let mut l18: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l2 = l0;
    l3 = l1;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l2, l3, host)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l4, 0u32)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l5 = l4;
            return Ok(l5);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l4, 4u32)?;
    l6 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l6, 0u32)?;
    'blk_2: {
        if s_i32_0 != 0 {
            l7 = 1i32;
            l8 = l6;
            l9 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l9, host)?;
            l10 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l8, l10, host)?;
            l11 = s_i32_0;
            l12 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 12i32, host)?;
            l13 = s_i32_0;
            ops::i32_store8(vm, 0, l13, 0u32, l7)?;
            ops::i32_store(vm, 0, l13, 4u32, l11)?;
            ops::i32_store8(vm, 0, l13, 8u32, l12)?;
            s_i32_0 = l13;
        } else {
            l14 = 1i32;
            l15 = l6;
            l16 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 12i32, host)?;
            l17 = s_i32_0;
            ops::i32_store8(vm, 0, l17, 0u32, l14)?;
            ops::i32_store(vm, 0, l17, 4u32, l15)?;
            ops::i32_store8(vm, 0, l17, 8u32, l16)?;
            s_i32_0 = l17;
        }
    }
    l18 = s_i32_0;
    return Ok(l18);
    }

    #[inline(never)]
    pub fn f_00600916f445_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i64 = 0i64;
    let mut l5: i64 = 0i64;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut l10: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l2 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
    l3 = s_i32_0;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l3, host)?;
            l4 = s_i64_0;
            l5 = 0i64;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, l4, l5, host)?;
            if ops::i32_eqz(s_i32_0) != 0 {
                break 'blk_1;
            }
            l6 = l2;
            l7 = l3;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l6, l7, host)?;
            l8 = s_i32_0;
            l2 = l3;
            s_i32_0 = ops::i32_load(vm, 0, l8, 4u32)?;
            l3 = s_i32_0;
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l9 = 0i32;
    l10 = l2;
    let __t0 = l9;
    let __t1 = l10;
    return dispatch.tail_step_p_i32_i32_ret_i32(c_map, 4usize, __t0, __t1);
    }

    #[inline(never)]
    pub fn f_00600916f445(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_00600916f445_step(vm, dispatch, g_map, c_map, p0, p1, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_30cc389c0f84_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l1 = l0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l1, host)?;
    l2 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l2, 0u32)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            return Err(WasmTrap::Unreachable);
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l2, 4u32)?;
            l3 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l3, host)?;
            l4 = s_i32_0;
            let __t0 = l4;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 4usize, __t0);
        }
    }
    return Err(WasmTrap::Unreachable);
    }

    #[inline(never)]
    pub fn f_30cc389c0f84(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_30cc389c0f84_step(vm, dispatch, g_map, c_map, p0, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_1021edbb353f_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i64 = 0i64;
    let mut l1: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l0 = 0i64;
    l1 = 0i64;
    let __t0 = l0;
    let __t1 = l1;
    return dispatch.tail_step_p_i64_i64_ret_i32(c_map, 1usize, __t0, __t1);
    }

    #[inline(never)]
    pub fn f_1021edbb353f(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_1021edbb353f_step(vm, dispatch, g_map, c_map, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_2a0326e0e53a_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i64 = p0;
    let mut l1: i64 = 0i64;
    let mut l2: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l1 = l0;
    l2 = 0i64;
    let __t0 = l1;
    let __t1 = l2;
    return dispatch.tail_step_p_i64_i64_ret_i32(c_map, 1usize, __t0, __t1);
    }

    #[inline(never)]
    pub fn f_2a0326e0e53a(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_2a0326e0e53a_step(vm, dispatch, g_map, c_map, p0, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_a2b8a12efcb9(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = 0i32;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l0 = 0i32;
    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 1usize, host)?;
    l1 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l2 = s_i32_0;
    ops::i32_store(vm, 0, l2, 0u32, ops::i32_add(l2, 16i32))?;
    ops::i32_store(vm, 0, l2, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l2, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l2, 12u32, 1i32)?;
    l3 = l2;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
    l4 = s_i32_0;
    ops::i32_store8(vm, 0, l4, 0u32, l0)?;
    ops::i32_store(vm, 0, l4, 4u32, l1)?;
    ops::i32_store(vm, 0, l4, 8u32, l3)?;
    l5 = l4;
    return Ok(l5);
    }

    #[inline(never)]
    pub fn f_a82d411b4c2d(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l1 = l0;
    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 1usize, host)?;
    l2 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l3 = s_i32_0;
    ops::i32_store(vm, 0, l3, 0u32, ops::i32_add(l3, 16i32))?;
    ops::i32_store(vm, 0, l3, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l3, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l3, 12u32, 1i32)?;
    l4 = l3;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
    l5 = s_i32_0;
    ops::i32_store8(vm, 0, l5, 0u32, l1)?;
    ops::i32_store(vm, 0, l5, 4u32, l2)?;
    ops::i32_store(vm, 0, l5, 8u32, l4)?;
    l6 = l5;
    return Ok(l6);
    }

    #[inline(never)]
    pub fn f_76503d988970(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l1 = l0;
    l2 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l3 = s_i32_0;
    ops::i32_store(vm, 0, l3, 0u32, ops::i32_add(l3, 16i32))?;
    ops::i32_store(vm, 0, l3, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l3, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l3, 12u32, 1i32)?;
    l4 = l3;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
    l5 = s_i32_0;
    ops::i32_store8(vm, 0, l5, 0u32, l1)?;
    ops::i32_store(vm, 0, l5, 4u32, l2)?;
    ops::i32_store(vm, 0, l5, 8u32, l4)?;
    l6 = l5;
    return Ok(l6);
    }

    #[inline(never)]
    pub fn f_ccb2b153e0b3(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l2 = l0;
    l3 = 0i32;
    l4 = l1;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
    l5 = s_i32_0;
    ops::i32_store(vm, 0, l5, 0u32, ops::i32_add(l5, 16i32))?;
    ops::i32_store(vm, 0, l5, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l5, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l5, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l5, 16u32, l4)?;
    l6 = l5;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
    l7 = s_i32_0;
    ops::i32_store8(vm, 0, l7, 0u32, l2)?;
    ops::i32_store(vm, 0, l7, 4u32, l3)?;
    ops::i32_store(vm, 0, l7, 8u32, l6)?;
    l8 = l7;
    return Ok(l8);
    }

    #[inline(never)]
    pub fn f_e3c76975f3b3(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, p6: i32, p7: i32, p8: i32, p9: i32, p10: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = p3;
    let mut l4: i32 = p4;
    let mut l5: i32 = p5;
    let mut l6: i32 = p6;
    let mut l7: i32 = p7;
    let mut l8: i32 = p8;
    let mut l9: i32 = p9;
    let mut l10: i32 = p10;
    let mut l11: i32 = 0i32;
    let mut l12: i32 = 0i32;
    let mut l13: i32 = 0i32;
    let mut l14: i32 = 0i32;
    let mut l15: i32 = 0i32;
    let mut l16: i32 = 0i32;
    let mut l17: i32 = 0i32;
    let mut l18: i32 = 0i32;
    let mut l19: i32 = 0i32;
    let mut l20: i32 = 0i32;
    let mut l21: i32 = 0i32;
    let mut l22: i32 = 0i32;
    let mut l23: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l11 = l0;
    l12 = l1;
    l13 = l2;
    l14 = l3;
    l15 = l4;
    l16 = l5;
    l17 = l6;
    l18 = l7;
    l19 = l8;
    l20 = l9;
    l21 = l10;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 44i32, host)?;
    l22 = s_i32_0;
    ops::i32_store8(vm, 0, l22, 0u32, l11)?;
    ops::i32_store(vm, 0, l22, 4u32, l12)?;
    ops::i32_store(vm, 0, l22, 8u32, l13)?;
    ops::i32_store(vm, 0, l22, 12u32, l14)?;
    ops::i32_store(vm, 0, l22, 16u32, l15)?;
    ops::i32_store(vm, 0, l22, 20u32, l16)?;
    ops::i32_store(vm, 0, l22, 24u32, l17)?;
    ops::i32_store(vm, 0, l22, 28u32, l18)?;
    ops::i32_store(vm, 0, l22, 32u32, l19)?;
    ops::i32_store(vm, 0, l22, 36u32, l20)?;
    ops::i32_store(vm, 0, l22, 40u32, l21)?;
    l23 = l22;
    return Ok(l23);
    }

    #[inline(never)]
    pub fn f_2d4bea653001_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut l10: i32 = 0i32;
    let mut l11: i32 = 0i32;
    let mut l12: i32 = 0i32;
    let mut l13: i32 = 0i32;
    let mut l14: i32 = 0i32;
    let mut l15: i32 = 0i32;
    let mut l16: i32 = 0i32;
    let mut l17: i32 = 0i32;
    let mut l18: i32 = 0i32;
    let mut l19: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l3 = l0;
    l4 = l1;
    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 1usize, host)?;
    l5 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l6 = s_i32_0;
    ops::i32_store(vm, 0, l6, 0u32, ops::i32_add(l6, 16i32))?;
    ops::i32_store(vm, 0, l6, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l6, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l6, 12u32, 1i32)?;
    l7 = l6;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l8 = s_i32_0;
    ops::i32_store(vm, 0, l8, 0u32, ops::i32_add(l8, 16i32))?;
    ops::i32_store(vm, 0, l8, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l8, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l8, 12u32, 1i32)?;
    l9 = l8;
    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 3usize, host)?;
    l10 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l11 = s_i32_0;
    ops::i32_store(vm, 0, l11, 0u32, ops::i32_add(l11, 16i32))?;
    ops::i32_store(vm, 0, l11, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l11, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l11, 12u32, 1i32)?;
    l12 = l11;
    l13 = l2;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l14 = s_i32_0;
    ops::i32_store(vm, 0, l14, 0u32, ops::i32_add(l14, 16i32))?;
    ops::i32_store(vm, 0, l14, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l14, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l14, 12u32, 1i32)?;
    l15 = l14;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l16 = s_i32_0;
    ops::i32_store(vm, 0, l16, 0u32, ops::i32_add(l16, 16i32))?;
    ops::i32_store(vm, 0, l16, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l16, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l16, 12u32, 1i32)?;
    l17 = l16;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l18 = s_i32_0;
    ops::i32_store(vm, 0, l18, 0u32, ops::i32_add(l18, 16i32))?;
    ops::i32_store(vm, 0, l18, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l18, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l18, 12u32, 1i32)?;
    l19 = l18;
    let __t0 = l3;
    let __t1 = l4;
    let __t2 = l5;
    let __t3 = l7;
    let __t4 = l9;
    let __t5 = l10;
    let __t6 = l12;
    let __t7 = l13;
    let __t8 = l15;
    let __t9 = l17;
    let __t10 = l19;
    return dispatch.tail_step_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32(c_map, 4usize, __t0, __t1, __t2, __t3, __t4, __t5, __t6, __t7, __t8, __t9, __t10);
    }

    #[inline(never)]
    pub fn f_2d4bea653001(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_2d4bea653001_step(vm, dispatch, g_map, c_map, p0, p1, p2, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_1872fa47db22_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = 0i32;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l0 = 24i32;
    l1 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l2 = s_i32_0;
    ops::i32_store(vm, 0, l2, 0u32, ops::i32_add(l2, 16i32))?;
    ops::i32_store(vm, 0, l2, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l2, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l2, 12u32, 1i32)?;
    l3 = l2;
    let __t0 = l0;
    let __t1 = l1;
    let __t2 = l3;
    return dispatch.tail_step_p_i32_i32_i32_ret_i32(c_map, 2usize, __t0, __t1, __t2);
    }

    #[inline(never)]
    pub fn f_1872fa47db22(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_1872fa47db22_step(vm, dispatch, g_map, c_map, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_36e828307b80(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l2 = l0;
    l3 = l1;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l3, host)?;
    l4 = s_i32_0;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l2, l4, host)?;
    return Ok(());
    }

    #[inline(never)]
    pub fn f_2e7d1ac59962_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_void, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l2 = l0;
    'blk_1: {
        if l1 != 0 {
            s_i32_0 = 517i32;
        } else {
            s_i32_0 = 518i32;
        }
    }
    l3 = s_i32_0;
    let __t0 = l2;
    let __t1 = l3;
    return dispatch.tail_step_p_i32_i32_ret_void(c_map, 1usize, __t0, __t1);
    }

    #[inline(never)]
    pub fn f_2e7d1ac59962(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
        let step = Self::f_2e7d1ac59962_step(vm, dispatch, g_map, c_map, p0, p1, host)?;
        dispatch.trampoline_void(vm, step, host)
    }

    #[inline(never)]
    pub fn f_097fdb4aa362(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l2 = l0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l1, 0u32)?;
    l3 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
    l4 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l3, l4, host)?;
    l5 = s_i32_0;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l2, l5, host)?;
    return Ok(());
    }

    #[inline(never)]
    pub fn f_39748ca72535_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_void, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load8_u(vm, 0, l1, 0u32)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l2 = l0;
            s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
            l3 = s_i32_0;
            let __t0 = l2;
            let __t1 = l3;
            return dispatch.tail_step_p_i32_i32_ret_void(c_map, 1usize, __t0, __t1);
        } else {
            l4 = l0;
            s_i32_0 = ops::i32_load(vm, 0, l1, 8u32)?;
            l5 = s_i32_0;
            let __t2 = l4;
            let __t3 = l5;
            return dispatch.tail_step_p_i32_i32_ret_void(c_map, 2usize, __t2, __t3);
        }
    }
    return Err(WasmTrap::Unreachable);
    }

    #[inline(never)]
    pub fn f_39748ca72535(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
        let step = Self::f_39748ca72535_step(vm, dispatch, g_map, c_map, p0, p1, host)?;
        dispatch.trampoline_void(vm, step, host)
    }

    #[inline(never)]
    pub fn f_e96ea9dc193f(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i64 = 0i64;
    let mut l4: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l2 = l0;
    l3 = l1;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, l3, host)?;
    l4 = s_i32_0;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l2, l4, host)?;
    return Ok(());
    }

    #[inline(never)]
    pub fn f_4bde2032203a(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i64 = p2;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i64 = 0i64;
    let mut l6: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l3 = l0;
    l4 = l1;
    l5 = l2;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l4, l5, host)?;
    l6 = s_i32_0;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l3, l6, host)?;
    return Ok(());
    }

    #[inline(never)]
    pub fn f_f8ad94c0c56e(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i64 = p0;
    let mut l1: i64 = 0i64;
    let mut l2: i64 = 0i64;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i64 = 0i64;
    let mut l7: i64 = 0i64;
    let mut l8: i64 = 0i64;
    let mut l9: i32 = 0i32;
    let mut l10: i32 = 0i32;
    let mut l11: i64 = 0i64;
    let mut l12: i64 = 0i64;
    let mut l13: i32 = 0i32;
    let mut l14: i32 = 0i32;
    let mut l15: i64 = 0i64;
    let mut l16: i64 = 0i64;
    let mut l17: i32 = 0i32;
    let mut l18: i64 = 0i64;
    let mut l19: i64 = 0i64;
    let mut l20: i64 = 0i64;
    let mut l21: i64 = 0i64;
    let mut l22: i64 = 0i64;
    let mut l23: i32 = 0i32;
    let mut l24: i32 = 0i32;
    let mut l25: i64 = 0i64;
    let mut l26: i32 = 0i32;
    let mut l27: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l1 = l0;
    l2 = 0i64;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 1usize, l1, l2, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 17i32, host)?;
            l3 = s_i32_0;
            ops::i32_store(vm, 0, l3, 0u32, ops::i32_add(l3, 16i32))?;
            ops::i32_store(vm, 0, l3, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l3, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l3, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l3, 16u32, 48i32)?;
            l4 = l3;
            return Ok(l4);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, 20i64, host)?;
    l5 = s_i32_0;
    l6 = l0;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            l7 = l6;
            l8 = 0i64;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 4usize, l7, l8, host)?;
            if ops::i32_eqz(s_i32_0) != 0 {
                break 'blk_2;
            }
            l9 = l5;
            l10 = 48i32;
            l11 = l6;
            l12 = 10i64;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l11, l12, host)?;
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 6usize, s_i64_0, host)?;
            l13 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l10, l13, host)?;
            l14 = s_i32_0;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l9, l14, host)?;
            l15 = l6;
            l16 = 10i64;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 9usize, l15, l16, host)?;
            l6 = s_i64_0;
            continue 'blk_3;
            break 'blk_3;
        }
    }
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 10usize, l5, host)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, s_i64_0, host)?;
    l17 = s_i32_0;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 10usize, l5, host)?;
    l18 = s_i64_0;
    'blk_4: {
        'blk_5: loop {
            vm.deduct_1(host)?;
            l19 = l18;
            l20 = 0i64;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 4usize, l19, l20, host)?;
            if ops::i32_eqz(s_i32_0) != 0 {
                break 'blk_4;
            }
            l21 = l18;
            l22 = 1i64;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 11usize, l21, l22, host)?;
            l18 = s_i64_0;
            l23 = l17;
            l24 = l5;
            l25 = l18;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 12usize, l24, l25, host)?;
            l26 = s_i32_0;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l23, l26, host)?;
            continue 'blk_5;
            break 'blk_5;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, l17, host)?;
    l27 = s_i32_0;
    return Ok(l27);
    }

    #[inline(never)]
    pub fn f_137a76fa0ea3(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i64 = 0i64;
    let mut l3: i64 = 0i64;
    let mut l4: i32 = 0i32;
    let mut l5: i64 = 0i64;
    let mut l6: i64 = 0i64;
    let mut l7: i64 = 0i64;
    let mut l8: i64 = 0i64;
    let mut l9: i32 = 0i32;
    let mut l10: i32 = 0i32;
    let mut l11: i64 = 0i64;
    let mut l12: i32 = 0i32;
    let mut l13: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l1 = l0;
    l2 = 0i64;
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l1, l2, host)?;
    l3 = s_i64_0;
    l4 = l0;
    l5 = 0i64;
    l6 = l3;
    l7 = 1i64;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 2usize, l6, l7, host)?;
    l8 = s_i64_0;
    dispatch.call_p_i32_i64_i64_ret_void(vm, c_map, 3usize, l4, l5, l8, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 22i32, host)?;
    l9 = s_i32_0;
    ops::i32_store(vm, 0, l9, 0u32, ops::i32_add(l9, 16i32))?;
    ops::i32_store(vm, 0, l9, 4u32, 6i32)?;
    ops::i32_store(vm, 0, l9, 8u32, 6i32)?;
    ops::i32_store(vm, 0, l9, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l9, 16u32, 95i32)?;
    ops::i32_store8(vm, 0, l9, 17u32, 95i32)?;
    ops::i32_store8(vm, 0, l9, 18u32, 115i32)?;
    ops::i32_store8(vm, 0, l9, 19u32, 114i32)?;
    ops::i32_store8(vm, 0, l9, 20u32, 95i32)?;
    ops::i32_store8(vm, 0, l9, 21u32, 103i32)?;
    l10 = l9;
    l11 = l3;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 5usize, l11, host)?;
    l12 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l10, l12, host)?;
    l13 = s_i32_0;
    return Ok(l13);
    }

    #[inline(never)]
    pub fn f_935263223d9f(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i64 = 0i64;
    let mut l3: i64 = 0i64;
    let mut l4: i64 = 0i64;
    let mut l5: i64 = 0i64;
    let mut l6: i64 = 0i64;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut l10: i64 = 0i64;
    let mut l11: i32 = 0i32;
    let mut l12: i32 = 0i32;
    let mut l13: i32 = 0i32;
    let mut l14: i32 = 0i32;
    let mut l15: i32 = 0i32;
    let mut l16: i32 = 0i32;
    let mut l17: i64 = 0i64;
    let mut l18: i32 = 0i32;
    let mut l19: i64 = 0i64;
    let mut l20: i64 = 0i64;
    let mut l21: i32 = 0i32;
    let mut l22: i64 = 0i64;
    let mut l23: i64 = 0i64;
    let mut l24: i32 = 0i32;
    let mut l25: i64 = 0i64;
    let mut l26: i32 = 0i32;
    let mut l27: i64 = 0i64;
    let mut l28: i64 = 0i64;
    let mut l29: i32 = 0i32;
    let mut l30: i32 = 0i32;
    let mut l31: i64 = 0i64;
    let mut l32: i32 = 0i32;
    let mut l33: i64 = 0i64;
    let mut l34: i64 = 0i64;
    let mut l35: i32 = 0i32;
    let mut l36: i64 = 0i64;
    let mut l37: i64 = 0i64;
    let mut l38: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, 32i64, host)?;
    l1 = s_i32_0;
    l2 = 0i64;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            l3 = l2;
            s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 2usize, l0, host)?;
            l4 = s_i64_0;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 3usize, l3, l4, host)?;
            if ops::i32_eqz(s_i32_0) != 0 {
                break 'blk_1;
            }
            l5 = l2;
            l6 = 0i64;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 4usize, l5, l6, host)?;
            'blk_3: {
                if s_i32_0 != 0 {
                    l7 = l1;
                    l8 = 47i32;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l7, l8, host)?;
                } else {
                }
            }
            l9 = l0;
            l10 = l2;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l9, l10, host)?;
            l11 = s_i32_0;
            l12 = l11;
            s_i32_0 = ops::i32_load(vm, 0, l12, 0u32)?;
            l13 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l12, 4u32)?;
            l14 = s_i32_0;
            l15 = 0i32;
            'blk_4: {
                'blk_5: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l15, l14) != 0 {
                        break 'blk_4;
                    }
                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l13, ops::i32_mul(l15, 4i32)), 0u32)?;
                    l16 = s_i32_0;
                    'blk_6: {
                        s_i64_0 = ops::i64_load(vm, 0, l16, 0u32)?;
                        l17 = s_i64_0;
                        l18 = l1;
                        l19 = l17;
                        l20 = 255i64;
                        s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 7usize, l19, l20, host)?;
                        s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 8usize, s_i64_0, host)?;
                        l21 = s_i32_0;
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l18, l21, host)?;
                        l22 = l17;
                        l23 = 255i64;
                        s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 4usize, l22, l23, host)?;
                        'blk_7: {
                            if s_i32_0 != 0 {
                                l24 = l1;
                                l25 = l17;
                                l26 = 8i32;
                                s_i64_0 = dispatch.call_p_i64_i32_ret_i64(vm, c_map, 9usize, l25, l26, host)?;
                                l27 = s_i64_0;
                                l28 = 255i64;
                                s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 7usize, l27, l28, host)?;
                                s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 8usize, s_i64_0, host)?;
                                l29 = s_i32_0;
                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l24, l29, host)?;
                                l30 = l1;
                                l31 = l17;
                                l32 = 16i32;
                                s_i64_0 = dispatch.call_p_i64_i32_ret_i64(vm, c_map, 9usize, l31, l32, host)?;
                                l33 = s_i64_0;
                                l34 = 255i64;
                                s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 7usize, l33, l34, host)?;
                                s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 8usize, s_i64_0, host)?;
                                l35 = s_i32_0;
                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l30, l35, host)?;
                            } else {
                            }
                        }
                    }
                    l15 = ops::i32_add(l15, 1i32);
                    continue 'blk_5;
                    break 'blk_5;
                }
            }
            l36 = l2;
            l37 = 1i64;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 10usize, l36, l37, host)?;
            l2 = s_i64_0;
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l1, host)?;
    l38 = s_i32_0;
    return Ok(l38);
    }

    #[inline(never)]
    pub fn f_0b31828900ec_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_void, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut l10: i32 = 0i32;
    let mut l11: i32 = 0i32;
    let mut l12: i32 = 0i32;
    let mut l13: i32 = 0i32;
    let mut l14: i64 = 0i64;
    let mut l15: i64 = 0i64;
    let mut l16: i64 = 0i64;
    let mut l17: i64 = 0i64;
    let mut l18: i64 = 0i64;
    let mut l19: i32 = 0i32;
    let mut l20: i32 = 0i32;
    let mut l21: i32 = 0i32;
    let mut l22: i32 = 0i32;
    let mut l23: i32 = 0i32;
    let mut l24: i32 = 0i32;
    let mut l25: i32 = 0i32;
    let mut l26: i32 = 0i32;
    let mut l27: i32 = 0i32;
    let mut l28: i32 = 0i32;
    let mut l29: i64 = 0i64;
    let mut l30: i32 = 0i32;
    let mut l31: i32 = 0i32;
    let mut l32: i32 = 0i32;
    let mut l33: i32 = 0i32;
    let mut l34: i64 = 0i64;
    let mut l35: i64 = 0i64;
    let mut l36: i32 = 0i32;
    let mut l37: i32 = 0i32;
    let mut l38: i32 = 0i32;
    let mut l39: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l2 = l0;
    l3 = 511i32;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l2, l3, host)?;
    l4 = l0;
    l5 = 229i32;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l4, l5, host)?;
    l6 = l0;
    l7 = 310i32;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l6, l7, host)?;
    l8 = l0;
    l9 = 516i32;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l8, l9, host)?;
    l10 = l0;
    l11 = 228i32;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l10, l11, host)?;
    l12 = l0;
    l13 = 513i32;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l12, l13, host)?;
    l14 = 0i64;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            l15 = l14;
            s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 3usize, l1, host)?;
            l16 = s_i64_0;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 4usize, l15, l16, host)?;
            if ops::i32_eqz(s_i32_0) != 0 {
                break 'blk_1;
            }
            l17 = l14;
            l18 = 0i64;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 5usize, l17, l18, host)?;
            'blk_3: {
                if s_i32_0 != 0 {
                    l19 = l0;
                    l20 = 513i32;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l19, l20, host)?;
                } else {
                }
            }
            l21 = l0;
            l22 = 511i32;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l21, l22, host)?;
            l23 = l0;
            l24 = 228i32;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l23, l24, host)?;
            l25 = l0;
            l26 = 264i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l26, host)?;
            l27 = s_i32_0;
            l28 = l1;
            l29 = l14;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l28, l29, host)?;
            l30 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l27, l30, host)?;
            l31 = s_i32_0;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l25, l31, host)?;
            l32 = l0;
            l33 = 512i32;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l32, l33, host)?;
            l34 = l14;
            l35 = 1i64;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 10usize, l34, l35, host)?;
            l14 = s_i64_0;
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l36 = l0;
    l37 = 311i32;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l36, l37, host)?;
    l38 = l0;
    l39 = 512i32;
    let __t0 = l38;
    let __t1 = l39;
    return dispatch.tail_step_p_i32_i32_ret_void(c_map, 1usize, __t0, __t1);
    }

    #[inline(never)]
    pub fn f_0b31828900ec(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
        let step = Self::f_0b31828900ec_step(vm, dispatch, g_map, c_map, p0, p1, host)?;
        dispatch.trampoline_void(vm, step, host)
    }

    #[inline(never)]
    pub fn f_e696b6c06c6f(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = 0i32;
    let mut l4: i64 = 0i64;
    let mut l5: i64 = 0i64;
    let mut l6: i64 = 0i64;
    let mut l7: i64 = 0i64;
    let mut l8: i32 = 0i32;
    let mut l9: i64 = 0i64;
    let mut l10: i32 = 0i32;
    let mut l11: i32 = 0i32;
    let mut l12: i32 = 0i32;
    let mut l13: i64 = 0i64;
    let mut l14: i64 = 0i64;
    let mut l15: i64 = 0i64;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l3 = l0;
    l4 = l1;
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l3, l4, host)?;
    l5 = s_i64_0;
    l6 = l5;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 2usize, l0, host)?;
    l7 = s_i64_0;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 3usize, l6, l7, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            l8 = l0;
            l9 = l5;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l8, l9, host)?;
            l10 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l10, host)?;
            l11 = s_i32_0;
            l12 = l2;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l11, l12, host)?;
        }
    }
    'blk_2: {
        if s_i32_0 != 0 {
            return Err(WasmTrap::Unreachable);
        } else {
            l13 = l5;
            l14 = 1i64;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 7usize, l13, l14, host)?;
        }
    }
    l15 = s_i64_0;
    return Ok(l15);
    }

    #[inline(never)]
    pub fn f_538c9d59abd0(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i64 = 0i64;
    let mut l4: i64 = 0i64;
    let mut l5: i64 = 0i64;
    let mut l6: i64 = 0i64;
    let mut l7: i32 = 0i32;
    let mut l8: i64 = 0i64;
    let mut l9: i32 = 0i32;
    let mut l10: i32 = 0i32;
    let mut l11: i32 = 0i32;
    let mut l12: i32 = 0i32;
    let mut l13: i32 = 0i32;
    let mut l14: i64 = 0i64;
    let mut l15: i64 = 0i64;
    let mut l16: i64 = 0i64;
    let mut l17: i32 = 0i32;
    let mut l18: i32 = 0i32;
    let mut l19: i32 = 0i32;
    let mut l20: i32 = 0i32;
    let mut l21: i64 = 0i64;
    let mut l22: i64 = 0i64;
    let mut l23: i64 = 0i64;
    let mut l24: i32 = 0i32;
    let mut l25: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l2 = l0;
    l3 = l1;
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l2, l3, host)?;
    l4 = s_i64_0;
    l5 = l4;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 2usize, l0, host)?;
    l6 = s_i64_0;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 3usize, l5, l6, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            return Err(WasmTrap::Unreachable);
        } else {
        }
    }
    l7 = l0;
    l8 = l4;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l7, l8, host)?;
    l9 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l9, host)?;
    l10 = s_i32_0;
    l11 = l10;
    l12 = 517i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l11, l12, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            l13 = 1i32;
            l14 = l4;
            l15 = 1i64;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 7usize, l14, l15, host)?;
            l16 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
            l17 = s_i32_0;
            ops::i32_store8(vm, 0, l17, 0u32, l13)?;
            ops::i64_store(vm, 0, l17, 8u32, l16)?;
            s_i32_0 = l17;
        } else {
            l18 = l10;
            l19 = 518i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l18, l19, host)?;
            'blk_3: {
                if s_i32_0 != 0 {
                    l20 = 0i32;
                    l21 = l4;
                    l22 = 1i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 7usize, l21, l22, host)?;
                    l23 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
                    l24 = s_i32_0;
                    ops::i32_store8(vm, 0, l24, 0u32, l20)?;
                    ops::i64_store(vm, 0, l24, 8u32, l23)?;
                    s_i32_0 = l24;
                } else {
                    return Err(WasmTrap::Unreachable);
                }
            }
        }
    }
    l25 = s_i32_0;
    return Ok(l25);
    }

    #[inline(never)]
    pub fn f_8a66666b8c44(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i64 = 0i64;
    let mut l4: i64 = 0i64;
    let mut l5: i64 = 0i64;
    let mut l6: i64 = 0i64;
    let mut l7: i32 = 0i32;
    let mut l8: i64 = 0i64;
    let mut l9: i32 = 0i32;
    let mut l10: i32 = 0i32;
    let mut l11: i32 = 0i32;
    let mut l12: i32 = 0i32;
    let mut l13: i32 = 0i32;
    let mut l14: i32 = 0i32;
    let mut l15: i32 = 0i32;
    let mut l16: i64 = 0i64;
    let mut l17: i64 = 0i64;
    let mut l18: i64 = 0i64;
    let mut l19: i32 = 0i32;
    let mut l20: i32 = 0i32;
    let mut l21: i32 = 0i32;
    let mut l22: i64 = 0i64;
    let mut l23: i32 = 0i32;
    let mut l24: i32 = 0i32;
    let mut l25: i32 = 0i32;
    let mut l26: i32 = 0i32;
    let mut l27: i32 = 0i32;
    let mut l28: i64 = 0i64;
    let mut l29: i32 = 0i32;
    let mut l30: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l2 = l0;
    l3 = l1;
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l2, l3, host)?;
    l4 = s_i64_0;
    l5 = l4;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 2usize, l0, host)?;
    l6 = s_i64_0;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 3usize, l5, l6, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            return Err(WasmTrap::Unreachable);
        } else {
        }
    }
    l7 = l0;
    l8 = l4;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l7, l8, host)?;
    l9 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l9, host)?;
    l10 = s_i32_0;
    l11 = 316i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l10, l11, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            l12 = 0i32;
            s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 7usize, host)?;
            l13 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 8i32, host)?;
            l14 = s_i32_0;
            ops::i32_store8(vm, 0, l14, 0u32, l12)?;
            ops::i32_store(vm, 0, l14, 4u32, l13)?;
            l15 = l14;
            l16 = l4;
            l17 = 1i64;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 9usize, l16, l17, host)?;
            l18 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
            l19 = s_i32_0;
            ops::i32_store(vm, 0, l19, 0u32, l15)?;
            ops::i64_store(vm, 0, l19, 8u32, l18)?;
            l20 = l19;
            return Ok(l20);
        } else {
        }
    }
    l21 = l0;
    l22 = l4;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 10usize, l21, l22, host)?;
    l23 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l23, 0u32)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, s_i32_0, host)?;
    'blk_3: {
        if s_i32_0 != 0 {
            return Err(WasmTrap::Unreachable);
        } else {
            l24 = 1i32;
            s_i32_0 = ops::i32_load(vm, 0, l23, 4u32)?;
            l25 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 8i32, host)?;
            l26 = s_i32_0;
            ops::i32_store8(vm, 0, l26, 0u32, l24)?;
            ops::i32_store(vm, 0, l26, 4u32, l25)?;
            l27 = l26;
            s_i64_0 = ops::i64_load(vm, 0, l23, 8u32)?;
            l28 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
            l29 = s_i32_0;
            ops::i32_store(vm, 0, l29, 0u32, l27)?;
            ops::i64_store(vm, 0, l29, 8u32, l28)?;
            s_i32_0 = l29;
        }
    }
    l30 = s_i32_0;
    return Ok(l30);
    }

    #[inline(never)]
    pub fn f_544186fccd95(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i64 = 0i64;
    let mut l4: i64 = 0i64;
    let mut l5: i32 = 0i32;
    let mut l6: i64 = 0i64;
    let mut l7: i32 = 0i32;
    let mut l8: i64 = 0i64;
    let mut l9: i64 = 0i64;
    let mut l10: i32 = 0i32;
    let mut l11: i64 = 0i64;
    let mut l12: i32 = 0i32;
    let mut l13: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l2 = l0;
    l3 = l1;
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l2, l3, host)?;
    l4 = s_i64_0;
    l5 = l0;
    l6 = l4;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l5, l6, host)?;
    l7 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l7, 0u32)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l7, 4u32)?;
            s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 4usize, s_i32_0, host)?;
            l8 = s_i64_0;
            l9 = 0i64;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 5usize, l8, l9, host)?;
        }
    }
    'blk_2: {
        if s_i32_0 != 0 {
            return Err(WasmTrap::Unreachable);
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l7, 4u32)?;
            l10 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l7, 8u32)?;
            l11 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 16i32, host)?;
            l12 = s_i32_0;
            ops::i32_store(vm, 0, l12, 0u32, l10)?;
            ops::i64_store(vm, 0, l12, 8u32, l11)?;
            s_i32_0 = l12;
        }
    }
    l13 = s_i32_0;
    return Ok(l13);
    }

    #[inline(never)]
    pub fn f_992fae33d9ea(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i64 = 0i64;
    let mut l4: i64 = 0i64;
    let mut l5: i64 = 0i64;
    let mut l6: i64 = 0i64;
    let mut l7: i32 = 0i32;
    let mut l8: i64 = 0i64;
    let mut l9: i32 = 0i32;
    let mut l10: i32 = 0i32;
    let mut l11: i32 = 0i32;
    let mut l12: i32 = 0i32;
    let mut l13: i64 = 0i64;
    let mut l14: i32 = 0i32;
    let mut l15: i32 = 0i32;
    let mut l16: i32 = 0i32;
    let mut l17: i32 = 0i32;
    let mut l18: i32 = 0i32;
    let mut l19: i32 = 0i32;
    let mut l20: i64 = 0i64;
    let mut l21: i32 = 0i32;
    let mut l22: i32 = 0i32;
    let mut l23: i64 = 0i64;
    let mut l24: i32 = 0i32;
    let mut l25: i32 = 0i32;
    let mut l26: i32 = 0i32;
    let mut l27: i32 = 0i32;
    let mut l28: i32 = 0i32;
    let mut l29: i32 = 0i32;
    let mut l30: i32 = 0i32;
    let mut l31: i64 = 0i64;
    let mut l32: i32 = 0i32;
    let mut l33: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l2 = l0;
    l3 = l1;
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l2, l3, host)?;
    l4 = s_i64_0;
    l5 = l4;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 2usize, l0, host)?;
    l6 = s_i64_0;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 3usize, l5, l6, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            return Err(WasmTrap::Unreachable);
        } else {
        }
    }
    l7 = l0;
    l8 = l4;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l7, l8, host)?;
    l9 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l9, host)?;
    l10 = s_i32_0;
    l11 = 270i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l10, l11, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            l12 = l0;
            l13 = l4;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l12, l13, host)?;
            l14 = s_i32_0;
            l15 = 0i32;
            s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 8usize, host)?;
            l16 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l14, 0u32)?;
            l17 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 12i32, host)?;
            l18 = s_i32_0;
            ops::i32_store8(vm, 0, l18, 0u32, l15)?;
            ops::i32_store(vm, 0, l18, 4u32, l16)?;
            ops::i32_store(vm, 0, l18, 8u32, l17)?;
            l19 = l18;
            s_i64_0 = ops::i64_load(vm, 0, l14, 8u32)?;
            l20 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 16i32, host)?;
            l21 = s_i32_0;
            ops::i32_store(vm, 0, l21, 0u32, l19)?;
            ops::i64_store(vm, 0, l21, 8u32, l20)?;
            s_i32_0 = l21;
        } else {
            l22 = l0;
            l23 = l4;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 10usize, l22, l23, host)?;
            l24 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l24, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, s_i32_0, host)?;
            'blk_3: {
                if s_i32_0 != 0 {
                    return Err(WasmTrap::Unreachable);
                } else {
                    l25 = 1i32;
                    s_i32_0 = ops::i32_load(vm, 0, l24, 4u32)?;
                    l26 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 16i32, host)?;
                    l27 = s_i32_0;
                    ops::i32_store(vm, 0, l27, 0u32, ops::i32_add(l27, 16i32))?;
                    ops::i32_store(vm, 0, l27, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l27, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l27, 12u32, 1i32)?;
                    l28 = l27;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 12i32, host)?;
                    l29 = s_i32_0;
                    ops::i32_store8(vm, 0, l29, 0u32, l25)?;
                    ops::i32_store(vm, 0, l29, 4u32, l26)?;
                    ops::i32_store(vm, 0, l29, 8u32, l28)?;
                    l30 = l29;
                    s_i64_0 = ops::i64_load(vm, 0, l24, 8u32)?;
                    l31 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 16i32, host)?;
                    l32 = s_i32_0;
                    ops::i32_store(vm, 0, l32, 0u32, l30)?;
                    ops::i64_store(vm, 0, l32, 8u32, l31)?;
                    s_i32_0 = l32;
                }
            }
        }
    }
    l33 = s_i32_0;
    return Ok(l33);
    }

    #[inline(never)]
    pub fn f_483a6e4d9e24(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i64 = 0i64;
    let mut l4: i64 = 0i64;
    let mut l5: i32 = 0i32;
    let mut l6: i64 = 0i64;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut l10: i32 = 0i32;
    let mut l11: i32 = 0i32;
    let mut l12: i64 = 0i64;
    let mut l13: i64 = 0i64;
    let mut l14: i64 = 0i64;
    let mut l15: i64 = 0i64;
    let mut l16: i32 = 0i32;
    let mut l17: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l2 = l0;
    l3 = l1;
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l2, l3, host)?;
    l4 = s_i64_0;
    l5 = l0;
    l6 = l4;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l5, l6, host)?;
    l7 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l7, 0u32)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l7, 4u32)?;
            l8 = s_i32_0;
            l9 = 199i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l8, l9, host)?;
            'blk_2: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = ops::i32_load8_u(vm, 0, l7, 8u32)?;
                }
            }
        }
    }
    'blk_3: {
        if s_i32_0 != 0 {
            return Err(WasmTrap::Unreachable);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l7, 12u32)?;
    l10 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l10, host)?;
    l11 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l11, 0u32)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
    'blk_4: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l11, 4u32)?;
            s_i64_0 = ops::i64_load(vm, 0, s_i32_0, 8u32)?;
            l12 = s_i64_0;
            l13 = 0i64;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 6usize, l12, l13, host)?;
        }
    }
    'blk_5: {
        if s_i32_0 != 0 {
            return Err(WasmTrap::Unreachable);
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l11, 4u32)?;
            s_i64_0 = ops::i64_load(vm, 0, s_i32_0, 0u32)?;
            l14 = s_i64_0;
            s_i64_0 = ops::i64_load(vm, 0, l7, 16u32)?;
            l15 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
            l16 = s_i32_0;
            ops::i64_store(vm, 0, l16, 0u32, l14)?;
            ops::i64_store(vm, 0, l16, 8u32, l15)?;
            s_i32_0 = l16;
        }
    }
    l17 = s_i32_0;
    return Ok(l17);
    }

    #[inline(never)]
    pub fn f_ee7e74da04d2(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = 0i64;
    let mut l3: i32 = 0i32;
    let mut l4: i64 = 0i64;
    let mut l5: i32 = 0i32;
    let mut l6: i64 = 0i64;
    let mut l7: i64 = 0i64;
    let mut l8: i32 = 0i32;
    let mut l9: i64 = 0i64;
    let mut l10: i32 = 0i32;
    let mut l11: i32 = 0i32;
    let mut l12: i32 = 0i32;
    let mut l13: i32 = 0i32;
    let mut l14: i64 = 0i64;
    let mut l15: i64 = 0i64;
    let mut l16: i64 = 0i64;
    let mut l17: i32 = 0i32;
    let mut l18: i32 = 0i32;
    let mut l19: i64 = 0i64;
    let mut l20: i64 = 0i64;
    let mut l21: i64 = 0i64;
    let mut l22: i64 = 0i64;
    let mut l23: i64 = 0i64;
    let mut l24: i32 = 0i32;
    let mut l25: i64 = 0i64;
    let mut l26: i32 = 0i32;
    let mut l27: i32 = 0i32;
    let mut l28: i32 = 0i32;
    let mut l29: i32 = 0i32;
    let mut l30: i64 = 0i64;
    let mut l31: i64 = 0i64;
    let mut l32: i64 = 0i64;
    let mut l33: i32 = 0i32;
    let mut l34: i32 = 0i32;
    let mut l35: i32 = 0i32;
    let mut l36: i64 = 0i64;
    let mut l37: i64 = 0i64;
    let mut l38: i64 = 0i64;
    let mut l39: i64 = 0i64;
    let mut l40: i32 = 0i32;
    let mut l41: i64 = 0i64;
    let mut l42: i32 = 0i32;
    let mut l43: i32 = 0i32;
    let mut l44: i32 = 0i32;
    let mut l45: i64 = 0i64;
    let mut l46: i64 = 0i64;
    let mut l47: i32 = 0i32;
    let mut l48: i32 = 0i32;
    let mut l49: i32 = 0i32;
    let mut l50: i64 = 0i64;
    let mut l51: i64 = 0i64;
    let mut l52: i64 = 0i64;
    let mut l53: i32 = 0i32;
    let mut l54: i64 = 0i64;
    let mut l55: i32 = 0i32;
    let mut l56: i32 = 0i32;
    let mut l57: i32 = 0i32;
    let mut l58: i32 = 0i32;
    let mut l59: i64 = 0i64;
    let mut l60: i64 = 0i64;
    let mut l61: i32 = 0i32;
    let mut l62: i32 = 0i32;
    let mut l63: i64 = 0i64;
    let mut l64: i64 = 0i64;
    let mut l65: i32 = 0i32;
    let mut l66: i64 = 0i64;
    let mut l67: i32 = 0i32;
    let mut l68: i64 = 0i64;
    let mut l69: i64 = 0i64;
    let mut l70: i32 = 0i32;
    let mut l71: i64 = 0i64;
    let mut l72: i32 = 0i32;
    let mut l73: i32 = 0i32;
    let mut l74: i32 = 0i32;
    let mut l75: i32 = 0i32;
    let mut l76: i64 = 0i64;
    let mut l77: i64 = 0i64;
    let mut l78: i64 = 0i64;
    let mut l79: i32 = 0i32;
    let mut l80: i32 = 0i32;
    let mut l81: i32 = 0i32;
    let mut l82: i32 = 0i32;
    let mut l83: i64 = 0i64;
    let mut l84: i64 = 0i64;
    let mut l85: i32 = 0i32;
    let mut l86: i32 = 0i32;
    let mut l87: i32 = 0i32;
    let mut l88: i64 = 0i64;
    let mut l89: i32 = 0i32;
    let mut l90: i32 = 0i32;
    let mut l91: i64 = 0i64;
    let mut l92: i32 = 0i32;
    let mut l93: i64 = 0i64;
    let mut l94: i64 = 0i64;
    let mut l95: i32 = 0i32;
    let mut l96: i64 = 0i64;
    let mut l97: i32 = 0i32;
    let mut l98: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l3 = l0;
    l4 = l1;
    l5 = 511i32;
    s_i64_0 = dispatch.call_p_i32_i64_i32_ret_i64(vm, c_map, 1usize, l3, l4, l5, host)?;
    l2 = s_i64_0;
    l6 = l2;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 2usize, l0, host)?;
    l7 = s_i64_0;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 3usize, l6, l7, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            l8 = l0;
            l9 = l2;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l8, l9, host)?;
            l10 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l10, host)?;
            l11 = s_i32_0;
            l12 = 229i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l11, l12, host)?;
        }
    }
    'blk_2: {
        if s_i32_0 != 0 {
            return Err(WasmTrap::Unreachable);
        } else {
        }
    }
    l13 = l0;
    l14 = l2;
    l15 = 1i64;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 7usize, l14, l15, host)?;
    l16 = s_i64_0;
    l17 = 310i32;
    s_i64_0 = dispatch.call_p_i32_i64_i32_ret_i64(vm, c_map, 1usize, l13, l16, l17, host)?;
    l2 = s_i64_0;
    l18 = l0;
    l19 = l2;
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 8usize, l18, l19, host)?;
    l2 = s_i64_0;
    l20 = l2;
    l21 = 1i64;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 7usize, l20, l21, host)?;
    l22 = s_i64_0;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 2usize, l0, host)?;
    l23 = s_i64_0;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 9usize, l22, l23, host)?;
    'blk_3: {
        if s_i32_0 != 0 {
            l24 = l0;
            l25 = l2;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l24, l25, host)?;
            l26 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l26, host)?;
            l27 = s_i32_0;
            l28 = 516i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l27, l28, host)?;
            'blk_4: {
                if s_i32_0 != 0 {
                    l29 = l0;
                    l30 = l2;
                    l31 = 1i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 7usize, l30, l31, host)?;
                    l32 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l29, l32, host)?;
                    l33 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l33, host)?;
                    l34 = s_i32_0;
                    l35 = 228i32;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l34, l35, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_5: {
        if s_i32_0 != 0 {
            l36 = l2;
            l37 = 2i64;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 7usize, l36, l37, host)?;
            l2 = s_i64_0;
            l38 = l2;
            s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 2usize, l0, host)?;
            l39 = s_i64_0;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 9usize, l38, l39, host)?;
            'blk_6: {
                if s_i32_0 != 0 {
                    l40 = l0;
                    l41 = l2;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l40, l41, host)?;
                    l42 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l42, host)?;
                    l43 = s_i32_0;
                    l44 = 513i32;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l43, l44, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_7: {
                if s_i32_0 != 0 {
                    l45 = l2;
                    l46 = 1i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 7usize, l45, l46, host)?;
                    l2 = s_i64_0;
                } else {
                }
            }
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 12usize, 4i64, host)?;
    l47 = s_i32_0;
    l48 = 0i32;
    'blk_8: {
        'blk_9: loop {
            vm.deduct_1(host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, l48, host)?;
            if ops::i32_eqz(s_i32_0) != 0 {
                break 'blk_8;
            }
            l49 = l0;
            l50 = l2;
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 8usize, l49, l50, host)?;
            l2 = s_i64_0;
            l51 = l2;
            s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 2usize, l0, host)?;
            l52 = s_i64_0;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 3usize, l51, l52, host)?;
            'blk_10: {
                if s_i32_0 != 0 {
                    return Err(WasmTrap::Unreachable);
                } else {
                }
            }
            l53 = l0;
            l54 = l2;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l53, l54, host)?;
            l55 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l55, host)?;
            l56 = s_i32_0;
            l57 = l56;
            l58 = 311i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l57, l58, host)?;
            'blk_11: {
                if s_i32_0 != 0 {
                    l59 = l2;
                    l60 = 1i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 7usize, l59, l60, host)?;
                    l2 = s_i64_0;
                    l48 = 1i32;
                } else {
                    l61 = l56;
                    l62 = 513i32;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l61, l62, host)?;
                    'blk_12: {
                        if s_i32_0 != 0 {
                            l63 = l2;
                            l64 = 1i64;
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 7usize, l63, l64, host)?;
                            l2 = s_i64_0;
                        } else {
                            l65 = l0;
                            l66 = l2;
                            l67 = 511i32;
                            s_i64_0 = dispatch.call_p_i32_i64_i32_ret_i64(vm, c_map, 1usize, l65, l66, l67, host)?;
                            l2 = s_i64_0;
                            l68 = l2;
                            s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 2usize, l0, host)?;
                            l69 = s_i64_0;
                            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 3usize, l68, l69, host)?;
                            'blk_13: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    l70 = l0;
                                    l71 = l2;
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l70, l71, host)?;
                                    l72 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l72, host)?;
                                    l73 = s_i32_0;
                                    l74 = 228i32;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l73, l74, host)?;
                                }
                            }
                            'blk_14: {
                                if s_i32_0 != 0 {
                                    return Err(WasmTrap::Unreachable);
                                } else {
                                }
                            }
                            l75 = l0;
                            l76 = l2;
                            l77 = 1i64;
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 7usize, l76, l77, host)?;
                            l78 = s_i64_0;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 14usize, l75, l78, host)?;
                            l79 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l79, 0u32)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, s_i32_0, host)?;
                            'blk_15: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    s_i32_0 = ops::i32_load(vm, 0, l79, 4u32)?;
                                    l80 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l80, host)?;
                                    l81 = s_i32_0;
                                    l82 = 264i32;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l81, l82, host)?;
                                    'blk_16: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = 1i32;
                                        } else {
                                            s_i32_0 = ops::i32_load(vm, 0, l79, 8u32)?;
                                            s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 2usize, s_i32_0, host)?;
                                            l83 = s_i64_0;
                                            l84 = 0i64;
                                            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 15usize, l83, l84, host)?;
                                        }
                                    }
                                }
                            }
                            'blk_17: {
                                if s_i32_0 != 0 {
                                    return Err(WasmTrap::Unreachable);
                                } else {
                                }
                            }
                            l85 = l47;
                            s_i32_0 = ops::i32_load(vm, 0, l79, 8u32)?;
                            l86 = s_i32_0;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 16usize, l85, l86, host)?;
                            l87 = l0;
                            s_i64_0 = ops::i64_load(vm, 0, l79, 16u32)?;
                            l88 = s_i64_0;
                            l89 = 512i32;
                            s_i64_0 = dispatch.call_p_i32_i64_i32_ret_i64(vm, c_map, 1usize, l87, l88, l89, host)?;
                            l2 = s_i64_0;
                        }
                    }
                }
            }
            continue 'blk_9;
            break 'blk_9;
        }
    }
    l90 = l0;
    l91 = l2;
    l92 = 512i32;
    s_i64_0 = dispatch.call_p_i32_i64_i32_ret_i64(vm, c_map, 1usize, l90, l91, l92, host)?;
    l2 = s_i64_0;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 17usize, l47, host)?;
    l93 = s_i64_0;
    l94 = 0i64;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 15usize, l93, l94, host)?;
    'blk_18: {
        if s_i32_0 != 0 {
            return Err(WasmTrap::Unreachable);
        } else {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 18usize, l47, host)?;
            l95 = s_i32_0;
            l96 = l2;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 19usize, 16i32, host)?;
            l97 = s_i32_0;
            ops::i32_store(vm, 0, l97, 0u32, l95)?;
            ops::i64_store(vm, 0, l97, 8u32, l96)?;
            s_i32_0 = l97;
        }
    }
    l98 = s_i32_0;
    return Ok(l98);
    }

    #[inline(never)]
    pub fn f_cf3c25165537(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i64 = 0i64;
    let mut l4: i64 = 0i64;
    let mut l5: i64 = 0i64;
    let mut l6: i64 = 0i64;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i64 = 0i64;
    let mut l10: i32 = 0i32;
    let mut l11: i32 = 0i32;
    let mut l12: i32 = 0i32;
    let mut l13: i32 = 0i32;
    let mut l14: i32 = 0i32;
    let mut l15: i32 = 0i32;
    let mut l16: i32 = 0i32;
    let mut l17: i32 = 0i32;
    let mut l18: i32 = 0i32;
    let mut l19: i32 = 0i32;
    let mut l20: i32 = 0i32;
    let mut l21: i32 = 0i32;
    let mut l22: i32 = 0i32;
    let mut l23: i32 = 0i32;
    let mut l24: i32 = 0i32;
    let mut l25: i32 = 0i32;
    let mut l26: i32 = 0i32;
    let mut l27: i32 = 0i32;
    let mut l28: i32 = 0i32;
    let mut l29: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l2 = l0;
    l3 = l1;
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l2, l3, host)?;
    l4 = s_i64_0;
    l5 = l4;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 2usize, l0, host)?;
    l6 = s_i64_0;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 3usize, l5, l6, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l7 = 0i32;
            return Ok(l7);
        } else {
        }
    }
    l8 = l0;
    l9 = l4;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l8, l9, host)?;
    l10 = s_i32_0;
    l11 = l10;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l11, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            l12 = 1i32;
            return Ok(l12);
        } else {
        }
    }
    l13 = l10;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l13, host)?;
    l14 = s_i32_0;
    l15 = l14;
    l16 = 262i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l15, l16, host)?;
    'blk_3: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            l17 = l14;
            l18 = 264i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l17, l18, host)?;
            'blk_4: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    l19 = l14;
                    l20 = 640i32;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l19, l20, host)?;
                    'blk_5: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            l21 = l14;
                            l22 = 2576i32;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l21, l22, host)?;
                            'blk_6: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    l23 = l14;
                                    l24 = 2577i32;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l23, l24, host)?;
                                    'blk_7: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = 1i32;
                                        } else {
                                            l25 = l14;
                                            l26 = 2672i32;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l25, l26, host)?;
                                            'blk_8: {
                                                if s_i32_0 != 0 {
                                                    l27 = l14;
                                                    l28 = 2679i32;
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l27, l28, host)?;
                                                } else {
                                                    s_i32_0 = 0i32;
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    l29 = s_i32_0;
    return Ok(l29);
    }

    #[inline(never)]
    pub fn f_03890dcff509(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i64 = 0i64;
    let mut l4: i64 = 0i64;
    let mut l5: i64 = 0i64;
    let mut l6: i64 = 0i64;
    let mut l7: i32 = 0i32;
    let mut l8: i64 = 0i64;
    let mut l9: i32 = 0i32;
    let mut l10: i32 = 0i32;
    let mut l11: i32 = 0i32;
    let mut l12: i64 = 0i64;
    let mut l13: i64 = 0i64;
    let mut l14: i64 = 0i64;
    let mut l15: i64 = 0i64;
    let mut l16: i64 = 0i64;
    let mut l17: i64 = 0i64;
    let mut l18: i64 = 0i64;
    let mut l19: i64 = 0i64;
    let mut l20: i32 = 0i32;
    let mut l21: i64 = 0i64;
    let mut l22: i32 = 0i32;
    let mut l23: i32 = 0i32;
    let mut l24: i32 = 0i32;
    let mut l25: i32 = 0i32;
    let mut l26: i64 = 0i64;
    let mut l27: i64 = 0i64;
    let mut l28: i32 = 0i32;
    let mut l29: i32 = 0i32;
    let mut l30: i64 = 0i64;
    let mut l31: i64 = 0i64;
    let mut l32: i32 = 0i32;
    let mut l33: i32 = 0i32;
    let mut l34: i64 = 0i64;
    let mut l35: i64 = 0i64;
    let mut l36: i64 = 0i64;
    let mut l37: i64 = 0i64;
    let mut l38: i64 = 0i64;
    let mut l39: i32 = 0i32;
    let mut l40: i64 = 0i64;
    let mut l41: i32 = 0i32;
    let mut l42: i64 = 0i64;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l2 = l0;
    l3 = l1;
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l2, l3, host)?;
    l4 = s_i64_0;
    l5 = l4;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 2usize, l0, host)?;
    l6 = s_i64_0;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 3usize, l5, l6, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            return Err(WasmTrap::Unreachable);
        } else {
        }
    }
    l7 = l0;
    l8 = l4;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l7, l8, host)?;
    l9 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l9, host)?;
    l10 = s_i32_0;
    l11 = 262i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l10, l11, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            l13 = l4;
            l14 = 1i64;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 7usize, l13, l14, host)?;
            l12 = s_i64_0;
            l15 = 1i64;
            'blk_3: {
                'blk_4: loop {
                    vm.deduct_1(host)?;
                    l16 = l15;
                    l17 = 0i64;
                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 8usize, l16, l17, host)?;
                    if ops::i32_eqz(s_i32_0) != 0 {
                        break 'blk_3;
                    }
                    l18 = l12;
                    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 2usize, l0, host)?;
                    l19 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 3usize, l18, l19, host)?;
                    'blk_5: {
                        if s_i32_0 != 0 {
                            return Err(WasmTrap::Unreachable);
                        } else {
                        }
                    }
                    l20 = l0;
                    l21 = l12;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l20, l21, host)?;
                    l22 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l22, host)?;
                    l23 = s_i32_0;
                    l24 = l23;
                    l25 = 255i32;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l24, l25, host)?;
                    'blk_6: {
                        if s_i32_0 != 0 {
                            l26 = l12;
                            l27 = 2i64;
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 7usize, l26, l27, host)?;
                            l12 = s_i64_0;
                        } else {
                            l28 = l23;
                            l29 = 262i32;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l28, l29, host)?;
                            'blk_7: {
                                if s_i32_0 != 0 {
                                    l30 = l15;
                                    l31 = 1i64;
                                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 7usize, l30, l31, host)?;
                                    l15 = s_i64_0;
                                } else {
                                    l32 = l23;
                                    l33 = 263i32;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l32, l33, host)?;
                                    'blk_8: {
                                        if s_i32_0 != 0 {
                                            l34 = l15;
                                            l35 = 1i64;
                                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 9usize, l34, l35, host)?;
                                            l15 = s_i64_0;
                                        } else {
                                        }
                                    }
                                }
                            }
                            l36 = l12;
                            l37 = 1i64;
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 7usize, l36, l37, host)?;
                            l12 = s_i64_0;
                        }
                    }
                    continue 'blk_4;
                    break 'blk_4;
                }
            }
            l38 = l12;
            return Ok(l38);
        } else {
        }
    }
    l39 = l0;
    l40 = l4;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 10usize, l39, l40, host)?;
    l41 = s_i32_0;
    s_i64_0 = ops::i64_load(vm, 0, l41, 8u32)?;
    l42 = s_i64_0;
    return Ok(l42);
    }

    #[inline(never)]
    pub fn f_83b08e2eee60(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i64 = 0i64;
    let mut l4: i64 = 0i64;
    let mut l5: i64 = 0i64;
    let mut l6: i64 = 0i64;
    let mut l7: i32 = 0i32;
    let mut l8: i64 = 0i64;
    let mut l9: i32 = 0i32;
    let mut l10: i64 = 0i64;
    let mut l11: i64 = 0i64;
    let mut l12: i64 = 0i64;
    let mut l13: i32 = 0i32;
    let mut l14: i32 = 0i32;
    let mut l15: i32 = 0i32;
    let mut l16: i32 = 0i32;
    let mut l17: i32 = 0i32;
    let mut l18: i32 = 0i32;
    let mut l19: i32 = 0i32;
    let mut l20: i64 = 0i64;
    let mut l21: i32 = 0i32;
    let mut l22: i32 = 0i32;
    let mut l23: i32 = 0i32;
    let mut l24: i32 = 0i32;
    let mut l25: i32 = 0i32;
    let mut l26: i32 = 0i32;
    let mut l27: i64 = 0i64;
    let mut l28: i32 = 0i32;
    let mut l29: i32 = 0i32;
    let mut l30: i32 = 0i32;
    let mut l31: i32 = 0i32;
    let mut l32: i32 = 0i32;
    let mut l33: i32 = 0i32;
    let mut l34: i64 = 0i64;
    let mut l35: i32 = 0i32;
    let mut l36: i32 = 0i32;
    let mut l37: i32 = 0i32;
    let mut l38: i32 = 0i32;
    let mut l39: i32 = 0i32;
    let mut l40: i32 = 0i32;
    let mut l41: i64 = 0i64;
    let mut l42: i32 = 0i32;
    let mut l43: i32 = 0i32;
    let mut l44: i32 = 0i32;
    let mut l45: i32 = 0i32;
    let mut l46: i32 = 0i32;
    let mut l47: i32 = 0i32;
    let mut l48: i64 = 0i64;
    let mut l49: i32 = 0i32;
    let mut l50: i32 = 0i32;
    let mut l51: i32 = 0i32;
    let mut l52: i32 = 0i32;
    let mut l53: i32 = 0i32;
    let mut l54: i32 = 0i32;
    let mut l55: i64 = 0i64;
    let mut l56: i32 = 0i32;
    let mut l57: i32 = 0i32;
    let mut l58: i32 = 0i32;
    let mut l59: i32 = 0i32;
    let mut l60: i32 = 0i32;
    let mut l61: i32 = 0i32;
    let mut l62: i64 = 0i64;
    let mut l63: i32 = 0i32;
    let mut l64: i32 = 0i32;
    let mut l65: i32 = 0i32;
    let mut l66: i32 = 0i32;
    let mut l67: i32 = 0i32;
    let mut l68: i32 = 0i32;
    let mut l69: i64 = 0i64;
    let mut l70: i32 = 0i32;
    let mut l71: i32 = 0i32;
    let mut l72: i32 = 0i32;
    let mut l73: i32 = 0i32;
    let mut l74: i32 = 0i32;
    let mut l75: i32 = 0i32;
    let mut l76: i64 = 0i64;
    let mut l77: i32 = 0i32;
    let mut l78: i32 = 0i32;
    let mut l79: i32 = 0i32;
    let mut l80: i32 = 0i32;
    let mut l81: i32 = 0i32;
    let mut l82: i32 = 0i32;
    let mut l83: i64 = 0i64;
    let mut l84: i32 = 0i32;
    let mut l85: i32 = 0i32;
    let mut l86: i32 = 0i32;
    let mut l87: i32 = 0i32;
    let mut l88: i32 = 0i32;
    let mut l89: i32 = 0i32;
    let mut l90: i64 = 0i64;
    let mut l91: i32 = 0i32;
    let mut l92: i32 = 0i32;
    let mut l93: i32 = 0i32;
    let mut l94: i32 = 0i32;
    let mut l95: i32 = 0i32;
    let mut l96: i32 = 0i32;
    let mut l97: i64 = 0i64;
    let mut l98: i32 = 0i32;
    let mut l99: i32 = 0i32;
    let mut l100: i32 = 0i32;
    let mut l101: i32 = 0i32;
    let mut l102: i32 = 0i32;
    let mut l103: i32 = 0i32;
    let mut l104: i64 = 0i64;
    let mut l105: i32 = 0i32;
    let mut l106: i32 = 0i32;
    let mut l107: i32 = 0i32;
    let mut l108: i32 = 0i32;
    let mut l109: i32 = 0i32;
    let mut l110: i32 = 0i32;
    let mut l111: i32 = 0i32;
    let mut l112: i64 = 0i64;
    let mut l113: i32 = 0i32;
    let mut l114: i32 = 0i32;
    let mut l115: i64 = 0i64;
    let mut l116: i32 = 0i32;
    let mut l117: i64 = 0i64;
    let mut l118: i32 = 0i32;
    let mut l119: i64 = 0i64;
    let mut l120: i32 = 0i32;
    let mut l121: i32 = 0i32;
    let mut l122: i32 = 0i32;
    let mut l123: i32 = 0i32;
    let mut l124: i32 = 0i32;
    let mut l125: i32 = 0i32;
    let mut l126: i64 = 0i64;
    let mut l127: i32 = 0i32;
    let mut l128: i32 = 0i32;
    let mut l129: i32 = 0i32;
    let mut l130: i32 = 0i32;
    let mut l131: i32 = 0i32;
    let mut l132: i32 = 0i32;
    let mut l133: i64 = 0i64;
    let mut l134: i32 = 0i32;
    let mut l135: i32 = 0i32;
    let mut l136: i32 = 0i32;
    let mut l137: i32 = 0i32;
    let mut l138: i32 = 0i32;
    let mut l139: i32 = 0i32;
    let mut l140: i64 = 0i64;
    let mut l141: i32 = 0i32;
    let mut l142: i32 = 0i32;
    let mut l143: i32 = 0i32;
    let mut l144: i32 = 0i32;
    let mut l145: i32 = 0i32;
    let mut l146: i32 = 0i32;
    let mut l147: i32 = 0i32;
    let mut l148: i32 = 0i32;
    let mut l149: i32 = 0i32;
    let mut l150: i32 = 0i32;
    let mut l151: i32 = 0i32;
    let mut l152: i64 = 0i64;
    let mut l153: i32 = 0i32;
    let mut l154: i32 = 0i32;
    let mut l155: i32 = 0i32;
    let mut l156: i32 = 0i32;
    let mut l157: i32 = 0i32;
    let mut l158: i32 = 0i32;
    let mut l159: i32 = 0i32;
    let mut l160: i32 = 0i32;
    let mut l161: i32 = 0i32;
    let mut l162: i32 = 0i32;
    let mut l163: i32 = 0i32;
    let mut l164: i32 = 0i32;
    let mut l165: i32 = 0i32;
    let mut l166: i32 = 0i32;
    let mut l167: i32 = 0i32;
    let mut l168: i64 = 0i64;
    let mut l169: i32 = 0i32;
    let mut l170: i32 = 0i32;
    let mut l171: i32 = 0i32;
    let mut l172: i32 = 0i32;
    let mut l173: i64 = 0i64;
    let mut l174: i32 = 0i32;
    let mut l175: i64 = 0i64;
    let mut l176: i32 = 0i32;
    let mut l177: i32 = 0i32;
    let mut l178: i64 = 0i64;
    let mut l179: i64 = 0i64;
    let mut l180: i64 = 0i64;
    let mut l181: i32 = 0i32;
    let mut l182: i64 = 0i64;
    let mut l183: i32 = 0i32;
    let mut l184: i32 = 0i32;
    let mut l185: i32 = 0i32;
    let mut l186: i32 = 0i32;
    let mut l187: i64 = 0i64;
    let mut l188: i32 = 0i32;
    let mut l189: i32 = 0i32;
    let mut l190: i64 = 0i64;
    let mut l191: i32 = 0i32;
    let mut l192: i32 = 0i32;
    let mut l193: i32 = 0i32;
    let mut l194: i32 = 0i32;
    let mut l195: i64 = 0i64;
    let mut l196: i64 = 0i64;
    let mut l197: i64 = 0i64;
    let mut l198: i32 = 0i32;
    let mut l199: i64 = 0i64;
    let mut l200: i32 = 0i32;
    let mut l201: i32 = 0i32;
    let mut l202: i32 = 0i32;
    let mut l203: i32 = 0i32;
    let mut l204: i64 = 0i64;
    let mut l205: i64 = 0i64;
    let mut l206: i32 = 0i32;
    let mut l207: i32 = 0i32;
    let mut l208: i64 = 0i64;
    let mut l209: i64 = 0i64;
    let mut l210: i32 = 0i32;
    let mut l211: i64 = 0i64;
    let mut l212: i32 = 0i32;
    let mut l213: i32 = 0i32;
    let mut l214: i32 = 0i32;
    let mut l215: i32 = 0i32;
    let mut l216: i32 = 0i32;
    let mut l217: i32 = 0i32;
    let mut l218: i32 = 0i32;
    let mut l219: i32 = 0i32;
    let mut l220: i64 = 0i64;
    let mut l221: i32 = 0i32;
    let mut l222: i32 = 0i32;
    let mut l223: i32 = 0i32;
    let mut l224: i32 = 0i32;
    let mut l225: i32 = 0i32;
    let mut l226: i32 = 0i32;
    let mut l227: i32 = 0i32;
    let mut l228: i64 = 0i64;
    let mut l229: i32 = 0i32;
    let mut l230: i32 = 0i32;
    let mut l231: i32 = 0i32;
    let mut l232: i32 = 0i32;
    let mut l233: i32 = 0i32;
    let mut l234: i32 = 0i32;
    let mut l235: i32 = 0i32;
    let mut l236: i32 = 0i32;
    let mut l237: i32 = 0i32;
    let mut l238: i32 = 0i32;
    let mut l239: i64 = 0i64;
    let mut l240: i32 = 0i32;
    let mut l241: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l2 = l0;
    l3 = l1;
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l2, l3, host)?;
    l4 = s_i64_0;
    l5 = l4;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 2usize, l0, host)?;
    l6 = s_i64_0;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 3usize, l5, l6, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            return Err(WasmTrap::Unreachable);
        } else {
        }
    }
    l7 = l0;
    l8 = l4;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l7, l8, host)?;
    l9 = s_i32_0;
    l10 = l4;
    l11 = 1i64;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l10, l11, host)?;
    l12 = s_i64_0;
    l13 = l9;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l13, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            l14 = l9;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l14, host)?;
            l15 = s_i32_0;
            l16 = l15;
            l17 = 1425i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l16, l17, host)?;
            'blk_3: {
                if s_i32_0 != 0 {
                    l18 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l18, host)?;
                    l19 = s_i32_0;
                    l20 = l12;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, 16i32, host)?;
                    l21 = s_i32_0;
                    ops::i32_store(vm, 0, l21, 0u32, l19)?;
                    ops::i64_store(vm, 0, l21, 8u32, l20)?;
                    l22 = l21;
                    return Ok(l22);
                } else {
                }
            }
            l23 = l15;
            l24 = 1426i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l23, l24, host)?;
            'blk_4: {
                if s_i32_0 != 0 {
                    l25 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l25, host)?;
                    l26 = s_i32_0;
                    l27 = l12;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, 16i32, host)?;
                    l28 = s_i32_0;
                    ops::i32_store(vm, 0, l28, 0u32, l26)?;
                    ops::i64_store(vm, 0, l28, 8u32, l27)?;
                    l29 = l28;
                    return Ok(l29);
                } else {
                }
            }
            l30 = l15;
            l31 = 1424i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l30, l31, host)?;
            'blk_5: {
                if s_i32_0 != 0 {
                    l32 = 2i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l32, host)?;
                    l33 = s_i32_0;
                    l34 = l12;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, 16i32, host)?;
                    l35 = s_i32_0;
                    ops::i32_store(vm, 0, l35, 0u32, l33)?;
                    ops::i64_store(vm, 0, l35, 8u32, l34)?;
                    l36 = l35;
                    return Ok(l36);
                } else {
                }
            }
            l37 = l15;
            l38 = 203i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l37, l38, host)?;
            'blk_6: {
                if s_i32_0 != 0 {
                    l39 = 3i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l39, host)?;
                    l40 = s_i32_0;
                    l41 = l12;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, 16i32, host)?;
                    l42 = s_i32_0;
                    ops::i32_store(vm, 0, l42, 0u32, l40)?;
                    ops::i64_store(vm, 0, l42, 8u32, l41)?;
                    l43 = l42;
                    return Ok(l43);
                } else {
                }
            }
            l44 = l15;
            l45 = 208i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l44, l45, host)?;
            'blk_7: {
                if s_i32_0 != 0 {
                    l46 = 4i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l46, host)?;
                    l47 = s_i32_0;
                    l48 = l12;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, 16i32, host)?;
                    l49 = s_i32_0;
                    ops::i32_store(vm, 0, l49, 0u32, l47)?;
                    ops::i64_store(vm, 0, l49, 8u32, l48)?;
                    l50 = l49;
                    return Ok(l50);
                } else {
                }
            }
            l51 = l15;
            l52 = 207i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l51, l52, host)?;
            'blk_8: {
                if s_i32_0 != 0 {
                    l53 = 5i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l53, host)?;
                    l54 = s_i32_0;
                    l55 = l12;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, 16i32, host)?;
                    l56 = s_i32_0;
                    ops::i32_store(vm, 0, l56, 0u32, l54)?;
                    ops::i64_store(vm, 0, l56, 8u32, l55)?;
                    l57 = l56;
                    return Ok(l57);
                } else {
                }
            }
            l58 = l15;
            l59 = 210i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l58, l59, host)?;
            'blk_9: {
                if s_i32_0 != 0 {
                    l60 = 6i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l60, host)?;
                    l61 = s_i32_0;
                    l62 = l12;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, 16i32, host)?;
                    l63 = s_i32_0;
                    ops::i32_store(vm, 0, l63, 0u32, l61)?;
                    ops::i64_store(vm, 0, l63, 8u32, l62)?;
                    l64 = l63;
                    return Ok(l64);
                } else {
                }
            }
            l65 = l15;
            l66 = 209i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l65, l66, host)?;
            'blk_10: {
                if s_i32_0 != 0 {
                    l67 = 7i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l67, host)?;
                    l68 = s_i32_0;
                    l69 = l12;
                    vm.deduct_1(host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, 16i32, host)?;
                    l70 = s_i32_0;
                    ops::i32_store(vm, 0, l70, 0u32, l68)?;
                    ops::i64_store(vm, 0, l70, 8u32, l69)?;
                    l71 = l70;
                    return Ok(l71);
                } else {
                }
            }
            l72 = l15;
            l73 = 212i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l72, l73, host)?;
            vm.deduct_1(host)?;
            'blk_11: {
                if s_i32_0 != 0 {
                    l74 = 8i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l74, host)?;
                    l75 = s_i32_0;
                    l76 = l12;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, 16i32, host)?;
                    l77 = s_i32_0;
                    ops::i32_store(vm, 0, l77, 0u32, l75)?;
                    ops::i64_store(vm, 0, l77, 8u32, l76)?;
                    l78 = l77;
                    return Ok(l78);
                } else {
                }
            }
            l79 = l15;
            l80 = 211i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l79, l80, host)?;
            'blk_12: {
                if s_i32_0 != 0 {
                    l81 = 9i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l81, host)?;
                    l82 = s_i32_0;
                    l83 = l12;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, 16i32, host)?;
                    l84 = s_i32_0;
                    ops::i32_store(vm, 0, l84, 0u32, l82)?;
                    ops::i64_store(vm, 0, l84, 8u32, l83)?;
                    l85 = l84;
                    return Ok(l85);
                } else {
                }
            }
            l86 = l15;
            l87 = 199i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l86, l87, host)?;
            'blk_13: {
                if s_i32_0 != 0 {
                    l88 = 10i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l88, host)?;
                    l89 = s_i32_0;
                    l90 = l12;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, 16i32, host)?;
                    l91 = s_i32_0;
                    ops::i32_store(vm, 0, l91, 0u32, l89)?;
                    ops::i64_store(vm, 0, l91, 8u32, l90)?;
                    l92 = l91;
                    return Ok(l92);
                } else {
                }
            }
            l93 = l15;
            l94 = 345i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l93, l94, host)?;
            'blk_14: {
                if s_i32_0 != 0 {
                    l95 = 11i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l95, host)?;
                    l96 = s_i32_0;
                    l97 = l12;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, 16i32, host)?;
                    l98 = s_i32_0;
                    ops::i32_store(vm, 0, l98, 0u32, l96)?;
                    ops::i64_store(vm, 0, l98, 8u32, l97)?;
                    l99 = l98;
                    return Ok(l99);
                } else {
                }
            }
            l100 = l15;
            l101 = 484i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l100, l101, host)?;
            'blk_15: {
                if s_i32_0 != 0 {
                    l102 = 14i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l102, host)?;
                    l103 = s_i32_0;
                    l104 = l12;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, 16i32, host)?;
                    l105 = s_i32_0;
                    ops::i32_store(vm, 0, l105, 0u32, l103)?;
                    ops::i64_store(vm, 0, l105, 8u32, l104)?;
                    l106 = l105;
                    return Ok(l106);
                } else {
                }
            }
            return Err(WasmTrap::Unreachable);
        } else {
        }
    }
    l107 = l9;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l107, host)?;
    l108 = s_i32_0;
    l109 = l108;
    l110 = 262i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l109, l110, host)?;
    'blk_16: {
        if s_i32_0 != 0 {
            l111 = l0;
            l112 = l12;
            vm.enter_call()?;
            let __call_res = Self::f_83b08e2eee60(vm, dispatch, g_map, c_map, l111, l112, host);
            vm.exit_call();
            s_i32_0 = __call_res?;
            l113 = s_i32_0;
            l114 = l0;
            s_i64_0 = ops::i64_load(vm, 0, l113, 8u32)?;
            l115 = s_i64_0;
            l116 = 263i32;
            s_i64_0 = dispatch.call_p_i32_i64_i32_ret_i64(vm, c_map, 12usize, l114, l115, l116, host)?;
            l117 = s_i64_0;
            s_i32_0 = ops::i32_load(vm, 0, l113, 0u32)?;
            l118 = s_i32_0;
            l119 = l117;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, 16i32, host)?;
            l120 = s_i32_0;
            ops::i32_store(vm, 0, l120, 0u32, l118)?;
            ops::i64_store(vm, 0, l120, 8u32, l119)?;
            l121 = l120;
            return Ok(l121);
        } else {
        }
    }
    l122 = l108;
    l123 = 640i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l122, l123, host)?;
    'blk_17: {
        if s_i32_0 != 0 {
            l124 = 12i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l124, host)?;
            l125 = s_i32_0;
            l126 = l12;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, 16i32, host)?;
            l127 = s_i32_0;
            ops::i32_store(vm, 0, l127, 0u32, l125)?;
            ops::i64_store(vm, 0, l127, 8u32, l126)?;
            l128 = l127;
            return Ok(l128);
        } else {
        }
    }
    l129 = l108;
    l130 = 264i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l129, l130, host)?;
    'blk_18: {
        if s_i32_0 != 0 {
            l131 = 13i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l131, host)?;
            l132 = s_i32_0;
            l133 = l12;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, 16i32, host)?;
            l134 = s_i32_0;
            ops::i32_store(vm, 0, l134, 0u32, l132)?;
            ops::i64_store(vm, 0, l134, 8u32, l133)?;
            l135 = l134;
            return Ok(l135);
        } else {
        }
    }
    l136 = l108;
    l137 = 2676i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l136, l137, host)?;
    'blk_19: {
        if s_i32_0 != 0 {
            l138 = 15i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l138, host)?;
            l139 = s_i32_0;
            l140 = l12;
            vm.deduct_1(host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, 16i32, host)?;
            l141 = s_i32_0;
            ops::i32_store(vm, 0, l141, 0u32, l139)?;
            ops::i64_store(vm, 0, l141, 8u32, l140)?;
            l142 = l141;
            return Ok(l142);
        } else {
        }
    }
    l143 = l108;
    l144 = 2576i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l143, l144, host)?;
    vm.deduct_1(host)?;
    'blk_20: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            l145 = l108;
            l146 = 2577i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l145, l146, host)?;
            'blk_21: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    l147 = l108;
                    l148 = 2674i32;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l147, l148, host)?;
                    'blk_22: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            l149 = l108;
                            l150 = 2675i32;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l149, l150, host)?;
                        }
                    }
                }
            }
        }
    }
    'blk_23: {
        if s_i32_0 != 0 {
            l151 = l0;
            l152 = l12;
            vm.enter_call()?;
            let __call_res = Self::f_83b08e2eee60(vm, dispatch, g_map, c_map, l151, l152, host);
            vm.exit_call();
            s_i32_0 = __call_res?;
            l153 = s_i32_0;
            l154 = l108;
            l155 = 2576i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l154, l155, host)?;
            'blk_24: {
                if s_i32_0 != 0 {
                    s_i32_0 = 16i32;
                } else {
                    l156 = l108;
                    l157 = 2577i32;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l156, l157, host)?;
                    'blk_25: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 17i32;
                        } else {
                            l158 = l108;
                            l159 = 2674i32;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l158, l159, host)?;
                            'blk_26: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = 19i32;
                                } else {
                                    s_i32_0 = 20i32;
                                }
                            }
                        }
                    }
                }
            }
            l160 = s_i32_0;
            l161 = l160;
            s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 13usize, host)?;
            l162 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l153, 0u32)?;
            l163 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, 20i32, host)?;
            l164 = s_i32_0;
            ops::i32_store(vm, 0, l164, 0u32, ops::i32_add(l164, 16i32))?;
            ops::i32_store(vm, 0, l164, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l164, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l164, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l164, 16u32, l163)?;
            l165 = l164;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, 12i32, host)?;
            l166 = s_i32_0;
            ops::i32_store8(vm, 0, l166, 0u32, l161)?;
            ops::i32_store(vm, 0, l166, 4u32, l162)?;
            ops::i32_store(vm, 0, l166, 8u32, l165)?;
            l167 = l166;
            s_i64_0 = ops::i64_load(vm, 0, l153, 8u32)?;
            l168 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, 16i32, host)?;
            l169 = s_i32_0;
            ops::i32_store(vm, 0, l169, 0u32, l167)?;
            ops::i64_store(vm, 0, l169, 8u32, l168)?;
            l170 = l169;
            return Ok(l170);
        } else {
        }
    }
    l171 = l108;
    l172 = 2672i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l171, l172, host)?;
    'blk_27: {
        if s_i32_0 != 0 {
            l174 = l0;
            l175 = l12;
            l176 = 310i32;
            s_i64_0 = dispatch.call_p_i32_i64_i32_ret_i64(vm, c_map, 12usize, l174, l175, l176, host)?;
            l173 = s_i64_0;
            l177 = l0;
            l178 = l173;
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l177, l178, host)?;
            l173 = s_i64_0;
            l179 = l173;
            s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 2usize, l0, host)?;
            l180 = s_i64_0;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 14usize, l179, l180, host)?;
            'blk_28: {
                if s_i32_0 != 0 {
                    l181 = l0;
                    l182 = l173;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l181, l182, host)?;
                    l183 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l183, host)?;
                    l184 = s_i32_0;
                    l185 = 6i32;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l184, l185, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_29: {
                if s_i32_0 != 0 {
                    l186 = l0;
                    l187 = l173;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 15usize, l186, l187, host)?;
                    l188 = s_i32_0;
                    s_i64_0 = ops::i64_load(vm, 0, l188, 8u32)?;
                    l173 = s_i64_0;
                } else {
                }
            }
            l189 = l0;
            l190 = l173;
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 16usize, l189, l190, host)?;
            l173 = s_i64_0;
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 17usize, 4i64, host)?;
            l191 = s_i32_0;
            l192 = 1i32;
            l193 = 0i32;
            'blk_30: {
                'blk_31: loop {
                    vm.deduct_1(host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 18usize, l193, host)?;
                    if ops::i32_eqz(s_i32_0) != 0 {
                        break 'blk_30;
                    }
                    l194 = l0;
                    l195 = l173;
                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l194, l195, host)?;
                    l173 = s_i64_0;
                    l196 = l173;
                    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 2usize, l0, host)?;
                    l197 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 3usize, l196, l197, host)?;
                    'blk_32: {
                        if s_i32_0 != 0 {
                            return Err(WasmTrap::Unreachable);
                        } else {
                        }
                    }
                    l198 = l0;
                    l199 = l173;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l198, l199, host)?;
                    l200 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l200, host)?;
                    l201 = s_i32_0;
                    l202 = l201;
                    l203 = 311i32;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l202, l203, host)?;
                    'blk_33: {
                        if s_i32_0 != 0 {
                            l204 = l173;
                            l205 = 1i64;
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l204, l205, host)?;
                            l173 = s_i64_0;
                            l193 = 1i32;
                        } else {
                            l206 = l201;
                            l207 = 312i32;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l206, l207, host)?;
                            'blk_34: {
                                if s_i32_0 != 0 {
                                    'blk_35: {
                                        if l192 != 0 {
                                            return Err(WasmTrap::Unreachable);
                                        } else {
                                            l192 = 1i32;
                                            l208 = l173;
                                            l209 = 1i64;
                                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l208, l209, host)?;
                                            l173 = s_i64_0;
                                        }
                                    }
                                } else {
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 18usize, l192, host)?;
                                    'blk_36: {
                                        if s_i32_0 != 0 {
                                            return Err(WasmTrap::Unreachable);
                                        } else {
                                            l210 = l0;
                                            l211 = l173;
                                            vm.enter_call()?;
                                            let __call_res = Self::f_83b08e2eee60(vm, dispatch, g_map, c_map, l210, l211, host);
                                            vm.exit_call();
                                            s_i32_0 = __call_res?;
                                            l212 = s_i32_0;
                                            l213 = l191;
                                            s_i32_0 = ops::i32_load(vm, 0, l212, 0u32)?;
                                            l214 = s_i32_0;
                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 19usize, l213, l214, host)?;
                                            s_i64_0 = ops::i64_load(vm, 0, l212, 8u32)?;
                                            l173 = s_i64_0;
                                            l192 = 0i32;
                                        }
                                    }
                                }
                            }
                        }
                    }
                    continue 'blk_31;
                    break 'blk_31;
                }
            }
            l215 = 18i32;
            s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 13usize, host)?;
            l216 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 20usize, l191, host)?;
            l217 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, 12i32, host)?;
            l218 = s_i32_0;
            ops::i32_store8(vm, 0, l218, 0u32, l215)?;
            ops::i32_store(vm, 0, l218, 4u32, l216)?;
            ops::i32_store(vm, 0, l218, 8u32, l217)?;
            l219 = l218;
            l220 = l173;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, 16i32, host)?;
            l221 = s_i32_0;
            ops::i32_store(vm, 0, l221, 0u32, l219)?;
            ops::i64_store(vm, 0, l221, 8u32, l220)?;
            l222 = l221;
            return Ok(l222);
        } else {
        }
    }
    l223 = l108;
    l224 = 2673i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l223, l224, host)?;
    'blk_37: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            l225 = l108;
            l226 = 2679i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l225, l226, host)?;
        }
    }
    'blk_38: {
        if s_i32_0 != 0 {
            l227 = l0;
            l228 = l12;
            vm.deduct_1(host)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 21usize, l227, l228, host)?;
            l229 = s_i32_0;
            l230 = l108;
            l231 = 2673i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l230, l231, host)?;
            'blk_39: {
                if s_i32_0 != 0 {
                    s_i32_0 = 21i32;
                } else {
                    s_i32_0 = 22i32;
                }
            }
            l232 = s_i32_0;
            l233 = l232;
            s_i32_0 = ops::i32_load(vm, 0, l229, 0u32)?;
            l234 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, 16i32, host)?;
            l235 = s_i32_0;
            ops::i32_store(vm, 0, l235, 0u32, ops::i32_add(l235, 16i32))?;
            ops::i32_store(vm, 0, l235, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l235, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l235, 12u32, 1i32)?;
            l236 = l235;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, 12i32, host)?;
            l237 = s_i32_0;
            ops::i32_store8(vm, 0, l237, 0u32, l233)?;
            ops::i32_store(vm, 0, l237, 4u32, l234)?;
            ops::i32_store(vm, 0, l237, 8u32, l236)?;
            l238 = l237;
            s_i64_0 = ops::i64_load(vm, 0, l229, 8u32)?;
            l239 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, 16i32, host)?;
            l240 = s_i32_0;
            ops::i32_store(vm, 0, l240, 0u32, l238)?;
            ops::i64_store(vm, 0, l240, 8u32, l239)?;
            l241 = l240;
            return Ok(l241);
        } else {
        }
    }
    return Err(WasmTrap::Unreachable);
    }

    #[inline(never)]
    pub fn f_744d74fe2b32(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut l10: i32 = 0i32;
    let mut l11: i32 = 0i32;
    let mut l12: i32 = 0i32;
    let mut l13: i32 = 0i32;
    let mut l14: i32 = 0i32;
    let mut l15: i32 = 0i32;
    let mut l16: i32 = 0i32;
    let mut l17: i32 = 0i32;
    let mut l18: i32 = 0i32;
    let mut l19: i32 = 0i32;
    let mut l20: i32 = 0i32;
    let mut l21: i32 = 0i32;
    let mut l22: i32 = 0i32;
    let mut l23: i32 = 0i32;
    let mut l24: i32 = 0i32;
    let mut l25: i32 = 0i32;
    let mut l26: i32 = 0i32;
    let mut l27: i32 = 0i32;
    let mut l28: i32 = 0i32;
    let mut l29: i32 = 0i32;
    let mut l30: i32 = 0i32;
    let mut l31: i32 = 0i32;
    let mut l32: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l1 = l0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 24i32, host)?;
    l2 = s_i32_0;
    ops::i32_store(vm, 0, l2, 0u32, ops::i32_add(l2, 16i32))?;
    ops::i32_store(vm, 0, l2, 4u32, 8i32)?;
    ops::i32_store(vm, 0, l2, 8u32, 8i32)?;
    ops::i32_store(vm, 0, l2, 12u32, 1i32)?;
    ops::i64_store(vm, 0, l2, 16u32, 8606216600190023279i64)?;
    l3 = l2;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l1, l3, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l4 = 0i32;
            return Ok(l4);
        } else {
        }
    }
    l5 = l0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 30i32, host)?;
    l6 = s_i32_0;
    ops::i32_store(vm, 0, l6, 0u32, ops::i32_add(l6, 16i32))?;
    ops::i32_store(vm, 0, l6, 4u32, 14i32)?;
    ops::i32_store(vm, 0, l6, 8u32, 14i32)?;
    ops::i32_store(vm, 0, l6, 12u32, 1i32)?;
    ops::i64_store(vm, 0, l6, 16u32, 7957695010998479204i64)?;
    ops::i32_store8(vm, 0, l6, 24u32, 66i32)?;
    ops::i32_store8(vm, 0, l6, 25u32, 121i32)?;
    ops::i32_store8(vm, 0, l6, 26u32, 90i32)?;
    ops::i32_store8(vm, 0, l6, 27u32, 101i32)?;
    ops::i32_store8(vm, 0, l6, 28u32, 114i32)?;
    ops::i32_store8(vm, 0, l6, 29u32, 111i32)?;
    l7 = l6;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l5, l7, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            l8 = 1i32;
            return Ok(l8);
        } else {
        }
    }
    l9 = l0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 27i32, host)?;
    l10 = s_i32_0;
    ops::i32_store(vm, 0, l10, 0u32, ops::i32_add(l10, 16i32))?;
    ops::i32_store(vm, 0, l10, 4u32, 11i32)?;
    ops::i32_store(vm, 0, l10, 8u32, 11i32)?;
    ops::i32_store(vm, 0, l10, 12u32, 1i32)?;
    ops::i64_store(vm, 0, l10, 16u32, 8462055232039581039i64)?;
    ops::i32_store8(vm, 0, l10, 24u32, 110i32)?;
    ops::i32_store8(vm, 0, l10, 25u32, 100i32)?;
    ops::i32_store8(vm, 0, l10, 26u32, 115i32)?;
    l11 = l10;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l9, l11, host)?;
    'blk_3: {
        if s_i32_0 != 0 {
            l12 = 2i32;
            return Ok(l12);
        } else {
        }
    }
    l13 = l0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 28i32, host)?;
    l14 = s_i32_0;
    ops::i32_store(vm, 0, l14, 0u32, ops::i32_add(l14, 16i32))?;
    ops::i32_store(vm, 0, l14, 4u32, 12i32)?;
    ops::i32_store(vm, 0, l14, 8u32, 12i32)?;
    ops::i32_store(vm, 0, l14, 12u32, 1i32)?;
    ops::i64_store(vm, 0, l14, 16u32, 8449437233025348198i64)?;
    ops::i32_store8(vm, 0, l14, 24u32, 102i32)?;
    ops::i32_store8(vm, 0, l14, 25u32, 102i32)?;
    ops::i32_store8(vm, 0, l14, 26u32, 101i32)?;
    ops::i32_store8(vm, 0, l14, 27u32, 114i32)?;
    l15 = l14;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l13, l15, host)?;
    'blk_4: {
        if s_i32_0 != 0 {
            l16 = 3i32;
            return Ok(l16);
        } else {
        }
    }
    l17 = l0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 31i32, host)?;
    l18 = s_i32_0;
    ops::i32_store(vm, 0, l18, 0u32, ops::i32_add(l18, 16i32))?;
    ops::i32_store(vm, 0, l18, 4u32, 15i32)?;
    ops::i32_store(vm, 0, l18, 8u32, 15i32)?;
    ops::i32_store(vm, 0, l18, 12u32, 1i32)?;
    ops::i64_store(vm, 0, l18, 16u32, 5000237400500629097i64)?;
    ops::i32_store8(vm, 0, l18, 24u32, 110i32)?;
    ops::i32_store8(vm, 0, l18, 25u32, 99i32)?;
    ops::i32_store8(vm, 0, l18, 26u32, 111i32)?;
    ops::i32_store8(vm, 0, l18, 27u32, 100i32)?;
    ops::i32_store8(vm, 0, l18, 28u32, 105i32)?;
    ops::i32_store8(vm, 0, l18, 29u32, 110i32)?;
    ops::i32_store8(vm, 0, l18, 30u32, 103i32)?;
    l19 = l18;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l17, l19, host)?;
    'blk_5: {
        if s_i32_0 != 0 {
            l20 = 4i32;
            return Ok(l20);
        } else {
        }
    }
    l21 = l0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 25i32, host)?;
    l22 = s_i32_0;
    ops::i32_store(vm, 0, l22, 0u32, ops::i32_add(l22, 16i32))?;
    ops::i32_store(vm, 0, l22, 4u32, 9i32)?;
    ops::i32_store(vm, 0, l22, 8u32, 9i32)?;
    ops::i32_store(vm, 0, l22, 12u32, 1i32)?;
    ops::i64_store(vm, 0, l22, 16u32, 4928179806462701161i64)?;
    ops::i32_store8(vm, 0, l22, 24u32, 99i32)?;
    l23 = l22;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l21, l23, host)?;
    'blk_6: {
        if s_i32_0 != 0 {
            l24 = 5i32;
            return Ok(l24);
        } else {
        }
    }
    vm.deduct_1(host)?;
    l25 = l0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 28i32, host)?;
    l26 = s_i32_0;
    ops::i32_store(vm, 0, l26, 0u32, ops::i32_add(l26, 16i32))?;
    ops::i32_store(vm, 0, l26, 4u32, 12i32)?;
    ops::i32_store(vm, 0, l26, 8u32, 12i32)?;
    ops::i32_store(vm, 0, l26, 12u32, 1i32)?;
    ops::i64_store(vm, 0, l26, 16u32, 7593427848265884016i64)?;
    ops::i32_store8(vm, 0, l26, 24u32, 108i32)?;
    ops::i32_store8(vm, 0, l26, 25u32, 117i32)?;
    ops::i32_store8(vm, 0, l26, 26u32, 114i32)?;
    ops::i32_store8(vm, 0, l26, 27u32, 101i32)?;
    l27 = l26;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l25, l27, host)?;
    'blk_7: {
        if s_i32_0 != 0 {
            l28 = 6i32;
            return Ok(l28);
        } else {
        }
    }
    l29 = l0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 30i32, host)?;
    l30 = s_i32_0;
    ops::i32_store(vm, 0, l30, 0u32, ops::i32_add(l30, 16i32))?;
    ops::i32_store(vm, 0, l30, 4u32, 14i32)?;
    ops::i32_store(vm, 0, l30, 8u32, 14i32)?;
    ops::i32_store(vm, 0, l30, 12u32, 1i32)?;
    ops::i64_store(vm, 0, l30, 16u32, 8386658464824651381i64)?;
    ops::i32_store8(vm, 0, l30, 24u32, 101i32)?;
    ops::i32_store8(vm, 0, l30, 25u32, 100i32)?;
    ops::i32_store8(vm, 0, l30, 26u32, 78i32)?;
    ops::i32_store8(vm, 0, l30, 27u32, 111i32)?;
    ops::i32_store8(vm, 0, l30, 28u32, 110i32)?;
    ops::i32_store8(vm, 0, l30, 29u32, 101i32)?;
    l31 = l30;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l29, l31, host)?;
    'blk_8: {
        if s_i32_0 != 0 {
            l32 = 7i32;
            return Ok(l32);
        } else {
        }
    }
    return Err(WasmTrap::Unreachable);
    }

    #[inline(never)]
    pub fn f_3a0a15a3913f(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut l10: i32 = 0i32;
    let mut l11: i32 = 0i32;
    let mut l12: i32 = 0i32;
    let mut l13: i32 = 0i32;
    let mut l14: i32 = 0i32;
    let mut l15: i32 = 0i32;
    let mut l16: i32 = 0i32;
    let mut l17: i32 = 0i32;
    let mut l18: i32 = 0i32;
    let mut l19: i32 = 0i32;
    let mut l20: i32 = 0i32;
    let mut l21: i32 = 0i32;
    let mut l22: i32 = 0i32;
    let mut l23: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l1 = l0;
    l2 = 2524i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l1, l2, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            l3 = l0;
            l4 = 2529i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l3, l4, host)?;
            'blk_2: {
                if s_i32_0 != 0 {
                    l5 = l0;
                    l6 = 2532i32;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l5, l6, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_3: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    l7 = l0;
                    l8 = 2543i32;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l7, l8, host)?;
                    'blk_4: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            l9 = l0;
                            l10 = 2559i32;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l9, l10, host)?;
                            'blk_5: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    l11 = l0;
                                    l12 = 2566i32;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l11, l12, host)?;
                                    'blk_6: {
                                        if s_i32_0 != 0 {
                                            l13 = l0;
                                            l14 = 2569i32;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l13, l14, host)?;
                                        } else {
                                            s_i32_0 = 0i32;
                                        }
                                    }
                                    'blk_7: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = 1i32;
                                        } else {
                                            l15 = l0;
                                            l16 = 2572i32;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l15, l16, host)?;
                                            'blk_8: {
                                                if s_i32_0 != 0 {
                                                    s_i32_0 = 1i32;
                                                } else {
                                                    l17 = l0;
                                                    l18 = 2585i32;
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l17, l18, host)?;
                                                    'blk_9: {
                                                        if s_i32_0 != 0 {
                                                            s_i32_0 = 1i32;
                                                        } else {
                                                            l19 = l0;
                                                            l20 = 2610i32;
                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l19, l20, host)?;
                                                            'blk_10: {
                                                                if s_i32_0 != 0 {
                                                                    l21 = l0;
                                                                    l22 = 2613i32;
                                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l21, l22, host)?;
                                                                } else {
                                                                    s_i32_0 = 0i32;
                                                                }
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    l23 = s_i32_0;
    return Ok(l23);
    }

    #[inline(never)]
    pub fn f_384c1748e79f(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut l10: i32 = 0i32;
    let mut l11: i32 = 0i32;
    let mut l12: i32 = 0i32;
    let mut l13: i32 = 0i32;
    let mut l14: i32 = 0i32;
    let mut l15: i32 = 0i32;
    let mut l16: i32 = 0i32;
    let mut l17: i32 = 0i32;
    let mut l18: i32 = 0i32;
    let mut l19: i32 = 0i32;
    let mut l20: i32 = 0i32;
    let mut l21: i32 = 0i32;
    let mut l22: i32 = 0i32;
    let mut l23: i32 = 0i32;
    let mut l24: i32 = 0i32;
    let mut l25: i32 = 0i32;
    let mut l26: i32 = 0i32;
    let mut l27: i32 = 0i32;
    let mut l28: i32 = 0i32;
    let mut l29: i32 = 0i32;
    let mut l30: i32 = 0i32;
    let mut l31: i32 = 0i32;
    let mut l32: i32 = 0i32;
    let mut l33: i32 = 0i32;
    let mut l34: i32 = 0i32;
    let mut l35: i32 = 0i32;
    let mut l36: i32 = 0i32;
    let mut l37: i32 = 0i32;
    let mut l38: i32 = 0i32;
    let mut l39: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l1 = l0;
    l2 = 2518i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l1, l2, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l3 = l0;
            l4 = 2523i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l3, l4, host)?;
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            l5 = l0;
            l6 = 2527i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l5, l6, host)?;
            'blk_3: {
                if s_i32_0 != 0 {
                    l7 = l0;
                    l8 = 2528i32;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l7, l8, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_4: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    l9 = l0;
                    l10 = 2533i32;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l9, l10, host)?;
                    'blk_5: {
                        if s_i32_0 != 0 {
                            l11 = l0;
                            l12 = 2540i32;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l11, l12, host)?;
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    'blk_6: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            l13 = l0;
                            l14 = 2546i32;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l13, l14, host)?;
                            'blk_7: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    l15 = l0;
                                    l16 = 2553i32;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l15, l16, host)?;
                                    'blk_8: {
                                        if s_i32_0 != 0 {
                                            l17 = l0;
                                            l18 = 2558i32;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l17, l18, host)?;
                                        } else {
                                            s_i32_0 = 0i32;
                                        }
                                    }
                                    'blk_9: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = 1i32;
                                        } else {
                                            l19 = l0;
                                            l20 = 2560i32;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l19, l20, host)?;
                                            'blk_10: {
                                                if s_i32_0 != 0 {
                                                    l21 = l0;
                                                    l22 = 2561i32;
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l21, l22, host)?;
                                                } else {
                                                    s_i32_0 = 0i32;
                                                }
                                            }
                                            'blk_11: {
                                                if s_i32_0 != 0 {
                                                    s_i32_0 = 1i32;
                                                } else {
                                                    l23 = l0;
                                                    l24 = 2563i32;
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l23, l24, host)?;
                                                    'blk_12: {
                                                        if s_i32_0 != 0 {
                                                            s_i32_0 = 1i32;
                                                        } else {
                                                            l25 = l0;
                                                            l26 = 2570i32;
                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l25, l26, host)?;
                                                            'blk_13: {
                                                                if s_i32_0 != 0 {
                                                                    l27 = l0;
                                                                    l28 = 2571i32;
                                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l27, l28, host)?;
                                                                } else {
                                                                    s_i32_0 = 0i32;
                                                                }
                                                            }
                                                            'blk_14: {
                                                                if s_i32_0 != 0 {
                                                                    s_i32_0 = 1i32;
                                                                } else {
                                                                    l29 = l0;
                                                                    l30 = 2581i32;
                                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l29, l30, host)?;
                                                                    'blk_15: {
                                                                        if s_i32_0 != 0 {
                                                                            l31 = l0;
                                                                            l32 = 2583i32;
                                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l31, l32, host)?;
                                                                        } else {
                                                                            s_i32_0 = 0i32;
                                                                        }
                                                                    }
                                                                    'blk_16: {
                                                                        if s_i32_0 != 0 {
                                                                            s_i32_0 = 1i32;
                                                                        } else {
                                                                            l33 = l0;
                                                                            l34 = 2609i32;
                                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l33, l34, host)?;
                                                                            'blk_17: {
                                                                                if s_i32_0 != 0 {
                                                                                    s_i32_0 = 1i32;
                                                                                } else {
                                                                                    l35 = l0;
                                                                                    l36 = 2614i32;
                                                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l35, l36, host)?;
                                                                                    'blk_18: {
                                                                                        if s_i32_0 != 0 {
                                                                                            l37 = l0;
                                                                                            l38 = 2615i32;
                                                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l37, l38, host)?;
                                                                                        } else {
                                                                                            s_i32_0 = 0i32;
                                                                                        }
                                                                                    }
                                                                                }
                                                                            }
                                                                        }
                                                                    }
                                                                }
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    l39 = s_i32_0;
    return Ok(l39);
    }

    #[inline(never)]
    pub fn f_90e10156fd55(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l1 = l0;
    l2 = 2564i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l1, l2, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            l3 = l0;
            l4 = 2565i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l3, l4, host)?;
        }
    }
    l5 = s_i32_0;
    return Ok(l5);
    }

    #[inline(never)]
    pub fn f_f4198b7eedae(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i64 = 0i64;
    let mut l4: i64 = 0i64;
    let mut l5: i64 = 0i64;
    let mut l6: i64 = 0i64;
    let mut l7: i32 = 0i32;
    let mut l8: i64 = 0i64;
    let mut l9: i32 = 0i32;
    let mut l10: i32 = 0i32;
    let mut l11: i32 = 0i32;
    let mut l12: i64 = 0i64;
    let mut l13: i64 = 0i64;
    let mut l14: i64 = 0i64;
    let mut l15: i32 = 0i32;
    let mut l16: i32 = 0i32;
    let mut l17: i32 = 0i32;
    let mut l18: i32 = 0i32;
    let mut l19: i32 = 0i32;
    let mut l20: i32 = 0i32;
    let mut l21: i32 = 0i32;
    let mut l22: i64 = 0i64;
    let mut l23: i32 = 0i32;
    let mut l24: i32 = 0i32;
    let mut l25: i32 = 0i32;
    let mut l26: i32 = 0i32;
    let mut l27: i32 = 0i32;
    let mut l28: i32 = 0i32;
    let mut l29: i32 = 0i32;
    let mut l30: i32 = 0i32;
    let mut l31: i32 = 0i32;
    let mut l32: i64 = 0i64;
    let mut l33: i32 = 0i32;
    let mut l34: i32 = 0i32;
    let mut l35: i32 = 0i32;
    let mut l36: i32 = 0i32;
    let mut l37: i32 = 0i32;
    let mut l38: i64 = 0i64;
    let mut l39: i32 = 0i32;
    let mut l40: i32 = 0i32;
    let mut l41: i32 = 0i32;
    let mut l42: i32 = 0i32;
    let mut l43: i32 = 0i32;
    let mut l44: i32 = 0i32;
    let mut l45: i32 = 0i32;
    let mut l46: i32 = 0i32;
    let mut l47: i32 = 0i32;
    let mut l48: i32 = 0i32;
    let mut l49: i32 = 0i32;
    let mut l50: i32 = 0i32;
    let mut l51: i32 = 0i32;
    let mut l52: i32 = 0i32;
    let mut l53: i32 = 0i32;
    let mut l54: i32 = 0i32;
    let mut l55: i32 = 0i32;
    let mut l56: i32 = 0i32;
    let mut l57: i32 = 0i32;
    let mut l58: i32 = 0i32;
    let mut l59: i32 = 0i32;
    let mut l60: i32 = 0i32;
    let mut l61: i32 = 0i32;
    let mut l62: i64 = 0i64;
    let mut l63: i32 = 0i32;
    let mut l64: i32 = 0i32;
    let mut l65: i32 = 0i32;
    let mut l66: i32 = 0i32;
    let mut l67: i32 = 0i32;
    let mut l68: i64 = 0i64;
    let mut l69: i32 = 0i32;
    let mut l70: i32 = 0i32;
    let mut l71: i32 = 0i32;
    let mut l72: i32 = 0i32;
    let mut l73: i32 = 0i32;
    let mut l74: i32 = 0i32;
    let mut l75: i32 = 0i32;
    let mut l76: i32 = 0i32;
    let mut l77: i32 = 0i32;
    let mut l78: i32 = 0i32;
    let mut l79: i32 = 0i32;
    let mut l80: i32 = 0i32;
    let mut l81: i32 = 0i32;
    let mut l82: i32 = 0i32;
    let mut l83: i32 = 0i32;
    let mut l84: i32 = 0i32;
    let mut l85: i32 = 0i32;
    let mut l86: i32 = 0i32;
    let mut l87: i32 = 0i32;
    let mut l88: i64 = 0i64;
    let mut l89: i32 = 0i32;
    let mut l90: i32 = 0i32;
    let mut l91: i32 = 0i32;
    let mut l92: i32 = 0i32;
    let mut l93: i32 = 0i32;
    let mut l94: i64 = 0i64;
    let mut l95: i32 = 0i32;
    let mut l96: i32 = 0i32;
    let mut l97: i32 = 0i32;
    let mut l98: i32 = 0i32;
    let mut l99: i32 = 0i32;
    let mut l100: i32 = 0i32;
    let mut l101: i32 = 0i32;
    let mut l102: i32 = 0i32;
    let mut l103: i32 = 0i32;
    let mut l104: i32 = 0i32;
    let mut l105: i32 = 0i32;
    let mut l106: i32 = 0i32;
    let mut l107: i32 = 0i32;
    let mut l108: i32 = 0i32;
    let mut l109: i32 = 0i32;
    let mut l110: i32 = 0i32;
    let mut l111: i32 = 0i32;
    let mut l112: i32 = 0i32;
    let mut l113: i32 = 0i32;
    let mut l114: i32 = 0i32;
    let mut l115: i32 = 0i32;
    let mut l116: i32 = 0i32;
    let mut l117: i32 = 0i32;
    let mut l118: i32 = 0i32;
    let mut l119: i32 = 0i32;
    let mut l120: i32 = 0i32;
    let mut l121: i32 = 0i32;
    let mut l122: i32 = 0i32;
    let mut l123: i32 = 0i32;
    let mut l124: i32 = 0i32;
    let mut l125: i64 = 0i64;
    let mut l126: i32 = 0i32;
    let mut l127: i32 = 0i32;
    let mut l128: i32 = 0i32;
    let mut l129: i32 = 0i32;
    let mut l130: i64 = 0i64;
    let mut l131: i64 = 0i64;
    let mut l132: i32 = 0i32;
    let mut l133: i32 = 0i32;
    let mut l134: i32 = 0i32;
    let mut l135: i64 = 0i64;
    let mut l136: i32 = 0i32;
    let mut l137: i32 = 0i32;
    let mut l138: i32 = 0i32;
    let mut l139: i32 = 0i32;
    let mut l140: i32 = 0i32;
    let mut l141: i32 = 0i32;
    let mut l142: i32 = 0i32;
    let mut l143: i32 = 0i32;
    let mut l144: i32 = 0i32;
    let mut l145: i32 = 0i32;
    let mut l146: i32 = 0i32;
    let mut l147: i32 = 0i32;
    let mut l148: i32 = 0i32;
    let mut l149: i32 = 0i32;
    let mut l150: i32 = 0i32;
    let mut l151: i32 = 0i32;
    let mut l152: i32 = 0i32;
    let mut l153: i64 = 0i64;
    let mut l154: i32 = 0i32;
    let mut l155: i32 = 0i32;
    let mut l156: i32 = 0i32;
    let mut l157: i32 = 0i32;
    let mut l158: i32 = 0i32;
    let mut l159: i64 = 0i64;
    let mut l160: i32 = 0i32;
    let mut l161: i32 = 0i32;
    let mut l162: i32 = 0i32;
    let mut l163: i32 = 0i32;
    let mut l164: i32 = 0i32;
    let mut l165: i32 = 0i32;
    let mut l166: i32 = 0i32;
    let mut l167: i64 = 0i64;
    let mut l168: i32 = 0i32;
    let mut l169: i32 = 0i32;
    let mut l170: i32 = 0i32;
    let mut l171: i32 = 0i32;
    let mut l172: i32 = 0i32;
    let mut l173: i64 = 0i64;
    let mut l174: i32 = 0i32;
    let mut l175: i64 = 0i64;
    let mut l176: i32 = 0i32;
    let mut l177: i32 = 0i32;
    let mut l178: i32 = 0i32;
    let mut l179: i64 = 0i64;
    let mut l180: i64 = 0i64;
    let mut l181: i64 = 0i64;
    let mut l182: i32 = 0i32;
    let mut l183: i64 = 0i64;
    let mut l184: i32 = 0i32;
    let mut l185: i32 = 0i32;
    let mut l186: i32 = 0i32;
    let mut l187: i64 = 0i64;
    let mut l188: i64 = 0i64;
    let mut l189: i32 = 0i32;
    let mut l190: i64 = 0i64;
    let mut l191: i32 = 0i32;
    let mut l192: i32 = 0i32;
    let mut l193: i32 = 0i32;
    let mut l194: i32 = 0i32;
    let mut l195: i32 = 0i32;
    let mut l196: i32 = 0i32;
    let mut l197: i32 = 0i32;
    let mut l198: i32 = 0i32;
    let mut l199: i32 = 0i32;
    let mut l200: i32 = 0i32;
    let mut l201: i32 = 0i32;
    let mut l202: i32 = 0i32;
    let mut l203: i32 = 0i32;
    let mut l204: i32 = 0i32;
    let mut l205: i32 = 0i32;
    let mut l206: i32 = 0i32;
    let mut l207: i32 = 0i32;
    let mut l208: i32 = 0i32;
    let mut l209: i32 = 0i32;
    let mut l210: i32 = 0i32;
    let mut l211: i32 = 0i32;
    let mut l212: i32 = 0i32;
    let mut l213: i64 = 0i64;
    let mut l214: i32 = 0i32;
    let mut l215: i32 = 0i32;
    let mut l216: i32 = 0i32;
    let mut l217: i32 = 0i32;
    let mut l218: i32 = 0i32;
    let mut l219: i64 = 0i64;
    let mut l220: i32 = 0i32;
    let mut l221: i64 = 0i64;
    let mut l222: i64 = 0i64;
    let mut l223: i64 = 0i64;
    let mut l224: i64 = 0i64;
    let mut l225: i64 = 0i64;
    let mut l226: i32 = 0i32;
    let mut l227: i64 = 0i64;
    let mut l228: i32 = 0i32;
    let mut l229: i64 = 0i64;
    let mut l230: i64 = 0i64;
    let mut l231: i64 = 0i64;
    let mut l232: i32 = 0i32;
    let mut l233: i64 = 0i64;
    let mut l234: i64 = 0i64;
    let mut l235: i64 = 0i64;
    let mut l236: i64 = 0i64;
    let mut l237: i64 = 0i64;
    let mut l238: i32 = 0i32;
    let mut l239: i64 = 0i64;
    let mut l240: i32 = 0i32;
    let mut l241: i32 = 0i32;
    let mut l242: i64 = 0i64;
    let mut l243: i32 = 0i32;
    let mut l244: i32 = 0i32;
    let mut l245: i32 = 0i32;
    let mut l246: i64 = 0i64;
    let mut l247: i64 = 0i64;
    let mut l248: i32 = 0i32;
    let mut l249: i64 = 0i64;
    let mut l250: i32 = 0i32;
    let mut l251: i32 = 0i32;
    let mut l252: i32 = 0i32;
    let mut l253: i32 = 0i32;
    let mut l254: i32 = 0i32;
    let mut l255: i64 = 0i64;
    let mut l256: i32 = 0i32;
    let mut l257: i32 = 0i32;
    let mut l258: i32 = 0i32;
    let mut l259: i32 = 0i32;
    let mut l260: i32 = 0i32;
    let mut l261: i64 = 0i64;
    let mut l262: i32 = 0i32;
    let mut l263: i32 = 0i32;
    let mut l264: i64 = 0i64;
    let mut l265: i32 = 0i32;
    let mut l266: i64 = 0i64;
    let mut l267: i64 = 0i64;
    let mut l268: i32 = 0i32;
    let mut l269: i32 = 0i32;
    let mut l270: i32 = 0i32;
    let mut l271: i32 = 0i32;
    let mut l272: i32 = 0i32;
    let mut l273: i32 = 0i32;
    let mut l274: i64 = 0i64;
    let mut l275: i32 = 0i32;
    let mut l276: i32 = 0i32;
    let mut l277: i32 = 0i32;
    let mut l278: i32 = 0i32;
    let mut l279: i32 = 0i32;
    let mut l280: i64 = 0i64;
    let mut l281: i32 = 0i32;
    let mut l282: i32 = 0i32;
    let mut l283: i64 = 0i64;
    let mut l284: i32 = 0i32;
    let mut l285: i64 = 0i64;
    let mut l286: i64 = 0i64;
    let mut l287: i32 = 0i32;
    let mut l288: i64 = 0i64;
    let mut l289: i32 = 0i32;
    let mut l290: i32 = 0i32;
    let mut l291: i32 = 0i32;
    let mut l292: i32 = 0i32;
    let mut l293: i32 = 0i32;
    let mut l294: i32 = 0i32;
    let mut l295: i32 = 0i32;
    let mut l296: i32 = 0i32;
    let mut l297: i64 = 0i64;
    let mut l298: i32 = 0i32;
    let mut l299: i32 = 0i32;
    let mut l300: i32 = 0i32;
    let mut l301: i32 = 0i32;
    let mut l302: i32 = 0i32;
    let mut l303: i64 = 0i64;
    let mut l304: i32 = 0i32;
    let mut l305: i32 = 0i32;
    let mut l306: i64 = 0i64;
    let mut l307: i32 = 0i32;
    let mut l308: i32 = 0i32;
    let mut l309: i32 = 0i32;
    let mut l310: i32 = 0i32;
    let mut l311: i32 = 0i32;
    let mut l312: i32 = 0i32;
    let mut l313: i32 = 0i32;
    let mut l314: i32 = 0i32;
    let mut l315: i32 = 0i32;
    let mut l316: i32 = 0i32;
    let mut l317: i32 = 0i32;
    let mut l318: i32 = 0i32;
    let mut l319: i32 = 0i32;
    let mut l320: i32 = 0i32;
    let mut l321: i32 = 0i32;
    let mut l322: i32 = 0i32;
    let mut l323: i32 = 0i32;
    let mut l324: i32 = 0i32;
    let mut l325: i32 = 0i32;
    let mut l326: i32 = 0i32;
    let mut l327: i32 = 0i32;
    let mut l328: i32 = 0i32;
    let mut l329: i64 = 0i64;
    let mut l330: i32 = 0i32;
    let mut l331: i32 = 0i32;
    let mut l332: i32 = 0i32;
    let mut l333: i32 = 0i32;
    let mut l334: i64 = 0i64;
    let mut l335: i32 = 0i32;
    let mut l336: i64 = 0i64;
    let mut l337: i32 = 0i32;
    let mut l338: i32 = 0i32;
    let mut l339: i64 = 0i64;
    let mut l340: i64 = 0i64;
    let mut l341: i32 = 0i32;
    let mut l342: i64 = 0i64;
    let mut l343: i32 = 0i32;
    let mut l344: i32 = 0i32;
    let mut l345: i32 = 0i32;
    let mut l346: i64 = 0i64;
    let mut l347: i64 = 0i64;
    let mut l348: i32 = 0i32;
    let mut l349: i64 = 0i64;
    let mut l350: i32 = 0i32;
    let mut l351: i32 = 0i32;
    let mut l352: i32 = 0i32;
    let mut l353: i32 = 0i32;
    let mut l354: i64 = 0i64;
    let mut l355: i32 = 0i32;
    let mut l356: i32 = 0i32;
    let mut l357: i32 = 0i32;
    let mut l358: i32 = 0i32;
    let mut l359: i32 = 0i32;
    let mut l360: i32 = 0i32;
    let mut l361: i32 = 0i32;
    let mut l362: i32 = 0i32;
    let mut l363: i32 = 0i32;
    let mut l364: i32 = 0i32;
    let mut l365: i32 = 0i32;
    let mut l366: i32 = 0i32;
    let mut l367: i32 = 0i32;
    let mut l368: i32 = 0i32;
    let mut l369: i32 = 0i32;
    let mut l370: i32 = 0i32;
    let mut l371: i32 = 0i32;
    let mut l372: i32 = 0i32;
    let mut l373: i32 = 0i32;
    let mut l374: i64 = 0i64;
    let mut l375: i32 = 0i32;
    let mut l376: i32 = 0i32;
    let mut l377: i32 = 0i32;
    let mut l378: i32 = 0i32;
    let mut l379: i32 = 0i32;
    let mut l380: i64 = 0i64;
    let mut l381: i32 = 0i32;
    let mut l382: i32 = 0i32;
    let mut l383: i64 = 0i64;
    let mut l384: i32 = 0i32;
    let mut l385: i64 = 0i64;
    let mut l386: i32 = 0i32;
    let mut l387: i64 = 0i64;
    let mut l388: i32 = 0i32;
    let mut l389: i32 = 0i32;
    let mut l390: i64 = 0i64;
    let mut l391: i64 = 0i64;
    let mut l392: i32 = 0i32;
    let mut l393: i64 = 0i64;
    let mut l394: i32 = 0i32;
    let mut l395: i32 = 0i32;
    let mut l396: i32 = 0i32;
    let mut l397: i64 = 0i64;
    let mut l398: i64 = 0i64;
    let mut l399: i32 = 0i32;
    let mut l400: i64 = 0i64;
    let mut l401: i32 = 0i32;
    let mut l402: i32 = 0i32;
    let mut l403: i32 = 0i32;
    let mut l404: i32 = 0i32;
    let mut l405: i32 = 0i32;
    let mut l406: i32 = 0i32;
    let mut l407: i32 = 0i32;
    let mut l408: i32 = 0i32;
    let mut l409: i32 = 0i32;
    let mut l410: i32 = 0i32;
    let mut l411: i32 = 0i32;
    let mut l412: i32 = 0i32;
    let mut l413: i32 = 0i32;
    let mut l414: i32 = 0i32;
    let mut l415: i32 = 0i32;
    let mut l416: i32 = 0i32;
    let mut l417: i32 = 0i32;
    let mut l418: i32 = 0i32;
    let mut l419: i32 = 0i32;
    let mut l420: i32 = 0i32;
    let mut l421: i32 = 0i32;
    let mut l422: i64 = 0i64;
    let mut l423: i32 = 0i32;
    let mut l424: i32 = 0i32;
    let mut l425: i32 = 0i32;
    let mut l426: i32 = 0i32;
    let mut l427: i32 = 0i32;
    let mut l428: i64 = 0i64;
    let mut l429: i32 = 0i32;
    let mut l430: i32 = 0i32;
    let mut l431: i64 = 0i64;
    let mut l432: i32 = 0i32;
    let mut l433: i32 = 0i32;
    let mut l434: i64 = 0i64;
    let mut l435: i32 = 0i32;
    let mut l436: i32 = 0i32;
    let mut l437: i64 = 0i64;
    let mut l438: i32 = 0i32;
    let mut l439: i32 = 0i32;
    let mut l440: i32 = 0i32;
    let mut l441: i32 = 0i32;
    let mut l442: i32 = 0i32;
    let mut l443: i32 = 0i32;
    let mut l444: i32 = 0i32;
    let mut l445: i32 = 0i32;
    let mut l446: i32 = 0i32;
    let mut l447: i32 = 0i32;
    let mut l448: i32 = 0i32;
    let mut l449: i32 = 0i32;
    let mut l450: i32 = 0i32;
    let mut l451: i32 = 0i32;
    let mut l452: i32 = 0i32;
    let mut l453: i32 = 0i32;
    let mut l454: i32 = 0i32;
    let mut l455: i32 = 0i32;
    let mut l456: i32 = 0i32;
    let mut l457: i32 = 0i32;
    let mut l458: i32 = 0i32;
    let mut l459: i32 = 0i32;
    let mut l460: i64 = 0i64;
    let mut l461: i32 = 0i32;
    let mut l462: i32 = 0i32;
    let mut l463: i32 = 0i32;
    let mut l464: i32 = 0i32;
    let mut l465: i64 = 0i64;
    let mut l466: i32 = 0i32;
    let mut l467: i64 = 0i64;
    let mut l468: i32 = 0i32;
    let mut l469: i32 = 0i32;
    let mut l470: i64 = 0i64;
    let mut l471: i64 = 0i64;
    let mut l472: i32 = 0i32;
    let mut l473: i64 = 0i64;
    let mut l474: i32 = 0i32;
    let mut l475: i32 = 0i32;
    let mut l476: i32 = 0i32;
    let mut l477: i64 = 0i64;
    let mut l478: i64 = 0i64;
    let mut l479: i32 = 0i32;
    let mut l480: i64 = 0i64;
    let mut l481: i32 = 0i32;
    let mut l482: i32 = 0i32;
    let mut l483: i32 = 0i32;
    let mut l484: i32 = 0i32;
    let mut l485: i64 = 0i64;
    let mut l486: i32 = 0i32;
    let mut l487: i32 = 0i32;
    let mut l488: i64 = 0i64;
    let mut l489: i32 = 0i32;
    let mut l490: i32 = 0i32;
    let mut l491: i32 = 0i32;
    let mut l492: i32 = 0i32;
    let mut l493: i32 = 0i32;
    let mut l494: i32 = 0i32;
    let mut l495: i32 = 0i32;
    let mut l496: i32 = 0i32;
    let mut l497: i32 = 0i32;
    let mut l498: i32 = 0i32;
    let mut l499: i32 = 0i32;
    let mut l500: i32 = 0i32;
    let mut l501: i32 = 0i32;
    let mut l502: i32 = 0i32;
    let mut l503: i32 = 0i32;
    let mut l504: i32 = 0i32;
    let mut l505: i32 = 0i32;
    let mut l506: i32 = 0i32;
    let mut l507: i32 = 0i32;
    let mut l508: i64 = 0i64;
    let mut l509: i32 = 0i32;
    let mut l510: i32 = 0i32;
    let mut l511: i32 = 0i32;
    let mut l512: i32 = 0i32;
    let mut l513: i32 = 0i32;
    let mut l514: i64 = 0i64;
    let mut l515: i32 = 0i32;
    let mut l516: i32 = 0i32;
    let mut l517: i32 = 0i32;
    let mut l518: i32 = 0i32;
    let mut l519: i32 = 0i32;
    let mut l520: i32 = 0i32;
    let mut l521: i32 = 0i32;
    let mut l522: i32 = 0i32;
    let mut l523: i32 = 0i32;
    let mut l524: i32 = 0i32;
    let mut l525: i32 = 0i32;
    let mut l526: i32 = 0i32;
    let mut l527: i32 = 0i32;
    let mut l528: i32 = 0i32;
    let mut l529: i32 = 0i32;
    let mut l530: i32 = 0i32;
    let mut l531: i32 = 0i32;
    let mut l532: i32 = 0i32;
    let mut l533: i32 = 0i32;
    let mut l534: i32 = 0i32;
    let mut l535: i32 = 0i32;
    let mut l536: i64 = 0i64;
    let mut l537: i32 = 0i32;
    let mut l538: i32 = 0i32;
    let mut l539: i32 = 0i32;
    let mut l540: i32 = 0i32;
    let mut l541: i32 = 0i32;
    let mut l542: i64 = 0i64;
    let mut l543: i32 = 0i32;
    let mut l544: i64 = 0i64;
    let mut l545: i32 = 0i32;
    let mut l546: i32 = 0i32;
    let mut l547: i32 = 0i32;
    let mut l548: i64 = 0i64;
    let mut l549: i64 = 0i64;
    let mut l550: i64 = 0i64;
    let mut l551: i32 = 0i32;
    let mut l552: i64 = 0i64;
    let mut l553: i32 = 0i32;
    let mut l554: i32 = 0i32;
    let mut l555: i32 = 0i32;
    let mut l556: i64 = 0i64;
    let mut l557: i64 = 0i64;
    let mut l558: i32 = 0i32;
    let mut l559: i64 = 0i64;
    let mut l560: i32 = 0i32;
    let mut l561: i32 = 0i32;
    let mut l562: i32 = 0i32;
    let mut l563: i32 = 0i32;
    let mut l564: i32 = 0i32;
    let mut l565: i32 = 0i32;
    let mut l566: i32 = 0i32;
    let mut l567: i32 = 0i32;
    let mut l568: i32 = 0i32;
    let mut l569: i32 = 0i32;
    let mut l570: i32 = 0i32;
    let mut l571: i32 = 0i32;
    let mut l572: i32 = 0i32;
    let mut l573: i32 = 0i32;
    let mut l574: i32 = 0i32;
    let mut l575: i32 = 0i32;
    let mut l576: i32 = 0i32;
    let mut l577: i32 = 0i32;
    let mut l578: i32 = 0i32;
    let mut l579: i32 = 0i32;
    let mut l580: i32 = 0i32;
    let mut l581: i64 = 0i64;
    let mut l582: i32 = 0i32;
    let mut l583: i32 = 0i32;
    let mut l584: i32 = 0i32;
    let mut l585: i32 = 0i32;
    let mut l586: i64 = 0i64;
    let mut l587: i32 = 0i32;
    let mut l588: i32 = 0i32;
    let mut l589: i32 = 0i32;
    let mut l590: i64 = 0i64;
    let mut l591: i64 = 0i64;
    let mut l592: i64 = 0i64;
    let mut l593: i32 = 0i32;
    let mut l594: i64 = 0i64;
    let mut l595: i32 = 0i32;
    let mut l596: i32 = 0i32;
    let mut l597: i32 = 0i32;
    let mut l598: i64 = 0i64;
    let mut l599: i64 = 0i64;
    let mut l600: i32 = 0i32;
    let mut l601: i64 = 0i64;
    let mut l602: i32 = 0i32;
    let mut l603: i32 = 0i32;
    let mut l604: i32 = 0i32;
    let mut l605: i32 = 0i32;
    let mut l606: i64 = 0i64;
    let mut l607: i64 = 0i64;
    let mut l608: i32 = 0i32;
    let mut l609: i64 = 0i64;
    let mut l610: i32 = 0i32;
    let mut l611: i32 = 0i32;
    let mut l612: i32 = 0i32;
    let mut l613: i32 = 0i32;
    let mut l614: i32 = 0i32;
    let mut l615: i32 = 0i32;
    let mut l616: i64 = 0i64;
    let mut l617: i32 = 0i32;
    let mut l618: i32 = 0i32;
    let mut l619: i32 = 0i32;
    let mut l620: i32 = 0i32;
    let mut l621: i32 = 0i32;
    let mut l622: i64 = 0i64;
    let mut l623: i32 = 0i32;
    let mut l624: i32 = 0i32;
    let mut l625: i64 = 0i64;
    let mut l626: i32 = 0i32;
    let mut l627: i32 = 0i32;
    let mut l628: i64 = 0i64;
    let mut l629: i32 = 0i32;
    let mut l630: i32 = 0i32;
    let mut l631: i32 = 0i32;
    let mut l632: i32 = 0i32;
    let mut l633: i32 = 0i32;
    let mut l634: i32 = 0i32;
    let mut l635: i32 = 0i32;
    let mut l636: i32 = 0i32;
    let mut l637: i32 = 0i32;
    let mut l638: i64 = 0i64;
    let mut l639: i32 = 0i32;
    let mut l640: i32 = 0i32;
    let mut l641: i32 = 0i32;
    let mut l642: i32 = 0i32;
    let mut l643: i32 = 0i32;
    let mut l644: i64 = 0i64;
    let mut l645: i32 = 0i32;
    let mut l646: i32 = 0i32;
    let mut l647: i64 = 0i64;
    let mut l648: i32 = 0i32;
    let mut l649: i32 = 0i32;
    let mut l650: i32 = 0i32;
    let mut l651: i32 = 0i32;
    let mut l652: i32 = 0i32;
    let mut l653: i32 = 0i32;
    let mut l654: i32 = 0i32;
    let mut l655: i32 = 0i32;
    let mut l656: i64 = 0i64;
    let mut l657: i32 = 0i32;
    let mut l658: i32 = 0i32;
    let mut l659: i32 = 0i32;
    let mut l660: i32 = 0i32;
    let mut l661: i32 = 0i32;
    let mut l662: i64 = 0i64;
    let mut l663: i32 = 0i32;
    let mut l664: i32 = 0i32;
    let mut l665: i64 = 0i64;
    let mut l666: i32 = 0i32;
    let mut l667: i32 = 0i32;
    let mut l668: i64 = 0i64;
    let mut l669: i32 = 0i32;
    let mut l670: i32 = 0i32;
    let mut l671: i64 = 0i64;
    let mut l672: i32 = 0i32;
    let mut l673: i32 = 0i32;
    let mut l674: i32 = 0i32;
    let mut l675: i32 = 0i32;
    let mut l676: i32 = 0i32;
    let mut l677: i32 = 0i32;
    let mut l678: i32 = 0i32;
    let mut l679: i32 = 0i32;
    let mut l680: i32 = 0i32;
    let mut l681: i32 = 0i32;
    let mut l682: i32 = 0i32;
    let mut l683: i32 = 0i32;
    let mut l684: i32 = 0i32;
    let mut l685: i32 = 0i32;
    let mut l686: i32 = 0i32;
    let mut l687: i32 = 0i32;
    let mut l688: i32 = 0i32;
    let mut l689: i32 = 0i32;
    let mut l690: i32 = 0i32;
    let mut l691: i32 = 0i32;
    let mut l692: i32 = 0i32;
    let mut l693: i32 = 0i32;
    let mut l694: i64 = 0i64;
    let mut l695: i32 = 0i32;
    let mut l696: i32 = 0i32;
    let mut l697: i32 = 0i32;
    let mut l698: i32 = 0i32;
    let mut l699: i32 = 0i32;
    let mut l700: i32 = 0i32;
    let mut l701: i32 = 0i32;
    let mut l702: i32 = 0i32;
    let mut l703: i32 = 0i32;
    let mut l704: i64 = 0i64;
    let mut l705: i32 = 0i32;
    let mut l706: i32 = 0i32;
    let mut l707: i32 = 0i32;
    let mut l708: i32 = 0i32;
    let mut l709: i32 = 0i32;
    let mut l710: i32 = 0i32;
    let mut l711: i32 = 0i32;
    let mut l712: i32 = 0i32;
    let mut l713: i32 = 0i32;
    let mut l714: i64 = 0i64;
    let mut l715: i32 = 0i32;
    let mut l716: i32 = 0i32;
    let mut l717: i32 = 0i32;
    let mut l718: i32 = 0i32;
    let mut l719: i64 = 0i64;
    let mut l720: i32 = 0i32;
    let mut l721: i64 = 0i64;
    let mut l722: i64 = 0i64;
    let mut l723: i64 = 0i64;
    let mut l724: i32 = 0i32;
    let mut l725: i64 = 0i64;
    let mut l726: i32 = 0i32;
    let mut l727: i32 = 0i32;
    let mut l728: i32 = 0i32;
    let mut l729: i32 = 0i32;
    let mut l730: i32 = 0i32;
    let mut l731: i32 = 0i32;
    let mut l732: i32 = 0i32;
    let mut l733: i32 = 0i32;
    let mut l734: i64 = 0i64;
    let mut l735: i64 = 0i64;
    let mut l736: i64 = 0i64;
    let mut l737: i32 = 0i32;
    let mut l738: i32 = 0i32;
    let mut l739: i32 = 0i32;
    let mut l740: i64 = 0i64;
    let mut l741: i32 = 0i32;
    let mut l742: i32 = 0i32;
    let mut l743: i32 = 0i32;
    let mut l744: i32 = 0i32;
    let mut l745: i32 = 0i32;
    let mut l746: i32 = 0i32;
    let mut l747: i32 = 0i32;
    let mut l748: i64 = 0i64;
    let mut l749: i32 = 0i32;
    let mut l750: i32 = 0i32;
    let mut l751: i32 = 0i32;
    let mut l752: i32 = 0i32;
    let mut l753: i32 = 0i32;
    let mut l754: i64 = 0i64;
    let mut l755: i32 = 0i32;
    let mut l756: i32 = 0i32;
    let mut l757: i32 = 0i32;
    let mut l758: i32 = 0i32;
    let mut l759: i64 = 0i64;
    let mut l760: i32 = 0i32;
    let mut l761: i32 = 0i32;
    let mut l762: i32 = 0i32;
    let mut l763: i32 = 0i32;
    let mut l764: i32 = 0i32;
    let mut l765: i32 = 0i32;
    let mut l766: i32 = 0i32;
    let mut l767: i64 = 0i64;
    let mut l768: i32 = 0i32;
    let mut l769: i32 = 0i32;
    let mut l770: i32 = 0i32;
    let mut l771: i32 = 0i32;
    let mut l772: i64 = 0i64;
    let mut l773: i32 = 0i32;
    let mut l774: i32 = 0i32;
    let mut l775: i64 = 0i64;
    let mut l776: i32 = 0i32;
    let mut l777: i32 = 0i32;
    let mut l778: i32 = 0i32;
    let mut l779: i32 = 0i32;
    let mut l780: i32 = 0i32;
    let mut l781: i32 = 0i32;
    let mut l782: i32 = 0i32;
    let mut l783: i32 = 0i32;
    let mut l784: i64 = 0i64;
    let mut l785: i32 = 0i32;
    let mut l786: i32 = 0i32;
    let mut l787: i32 = 0i32;
    let mut l788: i32 = 0i32;
    let mut l789: i64 = 0i64;
    let mut l790: i32 = 0i32;
    let mut l791: i32 = 0i32;
    let mut l792: i64 = 0i64;
    let mut l793: i32 = 0i32;
    let mut l794: i32 = 0i32;
    let mut l795: i64 = 0i64;
    let mut l796: i32 = 0i32;
    let mut l797: i32 = 0i32;
    let mut l798: i32 = 0i32;
    let mut l799: i32 = 0i32;
    let mut l800: i32 = 0i32;
    let mut l801: i32 = 0i32;
    let mut l802: i32 = 0i32;
    let mut l803: i32 = 0i32;
    let mut l804: i32 = 0i32;
    let mut l805: i64 = 0i64;
    let mut l806: i32 = 0i32;
    let mut l807: i32 = 0i32;
    let mut l808: i32 = 0i32;
    let mut l809: i32 = 0i32;
    let mut l810: i32 = 0i32;
    let mut l811: i64 = 0i64;
    let mut l812: i32 = 0i32;
    let mut l813: i32 = 0i32;
    let mut l814: i64 = 0i64;
    let mut l815: i32 = 0i32;
    let mut l816: i32 = 0i32;
    let mut l817: i32 = 0i32;
    let mut l818: i32 = 0i32;
    let mut l819: i32 = 0i32;
    let mut l820: i32 = 0i32;
    let mut l821: i32 = 0i32;
    let mut l822: i32 = 0i32;
    let mut l823: i32 = 0i32;
    let mut l824: i32 = 0i32;
    let mut l825: i32 = 0i32;
    let mut l826: i32 = 0i32;
    let mut l827: i32 = 0i32;
    let mut l828: i32 = 0i32;
    let mut l829: i32 = 0i32;
    let mut l830: i32 = 0i32;
    let mut l831: i32 = 0i32;
    let mut l832: i32 = 0i32;
    let mut l833: i32 = 0i32;
    let mut l834: i32 = 0i32;
    let mut l835: i32 = 0i32;
    let mut l836: i32 = 0i32;
    let mut l837: i64 = 0i64;
    let mut l838: i32 = 0i32;
    let mut l839: i32 = 0i32;
    let mut l840: i32 = 0i32;
    let mut l841: i32 = 0i32;
    let mut l842: i32 = 0i32;
    let mut l843: i64 = 0i64;
    let mut l844: i32 = 0i32;
    let mut l845: i64 = 0i64;
    let mut l846: i32 = 0i32;
    let mut l847: i32 = 0i32;
    let mut l848: i32 = 0i32;
    let mut l849: i64 = 0i64;
    let mut l850: i64 = 0i64;
    let mut l851: i64 = 0i64;
    let mut l852: i32 = 0i32;
    let mut l853: i64 = 0i64;
    let mut l854: i32 = 0i32;
    let mut l855: i32 = 0i32;
    let mut l856: i32 = 0i32;
    let mut l857: i64 = 0i64;
    let mut l858: i64 = 0i64;
    let mut l859: i32 = 0i32;
    let mut l860: i64 = 0i64;
    let mut l861: i32 = 0i32;
    let mut l862: i32 = 0i32;
    let mut l863: i64 = 0i64;
    let mut l864: i32 = 0i32;
    let mut l865: i32 = 0i32;
    let mut l866: i64 = 0i64;
    let mut l867: i32 = 0i32;
    let mut l868: i32 = 0i32;
    let mut l869: i32 = 0i32;
    let mut l870: i32 = 0i32;
    let mut l871: i32 = 0i32;
    let mut l872: i32 = 0i32;
    let mut l873: i64 = 0i64;
    let mut l874: i64 = 0i64;
    let mut l875: i32 = 0i32;
    let mut l876: i32 = 0i32;
    let mut l877: i32 = 0i32;
    let mut l878: i32 = 0i32;
    let mut l879: i32 = 0i32;
    let mut l880: i32 = 0i32;
    let mut l881: i32 = 0i32;
    let mut l882: i32 = 0i32;
    let mut l883: i32 = 0i32;
    let mut l884: i32 = 0i32;
    let mut l885: i32 = 0i32;
    let mut l886: i32 = 0i32;
    let mut l887: i32 = 0i32;
    let mut l888: i32 = 0i32;
    let mut l889: i32 = 0i32;
    let mut l890: i32 = 0i32;
    let mut l891: i32 = 0i32;
    let mut l892: i32 = 0i32;
    let mut l893: i64 = 0i64;
    let mut l894: i32 = 0i32;
    let mut l895: i32 = 0i32;
    let mut l896: i32 = 0i32;
    let mut l897: i32 = 0i32;
    let mut l898: i32 = 0i32;
    let mut l899: i64 = 0i64;
    let mut l900: i32 = 0i32;
    let mut l901: i32 = 0i32;
    let mut l902: i64 = 0i64;
    let mut l903: i32 = 0i32;
    let mut l904: i32 = 0i32;
    let mut l905: i32 = 0i32;
    let mut l906: i32 = 0i32;
    let mut l907: i32 = 0i32;
    let mut l908: i32 = 0i32;
    let mut l909: i32 = 0i32;
    let mut l910: i32 = 0i32;
    let mut l911: i32 = 0i32;
    let mut l912: i32 = 0i32;
    let mut l913: i32 = 0i32;
    let mut l914: i32 = 0i32;
    let mut l915: i32 = 0i32;
    let mut l916: i32 = 0i32;
    let mut l917: i32 = 0i32;
    let mut l918: i32 = 0i32;
    let mut l919: i32 = 0i32;
    let mut l920: i32 = 0i32;
    let mut l921: i32 = 0i32;
    let mut l922: i32 = 0i32;
    let mut l923: i64 = 0i64;
    let mut l924: i32 = 0i32;
    let mut l925: i32 = 0i32;
    let mut l926: i32 = 0i32;
    let mut l927: i32 = 0i32;
    let mut l928: i32 = 0i32;
    let mut l929: i64 = 0i64;
    let mut l930: i32 = 0i32;
    let mut l931: i32 = 0i32;
    let mut l932: i64 = 0i64;
    let mut l933: i32 = 0i32;
    let mut l934: i32 = 0i32;
    let mut l935: i64 = 0i64;
    let mut l936: i32 = 0i32;
    let mut l937: i32 = 0i32;
    let mut l938: i32 = 0i32;
    let mut l939: i32 = 0i32;
    let mut l940: i32 = 0i32;
    let mut l941: i32 = 0i32;
    let mut l942: i32 = 0i32;
    let mut l943: i32 = 0i32;
    let mut l944: i32 = 0i32;
    let mut l945: i32 = 0i32;
    let mut l946: i32 = 0i32;
    let mut l947: i32 = 0i32;
    let mut l948: i32 = 0i32;
    let mut l949: i32 = 0i32;
    let mut l950: i32 = 0i32;
    let mut l951: i32 = 0i32;
    let mut l952: i32 = 0i32;
    let mut l953: i32 = 0i32;
    let mut l954: i32 = 0i32;
    let mut l955: i32 = 0i32;
    let mut l956: i32 = 0i32;
    let mut l957: i64 = 0i64;
    let mut l958: i32 = 0i32;
    let mut l959: i32 = 0i32;
    let mut l960: i32 = 0i32;
    let mut l961: i32 = 0i32;
    let mut l962: i32 = 0i32;
    let mut l963: i64 = 0i64;
    let mut l964: i32 = 0i32;
    let mut l965: i32 = 0i32;
    let mut l966: i64 = 0i64;
    let mut l967: i32 = 0i32;
    let mut l968: i64 = 0i64;
    let mut l969: i32 = 0i32;
    let mut l970: i64 = 0i64;
    let mut l971: i32 = 0i32;
    let mut l972: i32 = 0i32;
    let mut l973: i64 = 0i64;
    let mut l974: i64 = 0i64;
    let mut l975: i32 = 0i32;
    let mut l976: i64 = 0i64;
    let mut l977: i32 = 0i32;
    let mut l978: i32 = 0i32;
    let mut l979: i32 = 0i32;
    let mut l980: i64 = 0i64;
    let mut l981: i64 = 0i64;
    let mut l982: i32 = 0i32;
    let mut l983: i64 = 0i64;
    let mut l984: i32 = 0i32;
    let mut l985: i32 = 0i32;
    let mut l986: i32 = 0i32;
    let mut l987: i32 = 0i32;
    let mut l988: i32 = 0i32;
    let mut l989: i32 = 0i32;
    let mut l990: i32 = 0i32;
    let mut l991: i32 = 0i32;
    let mut l992: i32 = 0i32;
    let mut l993: i32 = 0i32;
    let mut l994: i32 = 0i32;
    let mut l995: i32 = 0i32;
    let mut l996: i32 = 0i32;
    let mut l997: i32 = 0i32;
    let mut l998: i32 = 0i32;
    let mut l999: i32 = 0i32;
    let mut l1000: i32 = 0i32;
    let mut l1001: i32 = 0i32;
    let mut l1002: i32 = 0i32;
    let mut l1003: i32 = 0i32;
    let mut l1004: i64 = 0i64;
    let mut l1005: i32 = 0i32;
    let mut l1006: i32 = 0i32;
    let mut l1007: i32 = 0i32;
    let mut l1008: i32 = 0i32;
    let mut l1009: i32 = 0i32;
    let mut l1010: i64 = 0i64;
    let mut l1011: i32 = 0i32;
    let mut l1012: i32 = 0i32;
    let mut l1013: i32 = 0i32;
    let mut l1014: i32 = 0i32;
    let mut l1015: i32 = 0i32;
    let mut l1016: i32 = 0i32;
    let mut l1017: i32 = 0i32;
    let mut l1018: i32 = 0i32;
    let mut l1019: i32 = 0i32;
    let mut l1020: i32 = 0i32;
    let mut l1021: i32 = 0i32;
    let mut l1022: i32 = 0i32;
    let mut l1023: i32 = 0i32;
    let mut l1024: i32 = 0i32;
    let mut l1025: i32 = 0i32;
    let mut l1026: i32 = 0i32;
    let mut l1027: i32 = 0i32;
    let mut l1028: i32 = 0i32;
    let mut l1029: i32 = 0i32;
    let mut l1030: i32 = 0i32;
    let mut l1031: i32 = 0i32;
    let mut l1032: i64 = 0i64;
    let mut l1033: i32 = 0i32;
    let mut l1034: i32 = 0i32;
    let mut l1035: i32 = 0i32;
    let mut l1036: i32 = 0i32;
    let mut l1037: i32 = 0i32;
    let mut l1038: i32 = 0i32;
    let mut l1039: i32 = 0i32;
    let mut l1040: i32 = 0i32;
    let mut l1041: i32 = 0i32;
    let mut l1042: i32 = 0i32;
    let mut l1043: i64 = 0i64;
    let mut l1044: i32 = 0i32;
    let mut l1045: i32 = 0i32;
    let mut l1046: i32 = 0i32;
    let mut l1047: i32 = 0i32;
    let mut l1048: i32 = 0i32;
    let mut l1049: i32 = 0i32;
    let mut l1050: i64 = 0i64;
    let mut l1051: i32 = 0i32;
    let mut l1052: i32 = 0i32;
    let mut l1053: i64 = 0i64;
    let mut l1054: i32 = 0i32;
    let mut l1055: i32 = 0i32;
    let mut l1056: i64 = 0i64;
    let mut l1057: i32 = 0i32;
    let mut l1058: i32 = 0i32;
    let mut l1059: i64 = 0i64;
    let mut l1060: i32 = 0i32;
    let mut l1061: i32 = 0i32;
    let mut l1062: i32 = 0i32;
    let mut l1063: i32 = 0i32;
    let mut l1064: i32 = 0i32;
    let mut l1065: i32 = 0i32;
    let mut l1066: i32 = 0i32;
    let mut l1067: i32 = 0i32;
    let mut l1068: i32 = 0i32;
    let mut l1069: i32 = 0i32;
    let mut l1070: i32 = 0i32;
    let mut l1071: i32 = 0i32;
    let mut l1072: i32 = 0i32;
    let mut l1073: i32 = 0i32;
    let mut l1074: i32 = 0i32;
    let mut l1075: i32 = 0i32;
    let mut l1076: i32 = 0i32;
    let mut l1077: i32 = 0i32;
    let mut l1078: i32 = 0i32;
    let mut l1079: i32 = 0i32;
    let mut l1080: i32 = 0i32;
    let mut l1081: i32 = 0i32;
    let mut l1082: i32 = 0i32;
    let mut l1083: i32 = 0i32;
    let mut l1084: i32 = 0i32;
    let mut l1085: i32 = 0i32;
    let mut l1086: i32 = 0i32;
    let mut l1087: i32 = 0i32;
    let mut l1088: i32 = 0i32;
    let mut l1089: i64 = 0i64;
    let mut l1090: i32 = 0i32;
    let mut l1091: i32 = 0i32;
    let mut l1092: i32 = 0i32;
    let mut l1093: i32 = 0i32;
    let mut l1094: i32 = 0i32;
    let mut l1095: i32 = 0i32;
    let mut l1096: i32 = 0i32;
    let mut l1097: i64 = 0i64;
    let mut l1098: i32 = 0i32;
    let mut l1099: i32 = 0i32;
    let mut l1100: i32 = 0i32;
    let mut l1101: i32 = 0i32;
    let mut l1102: i32 = 0i32;
    let mut l1103: i32 = 0i32;
    let mut l1104: i32 = 0i32;
    let mut l1105: i32 = 0i32;
    let mut l1106: i32 = 0i32;
    let mut l1107: i32 = 0i32;
    let mut l1108: i64 = 0i64;
    let mut l1109: i32 = 0i32;
    let mut l1110: i32 = 0i32;
    let mut l1111: i32 = 0i32;
    let mut l1112: i32 = 0i32;
    let mut l1113: i32 = 0i32;
    let mut l1114: i64 = 0i64;
    let mut l1115: i32 = 0i32;
    let mut l1116: i64 = 0i64;
    let mut l1117: i32 = 0i32;
    let mut l1118: i32 = 0i32;
    let mut l1119: i32 = 0i32;
    let mut l1120: i64 = 0i64;
    let mut l1121: i64 = 0i64;
    let mut l1122: i64 = 0i64;
    let mut l1123: i32 = 0i32;
    let mut l1124: i64 = 0i64;
    let mut l1125: i32 = 0i32;
    let mut l1126: i32 = 0i32;
    let mut l1127: i32 = 0i32;
    let mut l1128: i64 = 0i64;
    let mut l1129: i64 = 0i64;
    let mut l1130: i32 = 0i32;
    let mut l1131: i64 = 0i64;
    let mut l1132: i32 = 0i32;
    let mut l1133: i32 = 0i32;
    let mut l1134: i64 = 0i64;
    let mut l1135: i32 = 0i32;
    let mut l1136: i32 = 0i32;
    let mut l1137: i32 = 0i32;
    let mut l1138: i32 = 0i32;
    let mut l1139: i32 = 0i32;
    let mut l1140: i64 = 0i64;
    let mut l1141: i64 = 0i64;
    let mut l1142: i32 = 0i32;
    let mut l1143: i64 = 0i64;
    let mut l1144: i32 = 0i32;
    let mut l1145: i32 = 0i32;
    let mut l1146: i32 = 0i32;
    let mut l1147: i32 = 0i32;
    let mut l1148: i64 = 0i64;
    let mut l1149: i64 = 0i64;
    let mut l1150: i64 = 0i64;
    let mut l1151: i32 = 0i32;
    let mut l1152: i32 = 0i32;
    let mut l1153: i64 = 0i64;
    let mut l1154: i32 = 0i32;
    let mut l1155: i32 = 0i32;
    let mut l1156: i64 = 0i64;
    let mut l1157: i32 = 0i32;
    let mut l1158: i32 = 0i32;
    let mut l1159: i64 = 0i64;
    let mut l1160: i32 = 0i32;
    let mut l1161: i32 = 0i32;
    let mut l1162: i32 = 0i32;
    let mut l1163: i32 = 0i32;
    let mut l1164: i32 = 0i32;
    let mut l1165: i32 = 0i32;
    let mut l1166: i32 = 0i32;
    let mut l1167: i32 = 0i32;
    let mut l1168: i32 = 0i32;
    let mut l1169: i32 = 0i32;
    let mut l1170: i64 = 0i64;
    let mut l1171: i32 = 0i32;
    let mut l1172: i32 = 0i32;
    let mut l1173: i32 = 0i32;
    let mut l1174: i32 = 0i32;
    let mut l1175: i64 = 0i64;
    let mut l1176: i64 = 0i64;
    let mut l1177: i32 = 0i32;
    let mut l1178: i64 = 0i64;
    let mut l1179: i32 = 0i32;
    let mut l1180: i32 = 0i32;
    let mut l1181: i32 = 0i32;
    let mut l1182: i64 = 0i64;
    let mut l1183: i64 = 0i64;
    let mut l1184: i32 = 0i32;
    let mut l1185: i64 = 0i64;
    let mut l1186: i32 = 0i32;
    let mut l1187: i32 = 0i32;
    let mut l1188: i32 = 0i32;
    let mut l1189: i32 = 0i32;
    let mut l1190: i32 = 0i32;
    let mut l1191: i64 = 0i64;
    let mut l1192: i32 = 0i32;
    let mut l1193: i32 = 0i32;
    let mut l1194: i32 = 0i32;
    let mut l1195: i32 = 0i32;
    let mut l1196: i32 = 0i32;
    let mut l1197: i32 = 0i32;
    let mut l1198: i32 = 0i32;
    let mut l1199: i32 = 0i32;
    let mut l1200: i32 = 0i32;
    let mut l1201: i32 = 0i32;
    let mut l1202: i32 = 0i32;
    let mut l1203: i32 = 0i32;
    let mut l1204: i32 = 0i32;
    let mut l1205: i32 = 0i32;
    let mut l1206: i32 = 0i32;
    let mut l1207: i32 = 0i32;
    let mut l1208: i32 = 0i32;
    let mut l1209: i32 = 0i32;
    let mut l1210: i64 = 0i64;
    let mut l1211: i32 = 0i32;
    let mut l1212: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l2 = l0;
    l3 = l1;
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l2, l3, host)?;
    l4 = s_i64_0;
    l5 = l4;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 2usize, l0, host)?;
    l6 = s_i64_0;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 3usize, l5, l6, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            return Err(WasmTrap::Unreachable);
        } else {
        }
    }
    l7 = l0;
    l8 = l4;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l7, l8, host)?;
    l9 = s_i32_0;
    l10 = l9;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l10, host)?;
    l11 = s_i32_0;
    l12 = l4;
    l13 = 1i64;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l12, l13, host)?;
    l14 = s_i64_0;
    l15 = l11;
    l16 = 517i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l15, l16, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            l17 = 0i32;
            l18 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
            l19 = s_i32_0;
            ops::i32_store(vm, 0, l19, 0u32, ops::i32_add(l19, 16i32))?;
            ops::i32_store(vm, 0, l19, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l19, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l19, 12u32, 1i32)?;
            l20 = l19;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 9usize, l17, l18, l20, host)?;
            l21 = s_i32_0;
            l22 = l14;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
            l23 = s_i32_0;
            ops::i32_store(vm, 0, l23, 0u32, l21)?;
            ops::i64_store(vm, 0, l23, 8u32, l22)?;
            l24 = l23;
            return Ok(l24);
        } else {
        }
    }
    l25 = l11;
    l26 = 518i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l25, l26, host)?;
    'blk_3: {
        if s_i32_0 != 0 {
            l27 = 0i32;
            l28 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
            l29 = s_i32_0;
            ops::i32_store(vm, 0, l29, 0u32, ops::i32_add(l29, 16i32))?;
            ops::i32_store(vm, 0, l29, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l29, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l29, 12u32, 1i32)?;
            l30 = l29;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 9usize, l27, l28, l30, host)?;
            l31 = s_i32_0;
            l32 = l14;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
            l33 = s_i32_0;
            ops::i32_store(vm, 0, l33, 0u32, l31)?;
            ops::i64_store(vm, 0, l33, 8u32, l32)?;
            l34 = l33;
            return Ok(l34);
        } else {
        }
    }
    l35 = l11;
    l36 = 6i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l35, l36, host)?;
    'blk_4: {
        if s_i32_0 != 0 {
            l37 = l0;
            l38 = l4;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 10usize, l37, l38, host)?;
            l39 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l39, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, s_i32_0, host)?;
            'blk_5: {
                if s_i32_0 != 0 {
                    return Err(WasmTrap::Unreachable);
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l39, 4u32)?;
            l40 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l39, 8u32)?;
            'blk_6: {
                if s_i32_0 != 0 {
                    s_i32_0 = 65536i32;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            l41 = s_i32_0;
            l42 = 1i32;
            l43 = l40;
            l44 = l41;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, l43, l44, host)?;
            l45 = s_i32_0;
            s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 13usize, host)?;
            l46 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l39, 12u32)?;
            l47 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
            l48 = s_i32_0;
            ops::i32_store(vm, 0, l48, 0u32, ops::i32_add(l48, 16i32))?;
            ops::i32_store(vm, 0, l48, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l48, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l48, 12u32, 1i32)?;
            l49 = l48;
            s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 14usize, host)?;
            l50 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
            l51 = s_i32_0;
            ops::i32_store(vm, 0, l51, 0u32, ops::i32_add(l51, 16i32))?;
            ops::i32_store(vm, 0, l51, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l51, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l51, 12u32, 1i32)?;
            l52 = l51;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
            l53 = s_i32_0;
            ops::i32_store(vm, 0, l53, 0u32, ops::i32_add(l53, 16i32))?;
            ops::i32_store(vm, 0, l53, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l53, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l53, 12u32, 1i32)?;
            l54 = l53;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
            l55 = s_i32_0;
            ops::i32_store(vm, 0, l55, 0u32, ops::i32_add(l55, 16i32))?;
            ops::i32_store(vm, 0, l55, 4u32, 0i32)?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l55, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l55, 12u32, 1i32)?;
            l56 = l55;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
            l57 = s_i32_0;
            ops::i32_store(vm, 0, l57, 0u32, ops::i32_add(l57, 16i32))?;
            ops::i32_store(vm, 0, l57, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l57, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l57, 12u32, 1i32)?;
            l58 = l57;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
            l59 = s_i32_0;
            ops::i32_store(vm, 0, l59, 0u32, ops::i32_add(l59, 16i32))?;
            ops::i32_store(vm, 0, l59, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l59, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l59, 12u32, 1i32)?;
            l60 = l59;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 15usize, l42, l45, l46, l47, l49, l50, l52, l54, l56, l58, l60, host)?;
            l61 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l39, 16u32)?;
            l62 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
            l63 = s_i32_0;
            ops::i32_store(vm, 0, l63, 0u32, l61)?;
            ops::i64_store(vm, 0, l63, 8u32, l62)?;
            l64 = l63;
            return Ok(l64);
        } else {
        }
    }
    l65 = l11;
    l66 = 203i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l65, l66, host)?;
    'blk_7: {
        if s_i32_0 != 0 {
            l67 = l0;
            l68 = l4;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 16usize, l67, l68, host)?;
            l69 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l69, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, s_i32_0, host)?;
            'blk_8: {
                if s_i32_0 != 0 {
                    return Err(WasmTrap::Unreachable);
                } else {
                }
            }
            l70 = 2i32;
            l71 = 0i32;
            s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 13usize, host)?;
            l72 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l69, 4u32)?;
            l73 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
            l74 = s_i32_0;
            ops::i32_store(vm, 0, l74, 0u32, ops::i32_add(l74, 16i32))?;
            ops::i32_store(vm, 0, l74, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l74, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l74, 12u32, 1i32)?;
            l75 = l74;
            s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 14usize, host)?;
            l76 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
            l77 = s_i32_0;
            ops::i32_store(vm, 0, l77, 0u32, ops::i32_add(l77, 16i32))?;
            ops::i32_store(vm, 0, l77, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l77, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l77, 12u32, 1i32)?;
            l78 = l77;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
            l79 = s_i32_0;
            ops::i32_store(vm, 0, l79, 0u32, ops::i32_add(l79, 16i32))?;
            ops::i32_store(vm, 0, l79, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l79, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l79, 12u32, 1i32)?;
            l80 = l79;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
            l81 = s_i32_0;
            ops::i32_store(vm, 0, l81, 0u32, ops::i32_add(l81, 16i32))?;
            ops::i32_store(vm, 0, l81, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l81, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l81, 12u32, 1i32)?;
            vm.deduct_1(host)?;
            l82 = l81;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
            l83 = s_i32_0;
            ops::i32_store(vm, 0, l83, 0u32, ops::i32_add(l83, 16i32))?;
            ops::i32_store(vm, 0, l83, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l83, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l83, 12u32, 1i32)?;
            l84 = l83;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
            l85 = s_i32_0;
            ops::i32_store(vm, 0, l85, 0u32, ops::i32_add(l85, 16i32))?;
            ops::i32_store(vm, 0, l85, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l85, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l85, 12u32, 1i32)?;
            l86 = l85;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 15usize, l70, l71, l72, l73, l75, l76, l78, l80, l82, l84, l86, host)?;
            l87 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l69, 8u32)?;
            l88 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
            l89 = s_i32_0;
            ops::i32_store(vm, 0, l89, 0u32, l87)?;
            ops::i64_store(vm, 0, l89, 8u32, l88)?;
            l90 = l89;
            return Ok(l90);
        } else {
        }
    }
    l91 = l11;
    l92 = 260i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l91, l92, host)?;
    'blk_9: {
        if s_i32_0 != 0 {
            l93 = l0;
            l94 = l4;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 17usize, l93, l94, host)?;
            l95 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l95, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, s_i32_0, host)?;
            'blk_10: {
                if s_i32_0 != 0 {
                    return Err(WasmTrap::Unreachable);
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l95, 4u32)?;
            l96 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l96, host)?;
            l97 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l95, 8u32)?;
            l98 = s_i32_0;
            l99 = l98;
            s_i32_0 = ops::i32_load(vm, 0, l99, 0u32)?;
            l100 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l99, 4u32)?;
            l101 = s_i32_0;
            l102 = 0i32;
            'blk_11: {
                'blk_12: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l102, l101) != 0 {
                        break 'blk_11;
                    }
                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l100, ops::i32_mul(l102, 4i32)), 0u32)?;
                    l103 = s_i32_0;
                    'blk_13: {
                        l104 = l103;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 18usize, l104, host)?;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, s_i32_0, host)?;
                        'blk_14: {
                            if s_i32_0 != 0 {
                                return Err(WasmTrap::Unreachable);
                            } else {
                            }
                        }
                    }
                    l102 = ops::i32_add(l102, 1i32);
                    continue 'blk_12;
                    break 'blk_12;
                }
            }
            l105 = l97;
            l106 = 264i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l105, l106, host)?;
            'blk_15: {
                if s_i32_0 != 0 {
                    l107 = 3i32;
                    l108 = 0i32;
                    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 13usize, host)?;
                    l109 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
                    l110 = s_i32_0;
                    ops::i32_store(vm, 0, l110, 0u32, ops::i32_add(l110, 16i32))?;
                    ops::i32_store(vm, 0, l110, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l110, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l110, 12u32, 1i32)?;
                    l111 = l110;
                    l112 = l98;
                    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 14usize, host)?;
                    l113 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
                    l114 = s_i32_0;
                    ops::i32_store(vm, 0, l114, 0u32, ops::i32_add(l114, 16i32))?;
                    ops::i32_store(vm, 0, l114, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l114, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l114, 12u32, 1i32)?;
                    l115 = l114;
                    vm.deduct_1(host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
                    l116 = s_i32_0;
                    ops::i32_store(vm, 0, l116, 0u32, ops::i32_add(l116, 16i32))?;
                    ops::i32_store(vm, 0, l116, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l116, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l116, 12u32, 1i32)?;
                    l117 = l116;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
                    l118 = s_i32_0;
                    ops::i32_store(vm, 0, l118, 0u32, ops::i32_add(l118, 16i32))?;
                    ops::i32_store(vm, 0, l118, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l118, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l118, 12u32, 1i32)?;
                    l119 = l118;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
                    l120 = s_i32_0;
                    ops::i32_store(vm, 0, l120, 0u32, ops::i32_add(l120, 16i32))?;
                    ops::i32_store(vm, 0, l120, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l120, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l120, 12u32, 1i32)?;
                    l121 = l120;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
                    l122 = s_i32_0;
                    ops::i32_store(vm, 0, l122, 0u32, ops::i32_add(l122, 16i32))?;
                    ops::i32_store(vm, 0, l122, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l122, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l122, 12u32, 1i32)?;
                    l123 = l122;
                    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 15usize, l107, l108, l109, l111, l112, l113, l115, l117, l119, l121, l123, host)?;
                    l124 = s_i32_0;
                    s_i64_0 = ops::i64_load(vm, 0, l95, 16u32)?;
                    l125 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
                    l126 = s_i32_0;
                    ops::i32_store(vm, 0, l126, 0u32, l124)?;
                    ops::i64_store(vm, 0, l126, 8u32, l125)?;
                    l127 = l126;
                    return Ok(l127);
                } else {
                }
            }
            l128 = l97;
            l129 = 640i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l128, l129, host)?;
            'blk_16: {
                if s_i32_0 != 0 {
                    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 2usize, l98, host)?;
                    l130 = s_i64_0;
                    l131 = 1i64;
                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 19usize, l130, l131, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_17: {
                if s_i32_0 != 0 {
                    l132 = 4i32;
                    l133 = 0i32;
                    l134 = l98;
                    l135 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l134, l135, host)?;
                    l136 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
                    l137 = s_i32_0;
                    ops::i32_store(vm, 0, l137, 0u32, ops::i32_add(l137, 16i32))?;
                    ops::i32_store(vm, 0, l137, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l137, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l137, 12u32, 1i32)?;
                    l138 = l137;
                    vm.deduct_1(host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
                    l139 = s_i32_0;
                    ops::i32_store(vm, 0, l139, 0u32, ops::i32_add(l139, 16i32))?;
                    ops::i32_store(vm, 0, l139, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l139, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l139, 12u32, 1i32)?;
                    l140 = l139;
                    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 14usize, host)?;
                    l141 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
                    l142 = s_i32_0;
                    ops::i32_store(vm, 0, l142, 0u32, ops::i32_add(l142, 16i32))?;
                    ops::i32_store(vm, 0, l142, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l142, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l142, 12u32, 1i32)?;
                    l143 = l142;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
                    l144 = s_i32_0;
                    ops::i32_store(vm, 0, l144, 0u32, ops::i32_add(l144, 16i32))?;
                    ops::i32_store(vm, 0, l144, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l144, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l144, 12u32, 1i32)?;
                    l145 = l144;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
                    l146 = s_i32_0;
                    ops::i32_store(vm, 0, l146, 0u32, ops::i32_add(l146, 16i32))?;
                    ops::i32_store(vm, 0, l146, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l146, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l146, 12u32, 1i32)?;
                    l147 = l146;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
                    l148 = s_i32_0;
                    ops::i32_store(vm, 0, l148, 0u32, ops::i32_add(l148, 16i32))?;
                    ops::i32_store(vm, 0, l148, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l148, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l148, 12u32, 1i32)?;
                    l149 = l148;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
                    l150 = s_i32_0;
                    ops::i32_store(vm, 0, l150, 0u32, ops::i32_add(l150, 16i32))?;
                    ops::i32_store(vm, 0, l150, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l150, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l150, 12u32, 1i32)?;
                    l151 = l150;
                    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 15usize, l132, l133, l136, l138, l140, l141, l143, l145, l147, l149, l151, host)?;
                    l152 = s_i32_0;
                    s_i64_0 = ops::i64_load(vm, 0, l95, 16u32)?;
                    l153 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
                    l154 = s_i32_0;
                    ops::i32_store(vm, 0, l154, 0u32, l152)?;
                    ops::i64_store(vm, 0, l154, 8u32, l153)?;
                    l155 = l154;
                    return Ok(l155);
                } else {
                }
            }
            return Err(WasmTrap::Unreachable);
        } else {
        }
    }
    l156 = l11;
    l157 = 2238i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l156, l157, host)?;
    'blk_18: {
        if s_i32_0 != 0 {
            l158 = l0;
            l159 = l14;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 20usize, l158, l159, host)?;
            l160 = s_i32_0;
            l161 = 5i32;
            s_i32_0 = ops::i32_load(vm, 0, l160, 0u32)?;
            l162 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 21usize, l162, host)?;
            l163 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
            l164 = s_i32_0;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l164, 0u32, ops::i32_add(l164, 16i32))?;
            ops::i32_store(vm, 0, l164, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l164, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l164, 12u32, 1i32)?;
            l165 = l164;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 9usize, l161, l163, l165, host)?;
            l166 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l160, 8u32)?;
            l167 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
            l168 = s_i32_0;
            ops::i32_store(vm, 0, l168, 0u32, l166)?;
            ops::i64_store(vm, 0, l168, 8u32, l167)?;
            l169 = l168;
            return Ok(l169);
        } else {
        }
    }
    l170 = l11;
    l171 = 2578i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l170, l171, host)?;
    'blk_19: {
        if s_i32_0 != 0 {
            l172 = l0;
            l173 = l14;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 22usize, l172, l173, host)?;
            l174 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l174, 8u32)?;
            l175 = s_i64_0;
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 23usize, 4i64, host)?;
            l176 = s_i32_0;
            vm.deduct_1(host)?;
            l177 = 0i32;
            'blk_20: {
                'blk_21: loop {
                    vm.deduct_1(host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l177, host)?;
                    if ops::i32_eqz(s_i32_0) != 0 {
                        break 'blk_20;
                    }
                    l178 = l0;
                    l179 = l175;
                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l178, l179, host)?;
                    l175 = s_i64_0;
                    l180 = l175;
                    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 2usize, l0, host)?;
                    l181 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 3usize, l180, l181, host)?;
                    'blk_22: {
                        if s_i32_0 != 0 {
                            return Err(WasmTrap::Unreachable);
                        } else {
                        }
                    }
                    l182 = l0;
                    l183 = l175;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l182, l183, host)?;
                    l184 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l184, host)?;
                    l185 = s_i32_0;
                    l186 = 2579i32;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l185, l186, host)?;
                    'blk_23: {
                        if s_i32_0 != 0 {
                            l187 = l175;
                            l188 = 1i64;
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l187, l188, host)?;
                            l175 = s_i64_0;
                            l177 = 1i32;
                        } else {
                            l189 = l0;
                            l190 = l175;
                            vm.enter_call()?;
                            let __call_res = Self::f_f4198b7eedae(vm, dispatch, g_map, c_map, l189, l190, host);
                            vm.exit_call();
                            s_i32_0 = __call_res?;
                            l191 = s_i32_0;
                            l192 = l176;
                            s_i32_0 = ops::i32_load(vm, 0, l191, 0u32)?;
                            l193 = s_i32_0;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 24usize, l192, l193, host)?;
                            s_i64_0 = ops::i64_load(vm, 0, l191, 8u32)?;
                            l175 = s_i64_0;
                        }
                    }
                    continue 'blk_21;
                    break 'blk_21;
                }
            }
            l194 = 6i32;
            l195 = 0i32;
            s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 13usize, host)?;
            l196 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
            l197 = s_i32_0;
            ops::i32_store(vm, 0, l197, 0u32, ops::i32_add(l197, 16i32))?;
            ops::i32_store(vm, 0, l197, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l197, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l197, 12u32, 1i32)?;
            l198 = l197;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
            l199 = s_i32_0;
            ops::i32_store(vm, 0, l199, 0u32, ops::i32_add(l199, 16i32))?;
            ops::i32_store(vm, 0, l199, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l199, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l199, 12u32, 1i32)?;
            l200 = l199;
            s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 14usize, host)?;
            l201 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l174, 0u32)?;
            l202 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 20i32, host)?;
            l203 = s_i32_0;
            ops::i32_store(vm, 0, l203, 0u32, ops::i32_add(l203, 16i32))?;
            ops::i32_store(vm, 0, l203, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l203, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l203, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l203, 16u32, l202)?;
            l204 = l203;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 25usize, l176, host)?;
            l205 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
            l206 = s_i32_0;
            ops::i32_store(vm, 0, l206, 0u32, ops::i32_add(l206, 16i32))?;
            ops::i32_store(vm, 0, l206, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l206, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l206, 12u32, 1i32)?;
            l207 = l206;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
            l208 = s_i32_0;
            ops::i32_store(vm, 0, l208, 0u32, ops::i32_add(l208, 16i32))?;
            ops::i32_store(vm, 0, l208, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l208, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l208, 12u32, 1i32)?;
            l209 = l208;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
            l210 = s_i32_0;
            ops::i32_store(vm, 0, l210, 0u32, ops::i32_add(l210, 16i32))?;
            ops::i32_store(vm, 0, l210, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l210, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l210, 12u32, 1i32)?;
            l211 = l210;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 15usize, l194, l195, l196, l198, l200, l201, l204, l205, l207, l209, l211, host)?;
            l212 = s_i32_0;
            l213 = l175;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
            l214 = s_i32_0;
            ops::i32_store(vm, 0, l214, 0u32, l212)?;
            ops::i64_store(vm, 0, l214, 8u32, l213)?;
            l215 = l214;
            return Ok(l215);
        } else {
        }
    }
    l216 = l11;
    l217 = 2215i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l216, l217, host)?;
    'blk_24: {
        if s_i32_0 != 0 {
            l218 = l0;
            l219 = l14;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 26usize, l218, l219, host)?;
            vm.deduct_1(host)?;
            l220 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l220, 0u32)?;
            l221 = s_i64_0;
            s_i64_0 = ops::i64_load(vm, 0, l220, 8u32)?;
            l222 = s_i64_0;
            l223 = 0i64;
            'blk_25: {
                'blk_26: loop {
                    vm.deduct_1(host)?;
                    l224 = l223;
                    l225 = l221;
                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 27usize, l224, l225, host)?;
                    'blk_27: {
                        if s_i32_0 != 0 {
                            l226 = l0;
                            l227 = l222;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 28usize, l226, l227, host)?;
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    if ops::i32_eqz(s_i32_0) != 0 {
                        break 'blk_25;
                    }
                    l228 = l0;
                    l229 = l222;
                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 29usize, l228, l229, host)?;
                    l222 = s_i64_0;
                    l230 = l223;
                    l231 = 1i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l230, l231, host)?;
                    l223 = s_i64_0;
                    continue 'blk_26;
                    break 'blk_26;
                }
            }
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 23usize, l221, host)?;
            l232 = s_i32_0;
            l233 = 0i64;
            'blk_28: {
                'blk_29: loop {
                    vm.deduct_1(host)?;
                    l234 = l233;
                    l235 = l221;
                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 27usize, l234, l235, host)?;
                    if ops::i32_eqz(s_i32_0) != 0 {
                        break 'blk_28;
                    }
                    l236 = l233;
                    l237 = 0i64;
                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 30usize, l236, l237, host)?;
                    'blk_30: {
                        if s_i32_0 != 0 {
                            l238 = l0;
                            l239 = l222;
                            l240 = 312i32;
                            s_i64_0 = dispatch.call_p_i32_i64_i32_ret_i64(vm, c_map, 31usize, l238, l239, l240, host)?;
                            l222 = s_i64_0;
                        } else {
                        }
                    }
                    l241 = l0;
                    l242 = l222;
                    vm.enter_call()?;
                    let __call_res = Self::f_f4198b7eedae(vm, dispatch, g_map, c_map, l241, l242, host);
                    vm.exit_call();
                    s_i32_0 = __call_res?;
                    l243 = s_i32_0;
                    l244 = l232;
                    s_i32_0 = ops::i32_load(vm, 0, l243, 0u32)?;
                    l245 = s_i32_0;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 24usize, l244, l245, host)?;
                    s_i64_0 = ops::i64_load(vm, 0, l243, 8u32)?;
                    l222 = s_i64_0;
                    l246 = l233;
                    l247 = 1i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l246, l247, host)?;
                    l233 = s_i64_0;
                    continue 'blk_29;
                    break 'blk_29;
                }
            }
            l248 = l0;
            l249 = l222;
            l250 = 2216i32;
            s_i64_0 = dispatch.call_p_i32_i64_i32_ret_i64(vm, c_map, 31usize, l248, l249, l250, host)?;
            l222 = s_i64_0;
            l251 = 7i32;
            l252 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 25usize, l232, host)?;
            l253 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 9usize, l251, l252, l253, host)?;
            l254 = s_i32_0;
            l255 = l222;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
            l256 = s_i32_0;
            ops::i32_store(vm, 0, l256, 0u32, l254)?;
            ops::i64_store(vm, 0, l256, 8u32, l255)?;
            l257 = l256;
            return Ok(l257);
        } else {
        }
    }
    l258 = l11;
    l259 = 2547i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l258, l259, host)?;
    vm.deduct_1(host)?;
    'blk_31: {
        if s_i32_0 != 0 {
            l260 = l0;
            l261 = l14;
            vm.enter_call()?;
            let __call_res = Self::f_f4198b7eedae(vm, dispatch, g_map, c_map, l260, l261, host);
            vm.exit_call();
            s_i32_0 = __call_res?;
            l262 = s_i32_0;
            l263 = l0;
            s_i64_0 = ops::i64_load(vm, 0, l262, 8u32)?;
            l264 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 26usize, l263, l264, host)?;
            l265 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l265, 0u32)?;
            l266 = s_i64_0;
            l267 = 4294967295i64;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 30usize, l266, l267, host)?;
            'blk_32: {
                if s_i32_0 != 0 {
                    return Err(WasmTrap::Unreachable);
                } else {
                }
            }
            l268 = 8i32;
            s_i64_0 = ops::i64_load(vm, 0, l265, 0u32)?;
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 32usize, s_i64_0, host)?;
            l269 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l262, 0u32)?;
            l270 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 20i32, host)?;
            l271 = s_i32_0;
            ops::i32_store(vm, 0, l271, 0u32, ops::i32_add(l271, 16i32))?;
            ops::i32_store(vm, 0, l271, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l271, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l271, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l271, 16u32, l270)?;
            l272 = l271;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 9usize, l268, l269, l272, host)?;
            l273 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l265, 8u32)?;
            l274 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
            l275 = s_i32_0;
            ops::i32_store(vm, 0, l275, 0u32, l273)?;
            ops::i64_store(vm, 0, l275, 8u32, l274)?;
            l276 = l275;
            return Ok(l276);
        } else {
        }
    }
    l277 = l11;
    l278 = 2548i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l277, l278, host)?;
    'blk_33: {
        if s_i32_0 != 0 {
            l279 = l0;
            l280 = l14;
            vm.enter_call()?;
            let __call_res = Self::f_f4198b7eedae(vm, dispatch, g_map, c_map, l279, l280, host);
            vm.exit_call();
            s_i32_0 = __call_res?;
            l281 = s_i32_0;
            l282 = l0;
            s_i64_0 = ops::i64_load(vm, 0, l281, 8u32)?;
            l283 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 26usize, l282, l283, host)?;
            l284 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l284, 0u32)?;
            l285 = s_i64_0;
            l286 = 4294967295i64;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 30usize, l285, l286, host)?;
            'blk_34: {
                if s_i32_0 != 0 {
                    return Err(WasmTrap::Unreachable);
                } else {
                }
            }
            l287 = l0;
            s_i64_0 = ops::i64_load(vm, 0, l284, 8u32)?;
            l288 = s_i64_0;
            vm.enter_call()?;
            let __call_res = Self::f_f4198b7eedae(vm, dispatch, g_map, c_map, l287, l288, host);
            vm.exit_call();
            s_i32_0 = __call_res?;
            l289 = s_i32_0;
            l290 = 9i32;
            s_i64_0 = ops::i64_load(vm, 0, l284, 0u32)?;
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 32usize, s_i64_0, host)?;
            l291 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l281, 0u32)?;
            l292 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l289, 0u32)?;
            l293 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 24i32, host)?;
            l294 = s_i32_0;
            ops::i32_store(vm, 0, l294, 0u32, ops::i32_add(l294, 16i32))?;
            ops::i32_store(vm, 0, l294, 4u32, 2i32)?;
            ops::i32_store(vm, 0, l294, 8u32, 2i32)?;
            ops::i32_store(vm, 0, l294, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l294, 16u32, l292)?;
            ops::i32_store(vm, 0, l294, 20u32, l293)?;
            l295 = l294;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 9usize, l290, l291, l295, host)?;
            l296 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l289, 8u32)?;
            l297 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
            l298 = s_i32_0;
            ops::i32_store(vm, 0, l298, 0u32, l296)?;
            ops::i64_store(vm, 0, l298, 8u32, l297)?;
            l299 = l298;
            return Ok(l299);
        } else {
        }
    }
    l300 = l11;
    l301 = 2580i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l300, l301, host)?;
    'blk_35: {
        if s_i32_0 != 0 {
            l302 = l0;
            l303 = l14;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 22usize, l302, l303, host)?;
            l304 = s_i32_0;
            l305 = l0;
            s_i64_0 = ops::i64_load(vm, 0, l304, 8u32)?;
            l306 = s_i64_0;
            vm.enter_call()?;
            let __call_res = Self::f_f4198b7eedae(vm, dispatch, g_map, c_map, l305, l306, host);
            vm.exit_call();
            s_i32_0 = __call_res?;
            l307 = s_i32_0;
            l308 = 10i32;
            l309 = 0i32;
            s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 13usize, host)?;
            l310 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
            l311 = s_i32_0;
            ops::i32_store(vm, 0, l311, 0u32, ops::i32_add(l311, 16i32))?;
            ops::i32_store(vm, 0, l311, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l311, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l311, 12u32, 1i32)?;
            l312 = l311;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
            l313 = s_i32_0;
            ops::i32_store(vm, 0, l313, 0u32, ops::i32_add(l313, 16i32))?;
            ops::i32_store(vm, 0, l313, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l313, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l313, 12u32, 1i32)?;
            l314 = l313;
            s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 14usize, host)?;
            l315 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l304, 0u32)?;
            l316 = s_i32_0;
            vm.deduct_1(host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 20i32, host)?;
            l317 = s_i32_0;
            ops::i32_store(vm, 0, l317, 0u32, ops::i32_add(l317, 16i32))?;
            ops::i32_store(vm, 0, l317, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l317, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l317, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l317, 16u32, l316)?;
            l318 = l317;
            s_i32_0 = ops::i32_load(vm, 0, l307, 0u32)?;
            l319 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 20i32, host)?;
            l320 = s_i32_0;
            ops::i32_store(vm, 0, l320, 0u32, ops::i32_add(l320, 16i32))?;
            ops::i32_store(vm, 0, l320, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l320, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l320, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l320, 16u32, l319)?;
            l321 = l320;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
            l322 = s_i32_0;
            ops::i32_store(vm, 0, l322, 0u32, ops::i32_add(l322, 16i32))?;
            ops::i32_store(vm, 0, l322, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l322, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l322, 12u32, 1i32)?;
            l323 = l322;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
            l324 = s_i32_0;
            ops::i32_store(vm, 0, l324, 0u32, ops::i32_add(l324, 16i32))?;
            ops::i32_store(vm, 0, l324, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l324, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l324, 12u32, 1i32)?;
            l325 = l324;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
            l326 = s_i32_0;
            ops::i32_store(vm, 0, l326, 0u32, ops::i32_add(l326, 16i32))?;
            ops::i32_store(vm, 0, l326, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l326, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l326, 12u32, 1i32)?;
            l327 = l326;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 15usize, l308, l309, l310, l312, l314, l315, l318, l321, l323, l325, l327, host)?;
            l328 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l307, 8u32)?;
            l329 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
            l330 = s_i32_0;
            ops::i32_store(vm, 0, l330, 0u32, l328)?;
            ops::i64_store(vm, 0, l330, 8u32, l329)?;
            l331 = l330;
            return Ok(l331);
        } else {
        }
    }
    l332 = l11;
    l333 = 2202i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l332, l333, host)?;
    'blk_36: {
        if s_i32_0 != 0 {
            l335 = l0;
            l336 = l14;
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l335, l336, host)?;
            l334 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
            l338 = s_i32_0;
            ops::i32_store(vm, 0, l338, 0u32, ops::i32_add(l338, 16i32))?;
            ops::i32_store(vm, 0, l338, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l338, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l338, 12u32, 1i32)?;
            l337 = l338;
            l339 = l334;
            s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 2usize, l0, host)?;
            l340 = s_i64_0;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 27usize, l339, l340, host)?;
            'blk_37: {
                if s_i32_0 != 0 {
                    l341 = l0;
                    l342 = l334;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l341, l342, host)?;
                    l343 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l343, host)?;
                    l344 = s_i32_0;
                    l345 = 316i32;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l344, l345, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_38: {
                if s_i32_0 != 0 {
                    l346 = l334;
                    l347 = 1i64;
                    vm.deduct_1(host)?;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l346, l347, host)?;
                    l334 = s_i64_0;
                } else {
                    l348 = l0;
                    l349 = l334;
                    vm.deduct_1(host)?;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 22usize, l348, l349, host)?;
                    l350 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l350, 0u32)?;
                    l351 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 20i32, host)?;
                    l352 = s_i32_0;
                    ops::i32_store(vm, 0, l352, 0u32, ops::i32_add(l352, 16i32))?;
                    ops::i32_store(vm, 0, l352, 4u32, 1i32)?;
                    ops::i32_store(vm, 0, l352, 8u32, 1i32)?;
                    ops::i32_store(vm, 0, l352, 12u32, 1i32)?;
                    ops::i32_store(vm, 0, l352, 16u32, l351)?;
                    l337 = l352;
                    s_i64_0 = ops::i64_load(vm, 0, l350, 8u32)?;
                    l334 = s_i64_0;
                }
            }
            l353 = l0;
            l354 = l334;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 33usize, l353, l354, host)?;
            l355 = s_i32_0;
            l356 = 11i32;
            l357 = 0i32;
            s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 13usize, host)?;
            l358 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
            l359 = s_i32_0;
            ops::i32_store(vm, 0, l359, 0u32, ops::i32_add(l359, 16i32))?;
            ops::i32_store(vm, 0, l359, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l359, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l359, 12u32, 1i32)?;
            l360 = l359;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
            l361 = s_i32_0;
            ops::i32_store(vm, 0, l361, 0u32, ops::i32_add(l361, 16i32))?;
            ops::i32_store(vm, 0, l361, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l361, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l361, 12u32, 1i32)?;
            l362 = l361;
            s_i32_0 = ops::i32_load(vm, 0, l355, 0u32)?;
            l363 = s_i32_0;
            l364 = l337;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
            l365 = s_i32_0;
            ops::i32_store(vm, 0, l365, 0u32, ops::i32_add(l365, 16i32))?;
            ops::i32_store(vm, 0, l365, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l365, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l365, 12u32, 1i32)?;
            l366 = l365;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
            l367 = s_i32_0;
            ops::i32_store(vm, 0, l367, 0u32, ops::i32_add(l367, 16i32))?;
            ops::i32_store(vm, 0, l367, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l367, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l367, 12u32, 1i32)?;
            l368 = l367;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
            l369 = s_i32_0;
            ops::i32_store(vm, 0, l369, 0u32, ops::i32_add(l369, 16i32))?;
            ops::i32_store(vm, 0, l369, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l369, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l369, 12u32, 1i32)?;
            l370 = l369;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
            l371 = s_i32_0;
            ops::i32_store(vm, 0, l371, 0u32, ops::i32_add(l371, 16i32))?;
            ops::i32_store(vm, 0, l371, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l371, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l371, 12u32, 1i32)?;
            l372 = l371;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 15usize, l356, l357, l358, l360, l362, l363, l364, l366, l368, l370, l372, host)?;
            l373 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l355, 8u32)?;
            l374 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
            l375 = s_i32_0;
            ops::i32_store(vm, 0, l375, 0u32, l373)?;
            ops::i64_store(vm, 0, l375, 8u32, l374)?;
            l376 = l375;
            return Ok(l376);
        } else {
        }
    }
    l377 = l11;
    l378 = 2198i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l377, l378, host)?;
    'blk_39: {
        if s_i32_0 != 0 {
            l379 = l0;
            l380 = l14;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 22usize, l379, l380, host)?;
            l381 = s_i32_0;
            l382 = l0;
            s_i64_0 = ops::i64_load(vm, 0, l381, 8u32)?;
            l383 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 20usize, l382, l383, host)?;
            l384 = s_i32_0;
            l386 = l0;
            s_i64_0 = ops::i64_load(vm, 0, l384, 8u32)?;
            l387 = s_i64_0;
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l386, l387, host)?;
            l385 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
            l389 = s_i32_0;
            ops::i32_store(vm, 0, l389, 0u32, ops::i32_add(l389, 16i32))?;
            ops::i32_store(vm, 0, l389, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l389, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l389, 12u32, 1i32)?;
            l388 = l389;
            l390 = l385;
            s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 2usize, l0, host)?;
            l391 = s_i64_0;
            vm.deduct_1(host)?;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 27usize, l390, l391, host)?;
            'blk_40: {
                if s_i32_0 != 0 {
                    l392 = l0;
                    l393 = l385;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l392, l393, host)?;
                    l394 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l394, host)?;
                    l395 = s_i32_0;
                    l396 = 316i32;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l395, l396, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_41: {
                if s_i32_0 != 0 {
                    l397 = l385;
                    l398 = 1i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l397, l398, host)?;
                    l385 = s_i64_0;
                } else {
                    l399 = l0;
                    l400 = l385;
                    vm.enter_call()?;
                    let __call_res = Self::f_f4198b7eedae(vm, dispatch, g_map, c_map, l399, l400, host);
                    vm.exit_call();
                    s_i32_0 = __call_res?;
                    l401 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l401, 0u32)?;
                    l402 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 20i32, host)?;
                    l403 = s_i32_0;
                    ops::i32_store(vm, 0, l403, 0u32, ops::i32_add(l403, 16i32))?;
                    ops::i32_store(vm, 0, l403, 4u32, 1i32)?;
                    ops::i32_store(vm, 0, l403, 8u32, 1i32)?;
                    ops::i32_store(vm, 0, l403, 12u32, 1i32)?;
                    ops::i32_store(vm, 0, l403, 16u32, l402)?;
                    l388 = l403;
                    s_i64_0 = ops::i64_load(vm, 0, l401, 8u32)?;
                    l385 = s_i64_0;
                }
            }
            l404 = 12i32;
            l405 = 0i32;
            s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 13usize, host)?;
            l406 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l384, 0u32)?;
            l407 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
            l408 = s_i32_0;
            ops::i32_store(vm, 0, l408, 0u32, ops::i32_add(l408, 16i32))?;
            ops::i32_store(vm, 0, l408, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l408, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l408, 12u32, 1i32)?;
            l409 = l408;
            s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 14usize, host)?;
            l410 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l381, 0u32)?;
            l411 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 20i32, host)?;
            l412 = s_i32_0;
            ops::i32_store(vm, 0, l412, 0u32, ops::i32_add(l412, 16i32))?;
            ops::i32_store(vm, 0, l412, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l412, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l412, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l412, 16u32, l411)?;
            l413 = l412;
            l414 = l388;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
            l415 = s_i32_0;
            ops::i32_store(vm, 0, l415, 0u32, ops::i32_add(l415, 16i32))?;
            ops::i32_store(vm, 0, l415, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l415, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l415, 12u32, 1i32)?;
            l416 = l415;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
            l417 = s_i32_0;
            ops::i32_store(vm, 0, l417, 0u32, ops::i32_add(l417, 16i32))?;
            ops::i32_store(vm, 0, l417, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l417, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l417, 12u32, 1i32)?;
            l418 = l417;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
            l419 = s_i32_0;
            ops::i32_store(vm, 0, l419, 0u32, ops::i32_add(l419, 16i32))?;
            ops::i32_store(vm, 0, l419, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l419, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l419, 12u32, 1i32)?;
            l420 = l419;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 15usize, l404, l405, l406, l407, l409, l410, l413, l414, l416, l418, l420, host)?;
            l421 = s_i32_0;
            l422 = l385;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
            l423 = s_i32_0;
            ops::i32_store(vm, 0, l423, 0u32, l421)?;
            ops::i64_store(vm, 0, l423, 8u32, l422)?;
            l424 = l423;
            return Ok(l424);
        } else {
        }
    }
    l425 = l11;
    l426 = 2199i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l425, l426, host)?;
    'blk_42: {
        if s_i32_0 != 0 {
            l427 = l0;
            l428 = l14;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 34usize, l427, l428, host)?;
            l429 = s_i32_0;
            l430 = l0;
            s_i64_0 = ops::i64_load(vm, 0, l429, 8u32)?;
            l431 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 22usize, l430, l431, host)?;
            l432 = s_i32_0;
            l433 = l0;
            s_i64_0 = ops::i64_load(vm, 0, l432, 8u32)?;
            l434 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 20usize, l433, l434, host)?;
            l435 = s_i32_0;
            l436 = l0;
            s_i64_0 = ops::i64_load(vm, 0, l435, 8u32)?;
            l437 = s_i64_0;
            vm.enter_call()?;
            let __call_res = Self::f_f4198b7eedae(vm, dispatch, g_map, c_map, l436, l437, host);
            vm.exit_call();
            s_i32_0 = __call_res?;
            l438 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l429, 0u32)?;
            l439 = s_i32_0;
            l440 = 13i32;
            s_i32_0 = ops::i32_load8_u(vm, 0, l439, 0u32)?;
            vm.deduct_1(host)?;
            'blk_43: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            l441 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l439, 4u32)?;
            l442 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l435, 0u32)?;
            l443 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
            l444 = s_i32_0;
            ops::i32_store(vm, 0, l444, 0u32, ops::i32_add(l444, 16i32))?;
            ops::i32_store(vm, 0, l444, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l444, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l444, 12u32, 1i32)?;
            l445 = l444;
            s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 14usize, host)?;
            l446 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l432, 0u32)?;
            l447 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 20i32, host)?;
            l448 = s_i32_0;
            ops::i32_store(vm, 0, l448, 0u32, ops::i32_add(l448, 16i32))?;
            ops::i32_store(vm, 0, l448, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l448, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l448, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l448, 16u32, l447)?;
            l449 = l448;
            s_i32_0 = ops::i32_load(vm, 0, l438, 0u32)?;
            l450 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 20i32, host)?;
            l451 = s_i32_0;
            ops::i32_store(vm, 0, l451, 0u32, ops::i32_add(l451, 16i32))?;
            ops::i32_store(vm, 0, l451, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l451, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l451, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l451, 16u32, l450)?;
            l452 = l451;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
            l453 = s_i32_0;
            ops::i32_store(vm, 0, l453, 0u32, ops::i32_add(l453, 16i32))?;
            ops::i32_store(vm, 0, l453, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l453, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l453, 12u32, 1i32)?;
            l454 = l453;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
            l455 = s_i32_0;
            ops::i32_store(vm, 0, l455, 0u32, ops::i32_add(l455, 16i32))?;
            ops::i32_store(vm, 0, l455, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l455, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l455, 12u32, 1i32)?;
            l456 = l455;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
            l457 = s_i32_0;
            ops::i32_store(vm, 0, l457, 0u32, ops::i32_add(l457, 16i32))?;
            ops::i32_store(vm, 0, l457, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l457, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l457, 12u32, 1i32)?;
            l458 = l457;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 15usize, l440, l441, l442, l443, l445, l446, l449, l452, l454, l456, l458, host)?;
            l459 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l438, 8u32)?;
            l460 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
            l461 = s_i32_0;
            ops::i32_store(vm, 0, l461, 0u32, l459)?;
            ops::i64_store(vm, 0, l461, 8u32, l460)?;
            l462 = l461;
            return Ok(l462);
        } else {
        }
    }
    l463 = l11;
    l464 = 2201i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l463, l464, host)?;
    'blk_44: {
        if s_i32_0 != 0 {
            l466 = l0;
            l467 = l14;
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l466, l467, host)?;
            l465 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
            l469 = s_i32_0;
            ops::i32_store(vm, 0, l469, 0u32, ops::i32_add(l469, 16i32))?;
            ops::i32_store(vm, 0, l469, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l469, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l469, 12u32, 1i32)?;
            l468 = l469;
            l470 = l465;
            s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 2usize, l0, host)?;
            l471 = s_i64_0;
            vm.deduct_1(host)?;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 27usize, l470, l471, host)?;
            'blk_45: {
                if s_i32_0 != 0 {
                    l472 = l0;
                    l473 = l465;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l472, l473, host)?;
                    l474 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l474, host)?;
                    l475 = s_i32_0;
                    l476 = 316i32;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l475, l476, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_46: {
                if s_i32_0 != 0 {
                    l477 = l465;
                    l478 = 1i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l477, l478, host)?;
                    l465 = s_i64_0;
                } else {
                    l479 = l0;
                    l480 = l465;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 22usize, l479, l480, host)?;
                    l481 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l481, 0u32)?;
                    l482 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 20i32, host)?;
                    l483 = s_i32_0;
                    ops::i32_store(vm, 0, l483, 0u32, ops::i32_add(l483, 16i32))?;
                    ops::i32_store(vm, 0, l483, 4u32, 1i32)?;
                    ops::i32_store(vm, 0, l483, 8u32, 1i32)?;
                    ops::i32_store(vm, 0, l483, 12u32, 1i32)?;
                    ops::i32_store(vm, 0, l483, 16u32, l482)?;
                    l468 = l483;
                    s_i64_0 = ops::i64_load(vm, 0, l481, 8u32)?;
                    l465 = s_i64_0;
                }
            }
            l484 = l0;
            l485 = l465;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 20usize, l484, l485, host)?;
            l486 = s_i32_0;
            l487 = l0;
            s_i64_0 = ops::i64_load(vm, 0, l486, 8u32)?;
            l488 = s_i64_0;
            vm.enter_call()?;
            let __call_res = Self::f_f4198b7eedae(vm, dispatch, g_map, c_map, l487, l488, host);
            vm.exit_call();
            s_i32_0 = __call_res?;
            l489 = s_i32_0;
            l490 = 14i32;
            l491 = 0i32;
            s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 13usize, host)?;
            l492 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l486, 0u32)?;
            l493 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
            l494 = s_i32_0;
            ops::i32_store(vm, 0, l494, 0u32, ops::i32_add(l494, 16i32))?;
            ops::i32_store(vm, 0, l494, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l494, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l494, 12u32, 1i32)?;
            l495 = l494;
            s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 14usize, host)?;
            l496 = s_i32_0;
            l497 = l468;
            s_i32_0 = ops::i32_load(vm, 0, l489, 0u32)?;
            l498 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 20i32, host)?;
            l499 = s_i32_0;
            ops::i32_store(vm, 0, l499, 0u32, ops::i32_add(l499, 16i32))?;
            ops::i32_store(vm, 0, l499, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l499, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l499, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l499, 16u32, l498)?;
            l500 = l499;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
            l501 = s_i32_0;
            ops::i32_store(vm, 0, l501, 0u32, ops::i32_add(l501, 16i32))?;
            ops::i32_store(vm, 0, l501, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l501, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l501, 12u32, 1i32)?;
            l502 = l501;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
            l503 = s_i32_0;
            ops::i32_store(vm, 0, l503, 0u32, ops::i32_add(l503, 16i32))?;
            ops::i32_store(vm, 0, l503, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l503, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l503, 12u32, 1i32)?;
            l504 = l503;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
            l505 = s_i32_0;
            ops::i32_store(vm, 0, l505, 0u32, ops::i32_add(l505, 16i32))?;
            ops::i32_store(vm, 0, l505, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l505, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l505, 12u32, 1i32)?;
            l506 = l505;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 15usize, l490, l491, l492, l493, l495, l496, l497, l500, l502, l504, l506, host)?;
            l507 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l489, 8u32)?;
            l508 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
            l509 = s_i32_0;
            ops::i32_store(vm, 0, l509, 0u32, l507)?;
            ops::i64_store(vm, 0, l509, 8u32, l508)?;
            l510 = l509;
            return Ok(l510);
        } else {
        }
    }
    l511 = l11;
    l512 = 2203i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l511, l512, host)?;
    'blk_47: {
        if s_i32_0 != 0 {
            l513 = l0;
            l514 = l4;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 35usize, l513, l514, host)?;
            l515 = s_i32_0;
            l516 = 15i32;
            l517 = 0i32;
            s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 13usize, host)?;
            l518 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
            l519 = s_i32_0;
            ops::i32_store(vm, 0, l519, 0u32, ops::i32_add(l519, 16i32))?;
            ops::i32_store(vm, 0, l519, 4u32, 0i32)?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l519, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l519, 12u32, 1i32)?;
            l520 = l519;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
            l521 = s_i32_0;
            ops::i32_store(vm, 0, l521, 0u32, ops::i32_add(l521, 16i32))?;
            ops::i32_store(vm, 0, l521, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l521, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l521, 12u32, 1i32)?;
            l522 = l521;
            s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 14usize, host)?;
            l523 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
            l524 = s_i32_0;
            ops::i32_store(vm, 0, l524, 0u32, ops::i32_add(l524, 16i32))?;
            ops::i32_store(vm, 0, l524, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l524, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l524, 12u32, 1i32)?;
            l525 = l524;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
            l526 = s_i32_0;
            ops::i32_store(vm, 0, l526, 0u32, ops::i32_add(l526, 16i32))?;
            ops::i32_store(vm, 0, l526, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l526, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l526, 12u32, 1i32)?;
            l527 = l526;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
            l528 = s_i32_0;
            ops::i32_store(vm, 0, l528, 0u32, ops::i32_add(l528, 16i32))?;
            ops::i32_store(vm, 0, l528, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l528, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l528, 12u32, 1i32)?;
            l529 = l528;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
            l530 = s_i32_0;
            ops::i32_store(vm, 0, l530, 0u32, ops::i32_add(l530, 16i32))?;
            ops::i32_store(vm, 0, l530, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l530, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l530, 12u32, 1i32)?;
            l531 = l530;
            s_i32_0 = ops::i32_load(vm, 0, l515, 0u32)?;
            l532 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 20i32, host)?;
            l533 = s_i32_0;
            ops::i32_store(vm, 0, l533, 0u32, ops::i32_add(l533, 16i32))?;
            ops::i32_store(vm, 0, l533, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l533, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l533, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l533, 16u32, l532)?;
            l534 = l533;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 15usize, l516, l517, l518, l520, l522, l523, l525, l527, l529, l531, l534, host)?;
            l535 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l515, 8u32)?;
            l536 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
            l537 = s_i32_0;
            ops::i32_store(vm, 0, l537, 0u32, l535)?;
            ops::i64_store(vm, 0, l537, 8u32, l536)?;
            l538 = l537;
            return Ok(l538);
        } else {
        }
    }
    l539 = l11;
    l540 = 2211i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l539, l540, host)?;
    'blk_48: {
        if s_i32_0 != 0 {
            l541 = l0;
            l542 = l14;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 33usize, l541, l542, host)?;
            l543 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l543, 8u32)?;
            l544 = s_i64_0;
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 23usize, 4i64, host)?;
            l545 = s_i32_0;
            l546 = 0i32;
            'blk_49: {
                'blk_50: loop {
                    vm.deduct_1(host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l546, host)?;
                    if ops::i32_eqz(s_i32_0) != 0 {
                        break 'blk_49;
                    }
                    l547 = l0;
                    l548 = l544;
                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l547, l548, host)?;
                    l544 = s_i64_0;
                    l549 = l544;
                    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 2usize, l0, host)?;
                    l550 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 3usize, l549, l550, host)?;
                    'blk_51: {
                        if s_i32_0 != 0 {
                            return Err(WasmTrap::Unreachable);
                        } else {
                        }
                    }
                    l551 = l0;
                    l552 = l544;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l551, l552, host)?;
                    l553 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l553, host)?;
                    l554 = s_i32_0;
                    l555 = 2212i32;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l554, l555, host)?;
                    'blk_52: {
                        if s_i32_0 != 0 {
                            l556 = l544;
                            l557 = 1i64;
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l556, l557, host)?;
                            l544 = s_i64_0;
                            l546 = 1i32;
                        } else {
                            l558 = l0;
                            l559 = l544;
                            vm.enter_call()?;
                            let __call_res = Self::f_f4198b7eedae(vm, dispatch, g_map, c_map, l558, l559, host);
                            vm.exit_call();
                            s_i32_0 = __call_res?;
                            l560 = s_i32_0;
                            l561 = l545;
                            s_i32_0 = ops::i32_load(vm, 0, l560, 0u32)?;
                            l562 = s_i32_0;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 24usize, l561, l562, host)?;
                            s_i64_0 = ops::i64_load(vm, 0, l560, 8u32)?;
                            l544 = s_i64_0;
                        }
                    }
                    continue 'blk_50;
                    break 'blk_50;
                }
            }
            vm.deduct_1(host)?;
            l563 = 16i32;
            l564 = 0i32;
            s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 13usize, host)?;
            l565 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
            l566 = s_i32_0;
            ops::i32_store(vm, 0, l566, 0u32, ops::i32_add(l566, 16i32))?;
            ops::i32_store(vm, 0, l566, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l566, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l566, 12u32, 1i32)?;
            l567 = l566;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
            l568 = s_i32_0;
            ops::i32_store(vm, 0, l568, 0u32, ops::i32_add(l568, 16i32))?;
            ops::i32_store(vm, 0, l568, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l568, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l568, 12u32, 1i32)?;
            l569 = l568;
            s_i32_0 = ops::i32_load(vm, 0, l543, 0u32)?;
            l570 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
            l571 = s_i32_0;
            ops::i32_store(vm, 0, l571, 0u32, ops::i32_add(l571, 16i32))?;
            ops::i32_store(vm, 0, l571, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l571, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l571, 12u32, 1i32)?;
            l572 = l571;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 25usize, l545, host)?;
            l573 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
            l574 = s_i32_0;
            ops::i32_store(vm, 0, l574, 0u32, ops::i32_add(l574, 16i32))?;
            ops::i32_store(vm, 0, l574, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l574, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l574, 12u32, 1i32)?;
            l575 = l574;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
            l576 = s_i32_0;
            ops::i32_store(vm, 0, l576, 0u32, ops::i32_add(l576, 16i32))?;
            ops::i32_store(vm, 0, l576, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l576, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l576, 12u32, 1i32)?;
            l577 = l576;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
            l578 = s_i32_0;
            ops::i32_store(vm, 0, l578, 0u32, ops::i32_add(l578, 16i32))?;
            ops::i32_store(vm, 0, l578, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l578, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l578, 12u32, 1i32)?;
            l579 = l578;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 15usize, l563, l564, l565, l567, l569, l570, l572, l573, l575, l577, l579, host)?;
            l580 = s_i32_0;
            l581 = l544;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
            l582 = s_i32_0;
            ops::i32_store(vm, 0, l582, 0u32, l580)?;
            ops::i64_store(vm, 0, l582, 8u32, l581)?;
            l583 = l582;
            return Ok(l583);
        } else {
        }
    }
    l584 = l11;
    l585 = 2213i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l584, l585, host)?;
    'blk_53: {
        if s_i32_0 != 0 {
            l586 = l14;
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 23usize, 8i64, host)?;
            l587 = s_i32_0;
            l588 = 0i32;
            'blk_54: {
                'blk_55: loop {
                    vm.deduct_1(host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l588, host)?;
                    if ops::i32_eqz(s_i32_0) != 0 {
                        break 'blk_54;
                    }
                    l589 = l0;
                    l590 = l586;
                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l589, l590, host)?;
                    l586 = s_i64_0;
                    l591 = l586;
                    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 2usize, l0, host)?;
                    l592 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 3usize, l591, l592, host)?;
                    'blk_56: {
                        if s_i32_0 != 0 {
                            return Err(WasmTrap::Unreachable);
                        } else {
                        }
                    }
                    l593 = l0;
                    l594 = l586;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l593, l594, host)?;
                    l595 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l595, host)?;
                    l596 = s_i32_0;
                    l597 = 2214i32;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l596, l597, host)?;
                    'blk_57: {
                        if s_i32_0 != 0 {
                            l598 = l586;
                            l599 = 1i64;
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l598, l599, host)?;
                            l586 = s_i64_0;
                            l588 = 1i32;
                        } else {
                            l600 = l0;
                            l601 = l586;
                            vm.enter_call()?;
                            let __call_res = Self::f_f4198b7eedae(vm, dispatch, g_map, c_map, l600, l601, host);
                            vm.exit_call();
                            s_i32_0 = __call_res?;
                            l602 = s_i32_0;
                            l603 = l587;
                            s_i32_0 = ops::i32_load(vm, 0, l602, 0u32)?;
                            l604 = s_i32_0;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 24usize, l603, l604, host)?;
                            s_i64_0 = ops::i64_load(vm, 0, l602, 8u32)?;
                            l586 = s_i64_0;
                        }
                    }
                    continue 'blk_55;
                    break 'blk_55;
                }
            }
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 25usize, l587, host)?;
            vm.deduct_1(host)?;
            l605 = s_i32_0;
            s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 2usize, l605, host)?;
            l606 = s_i64_0;
            l607 = 0i64;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 19usize, l606, l607, host)?;
            'blk_58: {
                if s_i32_0 != 0 {
                    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 36usize, host)?;
                    l608 = s_i32_0;
                    l609 = l586;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
                    l610 = s_i32_0;
                    ops::i32_store(vm, 0, l610, 0u32, l608)?;
                    ops::i64_store(vm, 0, l610, 8u32, l609)?;
                    l611 = l610;
                    return Ok(l611);
                } else {
                    l612 = 17i32;
                    l613 = 0i32;
                    l614 = l605;
                    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 9usize, l612, l613, l614, host)?;
                    l615 = s_i32_0;
                    l616 = l586;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
                    l617 = s_i32_0;
                    ops::i32_store(vm, 0, l617, 0u32, l615)?;
                    ops::i64_store(vm, 0, l617, 8u32, l616)?;
                    l618 = l617;
                    return Ok(l618);
                }
            }
            return Err(WasmTrap::Unreachable);
        } else {
        }
    }
    l619 = l11;
    l620 = 2448i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l619, l620, host)?;
    'blk_59: {
        if s_i32_0 != 0 {
            l621 = l0;
            vm.deduct_1(host)?;
            l622 = l14;
            vm.enter_call()?;
            let __call_res = Self::f_f4198b7eedae(vm, dispatch, g_map, c_map, l621, l622, host);
            vm.exit_call();
            s_i32_0 = __call_res?;
            l623 = s_i32_0;
            l624 = l0;
            s_i64_0 = ops::i64_load(vm, 0, l623, 8u32)?;
            l625 = s_i64_0;
            vm.enter_call()?;
            let __call_res = Self::f_f4198b7eedae(vm, dispatch, g_map, c_map, l624, l625, host);
            vm.exit_call();
            s_i32_0 = __call_res?;
            l626 = s_i32_0;
            l627 = l0;
            s_i64_0 = ops::i64_load(vm, 0, l626, 8u32)?;
            l628 = s_i64_0;
            vm.enter_call()?;
            let __call_res = Self::f_f4198b7eedae(vm, dispatch, g_map, c_map, l627, l628, host);
            vm.exit_call();
            s_i32_0 = __call_res?;
            l629 = s_i32_0;
            l630 = 18i32;
            l631 = 0i32;
            s_i32_0 = ops::i32_load(vm, 0, l623, 0u32)?;
            l632 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l626, 0u32)?;
            l633 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l629, 0u32)?;
            l634 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 28i32, host)?;
            l635 = s_i32_0;
            ops::i32_store(vm, 0, l635, 0u32, ops::i32_add(l635, 16i32))?;
            ops::i32_store(vm, 0, l635, 4u32, 3i32)?;
            ops::i32_store(vm, 0, l635, 8u32, 3i32)?;
            ops::i32_store(vm, 0, l635, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l635, 16u32, l632)?;
            ops::i32_store(vm, 0, l635, 20u32, l633)?;
            ops::i32_store(vm, 0, l635, 24u32, l634)?;
            l636 = l635;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 9usize, l630, l631, l636, host)?;
            l637 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l629, 8u32)?;
            l638 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
            l639 = s_i32_0;
            ops::i32_store(vm, 0, l639, 0u32, l637)?;
            ops::i64_store(vm, 0, l639, 8u32, l638)?;
            l640 = l639;
            return Ok(l640);
        } else {
        }
    }
    l641 = l11;
    vm.deduct_1(host)?;
    l642 = 2449i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l641, l642, host)?;
    'blk_60: {
        if s_i32_0 != 0 {
            l643 = l0;
            l644 = l14;
            vm.enter_call()?;
            let __call_res = Self::f_f4198b7eedae(vm, dispatch, g_map, c_map, l643, l644, host);
            vm.exit_call();
            s_i32_0 = __call_res?;
            l645 = s_i32_0;
            l646 = l0;
            s_i64_0 = ops::i64_load(vm, 0, l645, 8u32)?;
            l647 = s_i64_0;
            vm.enter_call()?;
            let __call_res = Self::f_f4198b7eedae(vm, dispatch, g_map, c_map, l646, l647, host);
            vm.exit_call();
            s_i32_0 = __call_res?;
            l648 = s_i32_0;
            l649 = 19i32;
            l650 = 0i32;
            s_i32_0 = ops::i32_load(vm, 0, l645, 0u32)?;
            l651 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l648, 0u32)?;
            l652 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 24i32, host)?;
            l653 = s_i32_0;
            ops::i32_store(vm, 0, l653, 0u32, ops::i32_add(l653, 16i32))?;
            ops::i32_store(vm, 0, l653, 4u32, 2i32)?;
            ops::i32_store(vm, 0, l653, 8u32, 2i32)?;
            ops::i32_store(vm, 0, l653, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l653, 16u32, l651)?;
            ops::i32_store(vm, 0, l653, 20u32, l652)?;
            l654 = l653;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 9usize, l649, l650, l654, host)?;
            l655 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l648, 8u32)?;
            l656 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
            l657 = s_i32_0;
            ops::i32_store(vm, 0, l657, 0u32, l655)?;
            ops::i64_store(vm, 0, l657, 8u32, l656)?;
            l658 = l657;
            return Ok(l658);
        } else {
        }
    }
    l659 = l11;
    l660 = 2450i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l659, l660, host)?;
    'blk_61: {
        if s_i32_0 != 0 {
            l661 = l0;
            l662 = l14;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 22usize, l661, l662, host)?;
            l663 = s_i32_0;
            l664 = l0;
            s_i64_0 = ops::i64_load(vm, 0, l663, 8u32)?;
            l665 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 20usize, l664, l665, host)?;
            l666 = s_i32_0;
            l667 = l0;
            s_i64_0 = ops::i64_load(vm, 0, l666, 8u32)?;
            l668 = s_i64_0;
            vm.enter_call()?;
            let __call_res = Self::f_f4198b7eedae(vm, dispatch, g_map, c_map, l667, l668, host);
            vm.exit_call();
            s_i32_0 = __call_res?;
            l669 = s_i32_0;
            l670 = l0;
            s_i64_0 = ops::i64_load(vm, 0, l669, 8u32)?;
            l671 = s_i64_0;
            vm.enter_call()?;
            let __call_res = Self::f_f4198b7eedae(vm, dispatch, g_map, c_map, l670, l671, host);
            vm.exit_call();
            s_i32_0 = __call_res?;
            l672 = s_i32_0;
            l673 = 20i32;
            l674 = 0i32;
            s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 13usize, host)?;
            l675 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l666, 0u32)?;
            l676 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
            l677 = s_i32_0;
            ops::i32_store(vm, 0, l677, 0u32, ops::i32_add(l677, 16i32))?;
            ops::i32_store(vm, 0, l677, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l677, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l677, 12u32, 1i32)?;
            l678 = l677;
            s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 14usize, host)?;
            l679 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l663, 0u32)?;
            l680 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 20i32, host)?;
            l681 = s_i32_0;
            ops::i32_store(vm, 0, l681, 0u32, ops::i32_add(l681, 16i32))?;
            ops::i32_store(vm, 0, l681, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l681, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l681, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l681, 16u32, l680)?;
            l682 = l681;
            s_i32_0 = ops::i32_load(vm, 0, l669, 0u32)?;
            l683 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l672, 0u32)?;
            l684 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 24i32, host)?;
            l685 = s_i32_0;
            ops::i32_store(vm, 0, l685, 0u32, ops::i32_add(l685, 16i32))?;
            ops::i32_store(vm, 0, l685, 4u32, 2i32)?;
            ops::i32_store(vm, 0, l685, 8u32, 2i32)?;
            ops::i32_store(vm, 0, l685, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l685, 16u32, l683)?;
            ops::i32_store(vm, 0, l685, 20u32, l684)?;
            l686 = l685;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
            l687 = s_i32_0;
            ops::i32_store(vm, 0, l687, 0u32, ops::i32_add(l687, 16i32))?;
            ops::i32_store(vm, 0, l687, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l687, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l687, 12u32, 1i32)?;
            l688 = l687;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
            l689 = s_i32_0;
            ops::i32_store(vm, 0, l689, 0u32, ops::i32_add(l689, 16i32))?;
            ops::i32_store(vm, 0, l689, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l689, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l689, 12u32, 1i32)?;
            l690 = l689;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
            l691 = s_i32_0;
            ops::i32_store(vm, 0, l691, 0u32, ops::i32_add(l691, 16i32))?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l691, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l691, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l691, 12u32, 1i32)?;
            l692 = l691;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 15usize, l673, l674, l675, l676, l678, l679, l682, l686, l688, l690, l692, host)?;
            l693 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l672, 8u32)?;
            l694 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
            l695 = s_i32_0;
            ops::i32_store(vm, 0, l695, 0u32, l693)?;
            ops::i64_store(vm, 0, l695, 8u32, l694)?;
            l696 = l695;
            return Ok(l696);
        } else {
        }
    }
    l697 = l11;
    l698 = 2451i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l697, l698, host)?;
    'blk_62: {
        if s_i32_0 != 0 {
            l699 = 21i32;
            l700 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
            l701 = s_i32_0;
            ops::i32_store(vm, 0, l701, 0u32, ops::i32_add(l701, 16i32))?;
            ops::i32_store(vm, 0, l701, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l701, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l701, 12u32, 1i32)?;
            l702 = l701;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 9usize, l699, l700, l702, host)?;
            l703 = s_i32_0;
            l704 = l14;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
            l705 = s_i32_0;
            ops::i32_store(vm, 0, l705, 0u32, l703)?;
            ops::i64_store(vm, 0, l705, 8u32, l704)?;
            l706 = l705;
            return Ok(l706);
        } else {
        }
    }
    l707 = l11;
    l708 = 2452i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l707, l708, host)?;
    'blk_63: {
        if s_i32_0 != 0 {
            l709 = 22i32;
            l710 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
            l711 = s_i32_0;
            ops::i32_store(vm, 0, l711, 0u32, ops::i32_add(l711, 16i32))?;
            ops::i32_store(vm, 0, l711, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l711, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l711, 12u32, 1i32)?;
            l712 = l711;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 9usize, l709, l710, l712, host)?;
            l713 = s_i32_0;
            l714 = l14;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
            l715 = s_i32_0;
            ops::i32_store(vm, 0, l715, 0u32, l713)?;
            ops::i64_store(vm, 0, l715, 8u32, l714)?;
            l716 = l715;
            return Ok(l716);
        } else {
        }
    }
    l717 = l11;
    l718 = 2453i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l717, l718, host)?;
    'blk_64: {
        if s_i32_0 != 0 {
            l720 = l0;
            l721 = l14;
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l720, l721, host)?;
            l719 = s_i64_0;
            l722 = l719;
            s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 2usize, l0, host)?;
            l723 = s_i64_0;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 27usize, l722, l723, host)?;
            'blk_65: {
                if s_i32_0 != 0 {
                    l724 = l0;
                    l725 = l719;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l724, l725, host)?;
                    l726 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l726, host)?;
                    l727 = s_i32_0;
                    l728 = 316i32;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l727, l728, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_66: {
                if s_i32_0 != 0 {
                    l729 = 23i32;
                    l730 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
                    l731 = s_i32_0;
                    ops::i32_store(vm, 0, l731, 0u32, ops::i32_add(l731, 16i32))?;
                    ops::i32_store(vm, 0, l731, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l731, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l731, 12u32, 1i32)?;
                    l732 = l731;
                    vm.deduct_1(host)?;
                    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 9usize, l729, l730, l732, host)?;
                    l733 = s_i32_0;
                    l734 = l719;
                    l735 = 1i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l734, l735, host)?;
                    l736 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
                    l737 = s_i32_0;
                    ops::i32_store(vm, 0, l737, 0u32, l733)?;
                    ops::i64_store(vm, 0, l737, 8u32, l736)?;
                    l738 = l737;
                    return Ok(l738);
                } else {
                    l739 = l0;
                    l740 = l719;
                    vm.enter_call()?;
                    let __call_res = Self::f_f4198b7eedae(vm, dispatch, g_map, c_map, l739, l740, host);
                    vm.exit_call();
                    s_i32_0 = __call_res?;
                    l741 = s_i32_0;
                    l742 = 23i32;
                    l743 = 0i32;
                    s_i32_0 = ops::i32_load(vm, 0, l741, 0u32)?;
                    l744 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 20i32, host)?;
                    l745 = s_i32_0;
                    ops::i32_store(vm, 0, l745, 0u32, ops::i32_add(l745, 16i32))?;
                    vm.deduct_1(host)?;
                    ops::i32_store(vm, 0, l745, 4u32, 1i32)?;
                    ops::i32_store(vm, 0, l745, 8u32, 1i32)?;
                    ops::i32_store(vm, 0, l745, 12u32, 1i32)?;
                    ops::i32_store(vm, 0, l745, 16u32, l744)?;
                    l746 = l745;
                    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 9usize, l742, l743, l746, host)?;
                    l747 = s_i32_0;
                    s_i64_0 = ops::i64_load(vm, 0, l741, 8u32)?;
                    l748 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
                    l749 = s_i32_0;
                    ops::i32_store(vm, 0, l749, 0u32, l747)?;
                    ops::i64_store(vm, 0, l749, 8u32, l748)?;
                    l750 = l749;
                    return Ok(l750);
                }
            }
            return Err(WasmTrap::Unreachable);
        } else {
        }
    }
    l751 = l11;
    l752 = 2455i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l751, l752, host)?;
    'blk_67: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 36usize, host)?;
            l753 = s_i32_0;
            l754 = l14;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
            l755 = s_i32_0;
            ops::i32_store(vm, 0, l755, 0u32, l753)?;
            ops::i64_store(vm, 0, l755, 8u32, l754)?;
            l756 = l755;
            return Ok(l756);
        } else {
        }
    }
    l757 = l11;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 37usize, l757, host)?;
    'blk_68: {
        if s_i32_0 != 0 {
            l758 = l0;
            l759 = l14;
            vm.enter_call()?;
            let __call_res = Self::f_f4198b7eedae(vm, dispatch, g_map, c_map, l758, l759, host);
            vm.exit_call();
            s_i32_0 = __call_res?;
            l760 = s_i32_0;
            l761 = 25i32;
            l762 = l11;
            s_i32_0 = ops::i32_load(vm, 0, l760, 0u32)?;
            l763 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 20i32, host)?;
            l764 = s_i32_0;
            ops::i32_store(vm, 0, l764, 0u32, ops::i32_add(l764, 16i32))?;
            ops::i32_store(vm, 0, l764, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l764, 8u32, 1i32)?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l764, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l764, 16u32, l763)?;
            l765 = l764;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 9usize, l761, l762, l765, host)?;
            l766 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l760, 8u32)?;
            l767 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
            l768 = s_i32_0;
            ops::i32_store(vm, 0, l768, 0u32, l766)?;
            ops::i64_store(vm, 0, l768, 8u32, l767)?;
            l769 = l768;
            return Ok(l769);
        } else {
        }
    }
    l770 = l11;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 38usize, l770, host)?;
    'blk_69: {
        if s_i32_0 != 0 {
            l771 = l0;
            l772 = l14;
            vm.enter_call()?;
            let __call_res = Self::f_f4198b7eedae(vm, dispatch, g_map, c_map, l771, l772, host);
            vm.exit_call();
            s_i32_0 = __call_res?;
            l773 = s_i32_0;
            l774 = l0;
            s_i64_0 = ops::i64_load(vm, 0, l773, 8u32)?;
            l775 = s_i64_0;
            vm.enter_call()?;
            let __call_res = Self::f_f4198b7eedae(vm, dispatch, g_map, c_map, l774, l775, host);
            vm.exit_call();
            s_i32_0 = __call_res?;
            l776 = s_i32_0;
            l777 = 26i32;
            l778 = l11;
            s_i32_0 = ops::i32_load(vm, 0, l773, 0u32)?;
            l779 = s_i32_0;
            vm.deduct_1(host)?;
            s_i32_0 = ops::i32_load(vm, 0, l776, 0u32)?;
            l780 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 24i32, host)?;
            l781 = s_i32_0;
            ops::i32_store(vm, 0, l781, 0u32, ops::i32_add(l781, 16i32))?;
            ops::i32_store(vm, 0, l781, 4u32, 2i32)?;
            ops::i32_store(vm, 0, l781, 8u32, 2i32)?;
            ops::i32_store(vm, 0, l781, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l781, 16u32, l779)?;
            ops::i32_store(vm, 0, l781, 20u32, l780)?;
            l782 = l781;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 9usize, l777, l778, l782, host)?;
            l783 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l776, 8u32)?;
            l784 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
            l785 = s_i32_0;
            ops::i32_store(vm, 0, l785, 0u32, l783)?;
            ops::i64_store(vm, 0, l785, 8u32, l784)?;
            l786 = l785;
            return Ok(l786);
        } else {
        }
    }
    l787 = l11;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 39usize, l787, host)?;
    'blk_70: {
        if s_i32_0 != 0 {
            l788 = l0;
            l789 = l14;
            vm.enter_call()?;
            let __call_res = Self::f_f4198b7eedae(vm, dispatch, g_map, c_map, l788, l789, host);
            vm.exit_call();
            s_i32_0 = __call_res?;
            l790 = s_i32_0;
            l791 = l0;
            s_i64_0 = ops::i64_load(vm, 0, l790, 8u32)?;
            l792 = s_i64_0;
            vm.enter_call()?;
            let __call_res = Self::f_f4198b7eedae(vm, dispatch, g_map, c_map, l791, l792, host);
            vm.exit_call();
            s_i32_0 = __call_res?;
            l793 = s_i32_0;
            l794 = l0;
            vm.deduct_1(host)?;
            s_i64_0 = ops::i64_load(vm, 0, l793, 8u32)?;
            l795 = s_i64_0;
            vm.enter_call()?;
            let __call_res = Self::f_f4198b7eedae(vm, dispatch, g_map, c_map, l794, l795, host);
            vm.exit_call();
            s_i32_0 = __call_res?;
            l796 = s_i32_0;
            l797 = 27i32;
            l798 = l11;
            s_i32_0 = ops::i32_load(vm, 0, l790, 0u32)?;
            l799 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l793, 0u32)?;
            l800 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l796, 0u32)?;
            l801 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 28i32, host)?;
            l802 = s_i32_0;
            ops::i32_store(vm, 0, l802, 0u32, ops::i32_add(l802, 16i32))?;
            ops::i32_store(vm, 0, l802, 4u32, 3i32)?;
            ops::i32_store(vm, 0, l802, 8u32, 3i32)?;
            ops::i32_store(vm, 0, l802, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l802, 16u32, l799)?;
            ops::i32_store(vm, 0, l802, 20u32, l800)?;
            ops::i32_store(vm, 0, l802, 24u32, l801)?;
            l803 = l802;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 9usize, l797, l798, l803, host)?;
            l804 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l796, 8u32)?;
            l805 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
            l806 = s_i32_0;
            ops::i32_store(vm, 0, l806, 0u32, l804)?;
            ops::i64_store(vm, 0, l806, 8u32, l805)?;
            l807 = l806;
            return Ok(l807);
        } else {
        }
    }
    l808 = l11;
    l809 = 2562i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l808, l809, host)?;
    'blk_71: {
        if s_i32_0 != 0 {
            l810 = l0;
            l811 = l14;
            vm.enter_call()?;
            let __call_res = Self::f_f4198b7eedae(vm, dispatch, g_map, c_map, l810, l811, host);
            vm.exit_call();
            s_i32_0 = __call_res?;
            l812 = s_i32_0;
            l813 = l0;
            vm.deduct_1(host)?;
            s_i64_0 = ops::i64_load(vm, 0, l812, 8u32)?;
            l814 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 22usize, l813, l814, host)?;
            l815 = s_i32_0;
            l816 = 28i32;
            l817 = 0i32;
            s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 13usize, host)?;
            l818 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
            l819 = s_i32_0;
            ops::i32_store(vm, 0, l819, 0u32, ops::i32_add(l819, 16i32))?;
            ops::i32_store(vm, 0, l819, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l819, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l819, 12u32, 1i32)?;
            l820 = l819;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
            l821 = s_i32_0;
            ops::i32_store(vm, 0, l821, 0u32, ops::i32_add(l821, 16i32))?;
            ops::i32_store(vm, 0, l821, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l821, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l821, 12u32, 1i32)?;
            l822 = l821;
            s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 14usize, host)?;
            l823 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l815, 0u32)?;
            l824 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 20i32, host)?;
            l825 = s_i32_0;
            ops::i32_store(vm, 0, l825, 0u32, ops::i32_add(l825, 16i32))?;
            ops::i32_store(vm, 0, l825, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l825, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l825, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l825, 16u32, l824)?;
            l826 = l825;
            s_i32_0 = ops::i32_load(vm, 0, l812, 0u32)?;
            l827 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 20i32, host)?;
            l828 = s_i32_0;
            ops::i32_store(vm, 0, l828, 0u32, ops::i32_add(l828, 16i32))?;
            ops::i32_store(vm, 0, l828, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l828, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l828, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l828, 16u32, l827)?;
            l829 = l828;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
            l830 = s_i32_0;
            ops::i32_store(vm, 0, l830, 0u32, ops::i32_add(l830, 16i32))?;
            ops::i32_store(vm, 0, l830, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l830, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l830, 12u32, 1i32)?;
            l831 = l830;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
            l832 = s_i32_0;
            ops::i32_store(vm, 0, l832, 0u32, ops::i32_add(l832, 16i32))?;
            ops::i32_store(vm, 0, l832, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l832, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l832, 12u32, 1i32)?;
            l833 = l832;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
            l834 = s_i32_0;
            ops::i32_store(vm, 0, l834, 0u32, ops::i32_add(l834, 16i32))?;
            ops::i32_store(vm, 0, l834, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l834, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l834, 12u32, 1i32)?;
            l835 = l834;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 15usize, l816, l817, l818, l820, l822, l823, l826, l829, l831, l833, l835, host)?;
            l836 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l815, 8u32)?;
            l837 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
            l838 = s_i32_0;
            ops::i32_store(vm, 0, l838, 0u32, l836)?;
            ops::i64_store(vm, 0, l838, 8u32, l837)?;
            l839 = l838;
            return Ok(l839);
        } else {
        }
    }
    l840 = l11;
    l841 = 2227i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l840, l841, host)?;
    'blk_72: {
        if s_i32_0 != 0 {
            l842 = l0;
            vm.deduct_1(host)?;
            l843 = l14;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 33usize, l842, l843, host)?;
            l844 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l844, 8u32)?;
            l845 = s_i64_0;
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 23usize, 4i64, host)?;
            l846 = s_i32_0;
            l847 = 0i32;
            'blk_73: {
                'blk_74: loop {
                    vm.deduct_1(host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l847, host)?;
                    if ops::i32_eqz(s_i32_0) != 0 {
                        break 'blk_73;
                    }
                    l848 = l0;
                    l849 = l845;
                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l848, l849, host)?;
                    l845 = s_i64_0;
                    l850 = l845;
                    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 2usize, l0, host)?;
                    l851 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 3usize, l850, l851, host)?;
                    'blk_75: {
                        if s_i32_0 != 0 {
                            return Err(WasmTrap::Unreachable);
                        } else {
                        }
                    }
                    l852 = l0;
                    l853 = l845;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l852, l853, host)?;
                    l854 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l854, host)?;
                    l855 = s_i32_0;
                    l856 = 2228i32;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l855, l856, host)?;
                    'blk_76: {
                        if s_i32_0 != 0 {
                            l857 = l845;
                            l858 = 1i64;
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l857, l858, host)?;
                            l845 = s_i64_0;
                            l847 = 1i32;
                        } else {
                            l859 = l0;
                            l860 = l845;
                            l861 = 2229i32;
                            s_i64_0 = dispatch.call_p_i32_i64_i32_ret_i64(vm, c_map, 31usize, l859, l860, l861, host)?;
                            l845 = s_i64_0;
                            l862 = l0;
                            l863 = l845;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 20usize, l862, l863, host)?;
                            l864 = s_i32_0;
                            l865 = l0;
                            s_i64_0 = ops::i64_load(vm, 0, l864, 8u32)?;
                            l866 = s_i64_0;
                            vm.enter_call()?;
                            let __call_res = Self::f_f4198b7eedae(vm, dispatch, g_map, c_map, l865, l866, host);
                            vm.exit_call();
                            s_i32_0 = __call_res?;
                            l867 = s_i32_0;
                            l868 = l846;
                            s_i32_0 = ops::i32_load(vm, 0, l864, 0u32)?;
                            l869 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l867, 0u32)?;
                            l870 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 8i32, host)?;
                            l871 = s_i32_0;
                            ops::i32_store(vm, 0, l871, 0u32, l869)?;
                            ops::i32_store(vm, 0, l871, 4u32, l870)?;
                            l872 = l871;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 24usize, l868, l872, host)?;
                            s_i64_0 = ops::i64_load(vm, 0, l867, 8u32)?;
                            l845 = s_i64_0;
                        }
                    }
                    continue 'blk_74;
                    break 'blk_74;
                }
            }
            s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 40usize, l846, host)?;
            l873 = s_i64_0;
            l874 = 0i64;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 19usize, l873, l874, host)?;
            'blk_77: {
                if s_i32_0 != 0 {
                    return Err(WasmTrap::Unreachable);
                } else {
                }
            }
            l875 = 29i32;
            l876 = 0i32;
            s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 13usize, host)?;
            l877 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
            l878 = s_i32_0;
            ops::i32_store(vm, 0, l878, 0u32, ops::i32_add(l878, 16i32))?;
            ops::i32_store(vm, 0, l878, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l878, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l878, 12u32, 1i32)?;
            l879 = l878;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
            l880 = s_i32_0;
            ops::i32_store(vm, 0, l880, 0u32, ops::i32_add(l880, 16i32))?;
            ops::i32_store(vm, 0, l880, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l880, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l880, 12u32, 1i32)?;
            l881 = l880;
            s_i32_0 = ops::i32_load(vm, 0, l844, 0u32)?;
            l882 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
            l883 = s_i32_0;
            ops::i32_store(vm, 0, l883, 0u32, ops::i32_add(l883, 16i32))?;
            ops::i32_store(vm, 0, l883, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l883, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l883, 12u32, 1i32)?;
            l884 = l883;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
            l885 = s_i32_0;
            ops::i32_store(vm, 0, l885, 0u32, ops::i32_add(l885, 16i32))?;
            ops::i32_store(vm, 0, l885, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l885, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l885, 12u32, 1i32)?;
            l886 = l885;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 25usize, l846, host)?;
            l887 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
            l888 = s_i32_0;
            ops::i32_store(vm, 0, l888, 0u32, ops::i32_add(l888, 16i32))?;
            ops::i32_store(vm, 0, l888, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l888, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l888, 12u32, 1i32)?;
            l889 = l888;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
            l890 = s_i32_0;
            ops::i32_store(vm, 0, l890, 0u32, ops::i32_add(l890, 16i32))?;
            ops::i32_store(vm, 0, l890, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l890, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l890, 12u32, 1i32)?;
            l891 = l890;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 15usize, l875, l876, l877, l879, l881, l882, l884, l886, l887, l889, l891, host)?;
            l892 = s_i32_0;
            l893 = l845;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
            l894 = s_i32_0;
            ops::i32_store(vm, 0, l894, 0u32, l892)?;
            ops::i64_store(vm, 0, l894, 8u32, l893)?;
            l895 = l894;
            return Ok(l895);
        } else {
        }
    }
    l896 = l11;
    vm.deduct_1(host)?;
    l897 = 2549i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l896, l897, host)?;
    'blk_78: {
        if s_i32_0 != 0 {
            l898 = l0;
            l899 = l14;
            vm.enter_call()?;
            let __call_res = Self::f_f4198b7eedae(vm, dispatch, g_map, c_map, l898, l899, host);
            vm.exit_call();
            s_i32_0 = __call_res?;
            l900 = s_i32_0;
            l901 = l0;
            s_i64_0 = ops::i64_load(vm, 0, l900, 8u32)?;
            l902 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 20usize, l901, l902, host)?;
            l903 = s_i32_0;
            l904 = 30i32;
            l905 = 0i32;
            s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 13usize, host)?;
            l906 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l903, 0u32)?;
            l907 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
            l908 = s_i32_0;
            ops::i32_store(vm, 0, l908, 0u32, ops::i32_add(l908, 16i32))?;
            ops::i32_store(vm, 0, l908, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l908, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l908, 12u32, 1i32)?;
            l909 = l908;
            s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 14usize, host)?;
            l910 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
            l911 = s_i32_0;
            ops::i32_store(vm, 0, l911, 0u32, ops::i32_add(l911, 16i32))?;
            ops::i32_store(vm, 0, l911, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l911, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l911, 12u32, 1i32)?;
            l912 = l911;
            s_i32_0 = ops::i32_load(vm, 0, l900, 0u32)?;
            l913 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 20i32, host)?;
            l914 = s_i32_0;
            ops::i32_store(vm, 0, l914, 0u32, ops::i32_add(l914, 16i32))?;
            ops::i32_store(vm, 0, l914, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l914, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l914, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l914, 16u32, l913)?;
            l915 = l914;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
            l916 = s_i32_0;
            ops::i32_store(vm, 0, l916, 0u32, ops::i32_add(l916, 16i32))?;
            ops::i32_store(vm, 0, l916, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l916, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l916, 12u32, 1i32)?;
            l917 = l916;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
            l918 = s_i32_0;
            ops::i32_store(vm, 0, l918, 0u32, ops::i32_add(l918, 16i32))?;
            ops::i32_store(vm, 0, l918, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l918, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l918, 12u32, 1i32)?;
            l919 = l918;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
            l920 = s_i32_0;
            ops::i32_store(vm, 0, l920, 0u32, ops::i32_add(l920, 16i32))?;
            ops::i32_store(vm, 0, l920, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l920, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l920, 12u32, 1i32)?;
            l921 = l920;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 15usize, l904, l905, l906, l907, l909, l910, l912, l915, l917, l919, l921, host)?;
            l922 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l903, 8u32)?;
            l923 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
            l924 = s_i32_0;
            ops::i32_store(vm, 0, l924, 0u32, l922)?;
            ops::i64_store(vm, 0, l924, 8u32, l923)?;
            l925 = l924;
            return Ok(l925);
        } else {
        }
    }
    l926 = l11;
    l927 = 2550i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l926, l927, host)?;
    'blk_79: {
        if s_i32_0 != 0 {
            l928 = l0;
            l929 = l14;
            vm.enter_call()?;
            let __call_res = Self::f_f4198b7eedae(vm, dispatch, g_map, c_map, l928, l929, host);
            vm.exit_call();
            s_i32_0 = __call_res?;
            l930 = s_i32_0;
            l931 = l0;
            s_i64_0 = ops::i64_load(vm, 0, l930, 8u32)?;
            l932 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 20usize, l931, l932, host)?;
            l933 = s_i32_0;
            l934 = l0;
            s_i64_0 = ops::i64_load(vm, 0, l933, 8u32)?;
            l935 = s_i64_0;
            vm.enter_call()?;
            let __call_res = Self::f_f4198b7eedae(vm, dispatch, g_map, c_map, l934, l935, host);
            vm.exit_call();
            s_i32_0 = __call_res?;
            l936 = s_i32_0;
            l937 = 31i32;
            l938 = 0i32;
            s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 13usize, host)?;
            l939 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l933, 0u32)?;
            l940 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
            l941 = s_i32_0;
            ops::i32_store(vm, 0, l941, 0u32, ops::i32_add(l941, 16i32))?;
            ops::i32_store(vm, 0, l941, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l941, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l941, 12u32, 1i32)?;
            l942 = l941;
            s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 14usize, host)?;
            l943 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
            l944 = s_i32_0;
            ops::i32_store(vm, 0, l944, 0u32, ops::i32_add(l944, 16i32))?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l944, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l944, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l944, 12u32, 1i32)?;
            l945 = l944;
            s_i32_0 = ops::i32_load(vm, 0, l930, 0u32)?;
            l946 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l936, 0u32)?;
            l947 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 24i32, host)?;
            l948 = s_i32_0;
            ops::i32_store(vm, 0, l948, 0u32, ops::i32_add(l948, 16i32))?;
            ops::i32_store(vm, 0, l948, 4u32, 2i32)?;
            ops::i32_store(vm, 0, l948, 8u32, 2i32)?;
            ops::i32_store(vm, 0, l948, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l948, 16u32, l946)?;
            ops::i32_store(vm, 0, l948, 20u32, l947)?;
            l949 = l948;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
            l950 = s_i32_0;
            ops::i32_store(vm, 0, l950, 0u32, ops::i32_add(l950, 16i32))?;
            ops::i32_store(vm, 0, l950, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l950, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l950, 12u32, 1i32)?;
            l951 = l950;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
            l952 = s_i32_0;
            ops::i32_store(vm, 0, l952, 0u32, ops::i32_add(l952, 16i32))?;
            ops::i32_store(vm, 0, l952, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l952, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l952, 12u32, 1i32)?;
            l953 = l952;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
            l954 = s_i32_0;
            ops::i32_store(vm, 0, l954, 0u32, ops::i32_add(l954, 16i32))?;
            ops::i32_store(vm, 0, l954, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l954, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l954, 12u32, 1i32)?;
            l955 = l954;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 15usize, l937, l938, l939, l940, l942, l943, l945, l949, l951, l953, l955, host)?;
            l956 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l936, 8u32)?;
            l957 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
            l958 = s_i32_0;
            ops::i32_store(vm, 0, l958, 0u32, l956)?;
            ops::i64_store(vm, 0, l958, 8u32, l957)?;
            l959 = l958;
            return Ok(l959);
        } else {
        }
    }
    l960 = l11;
    l961 = 2233i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l960, l961, host)?;
    'blk_80: {
        if s_i32_0 != 0 {
            l962 = l0;
            l963 = l14;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 33usize, l962, l963, host)?;
            l964 = s_i32_0;
            l965 = l0;
            s_i64_0 = ops::i64_load(vm, 0, l964, 8u32)?;
            l966 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 20usize, l965, l966, host)?;
            l967 = s_i32_0;
            l969 = l0;
            s_i64_0 = ops::i64_load(vm, 0, l967, 8u32)?;
            l970 = s_i64_0;
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l969, l970, host)?;
            l968 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
            l972 = s_i32_0;
            ops::i32_store(vm, 0, l972, 0u32, ops::i32_add(l972, 16i32))?;
            ops::i32_store(vm, 0, l972, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l972, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l972, 12u32, 1i32)?;
            l971 = l972;
            l973 = l968;
            s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 2usize, l0, host)?;
            l974 = s_i64_0;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 27usize, l973, l974, host)?;
            'blk_81: {
                if s_i32_0 != 0 {
                    l975 = l0;
                    l976 = l968;
                    vm.deduct_1(host)?;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l975, l976, host)?;
                    l977 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l977, host)?;
                    l978 = s_i32_0;
                    l979 = 316i32;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l978, l979, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_82: {
                if s_i32_0 != 0 {
                    l980 = l968;
                    vm.deduct_1(host)?;
                    l981 = 1i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l980, l981, host)?;
                    l968 = s_i64_0;
                } else {
                    l982 = l0;
                    vm.deduct_1(host)?;
                    l983 = l968;
                    vm.enter_call()?;
                    let __call_res = Self::f_f4198b7eedae(vm, dispatch, g_map, c_map, l982, l983, host);
                    vm.exit_call();
                    s_i32_0 = __call_res?;
                    l984 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l984, 0u32)?;
                    l985 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 20i32, host)?;
                    l986 = s_i32_0;
                    ops::i32_store(vm, 0, l986, 0u32, ops::i32_add(l986, 16i32))?;
                    ops::i32_store(vm, 0, l986, 4u32, 1i32)?;
                    ops::i32_store(vm, 0, l986, 8u32, 1i32)?;
                    ops::i32_store(vm, 0, l986, 12u32, 1i32)?;
                    ops::i32_store(vm, 0, l986, 16u32, l985)?;
                    l971 = l986;
                    s_i64_0 = ops::i64_load(vm, 0, l984, 8u32)?;
                    l968 = s_i64_0;
                }
            }
            l987 = 32i32;
            l988 = 0i32;
            s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 13usize, host)?;
            l989 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l967, 0u32)?;
            l990 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
            l991 = s_i32_0;
            ops::i32_store(vm, 0, l991, 0u32, ops::i32_add(l991, 16i32))?;
            ops::i32_store(vm, 0, l991, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l991, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l991, 12u32, 1i32)?;
            l992 = l991;
            s_i32_0 = ops::i32_load(vm, 0, l964, 0u32)?;
            l993 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
            l994 = s_i32_0;
            ops::i32_store(vm, 0, l994, 0u32, ops::i32_add(l994, 16i32))?;
            ops::i32_store(vm, 0, l994, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l994, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l994, 12u32, 1i32)?;
            l995 = l994;
            l996 = l971;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
            l997 = s_i32_0;
            ops::i32_store(vm, 0, l997, 0u32, ops::i32_add(l997, 16i32))?;
            ops::i32_store(vm, 0, l997, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l997, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l997, 12u32, 1i32)?;
            l998 = l997;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
            l999 = s_i32_0;
            ops::i32_store(vm, 0, l999, 0u32, ops::i32_add(l999, 16i32))?;
            ops::i32_store(vm, 0, l999, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l999, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l999, 12u32, 1i32)?;
            l1000 = l999;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
            l1001 = s_i32_0;
            ops::i32_store(vm, 0, l1001, 0u32, ops::i32_add(l1001, 16i32))?;
            ops::i32_store(vm, 0, l1001, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l1001, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l1001, 12u32, 1i32)?;
            l1002 = l1001;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 15usize, l987, l988, l989, l990, l992, l993, l995, l996, l998, l1000, l1002, host)?;
            l1003 = s_i32_0;
            l1004 = l968;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
            l1005 = s_i32_0;
            ops::i32_store(vm, 0, l1005, 0u32, l1003)?;
            ops::i64_store(vm, 0, l1005, 8u32, l1004)?;
            l1006 = l1005;
            return Ok(l1006);
        } else {
        }
    }
    l1007 = l11;
    l1008 = 2234i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l1007, l1008, host)?;
    'blk_83: {
        if s_i32_0 != 0 {
            l1009 = l0;
            l1010 = l14;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 22usize, l1009, l1010, host)?;
            l1011 = s_i32_0;
            l1012 = 33i32;
            l1013 = 0i32;
            s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 13usize, host)?;
            l1014 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
            l1015 = s_i32_0;
            ops::i32_store(vm, 0, l1015, 0u32, ops::i32_add(l1015, 16i32))?;
            ops::i32_store(vm, 0, l1015, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l1015, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l1015, 12u32, 1i32)?;
            l1016 = l1015;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
            l1017 = s_i32_0;
            ops::i32_store(vm, 0, l1017, 0u32, ops::i32_add(l1017, 16i32))?;
            ops::i32_store(vm, 0, l1017, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l1017, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l1017, 12u32, 1i32)?;
            vm.deduct_1(host)?;
            l1018 = l1017;
            s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 14usize, host)?;
            l1019 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l1011, 0u32)?;
            l1020 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 20i32, host)?;
            l1021 = s_i32_0;
            ops::i32_store(vm, 0, l1021, 0u32, ops::i32_add(l1021, 16i32))?;
            ops::i32_store(vm, 0, l1021, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l1021, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l1021, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l1021, 16u32, l1020)?;
            l1022 = l1021;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
            l1023 = s_i32_0;
            ops::i32_store(vm, 0, l1023, 0u32, ops::i32_add(l1023, 16i32))?;
            ops::i32_store(vm, 0, l1023, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l1023, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l1023, 12u32, 1i32)?;
            l1024 = l1023;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
            l1025 = s_i32_0;
            ops::i32_store(vm, 0, l1025, 0u32, ops::i32_add(l1025, 16i32))?;
            ops::i32_store(vm, 0, l1025, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l1025, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l1025, 12u32, 1i32)?;
            l1026 = l1025;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
            l1027 = s_i32_0;
            ops::i32_store(vm, 0, l1027, 0u32, ops::i32_add(l1027, 16i32))?;
            ops::i32_store(vm, 0, l1027, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l1027, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l1027, 12u32, 1i32)?;
            l1028 = l1027;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
            l1029 = s_i32_0;
            ops::i32_store(vm, 0, l1029, 0u32, ops::i32_add(l1029, 16i32))?;
            ops::i32_store(vm, 0, l1029, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l1029, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l1029, 12u32, 1i32)?;
            l1030 = l1029;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 15usize, l1012, l1013, l1014, l1016, l1018, l1019, l1022, l1024, l1026, l1028, l1030, host)?;
            l1031 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l1011, 8u32)?;
            l1032 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
            l1033 = s_i32_0;
            ops::i32_store(vm, 0, l1033, 0u32, l1031)?;
            ops::i64_store(vm, 0, l1033, 8u32, l1032)?;
            l1034 = l1033;
            return Ok(l1034);
        } else {
        }
    }
    l1035 = l11;
    l1036 = 2235i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l1035, l1036, host)?;
    'blk_84: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            l1037 = l11;
            l1038 = 2236i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l1037, l1038, host)?;
            'blk_85: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    l1039 = l11;
                    l1040 = 2237i32;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l1039, l1040, host)?;
                    'blk_86: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            l1041 = l11;
                            l1042 = 2551i32;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l1041, l1042, host)?;
                        }
                    }
                }
            }
        }
    }
    'blk_87: {
        if s_i32_0 != 0 {
            l1043 = l14;
            l1045 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 41usize, l1045, host)?;
            l1044 = s_i32_0;
            s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 36usize, host)?;
            l1046 = s_i32_0;
            l1047 = l11;
            l1048 = 2551i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l1047, l1048, host)?;
            'blk_88: {
                if s_i32_0 != 0 {
                    vm.deduct_1(host)?;
                    l1049 = l0;
                    l1050 = l1043;
                    vm.enter_call()?;
                    let __call_res = Self::f_f4198b7eedae(vm, dispatch, g_map, c_map, l1049, l1050, host);
                    vm.exit_call();
                    s_i32_0 = __call_res?;
                    l1051 = s_i32_0;
                    l1052 = l0;
                    s_i64_0 = ops::i64_load(vm, 0, l1051, 8u32)?;
                    l1053 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 22usize, l1052, l1053, host)?;
                    l1054 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l1051, 0u32)?;
                    l1046 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l1054, 0u32)?;
                    l1044 = s_i32_0;
                    s_i64_0 = ops::i64_load(vm, 0, l1054, 8u32)?;
                    l1043 = s_i64_0;
                } else {
                    vm.deduct_1(host)?;
                    l1055 = l0;
                    l1056 = l1043;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 22usize, l1055, l1056, host)?;
                    l1057 = s_i32_0;
                    l1058 = l0;
                    s_i64_0 = ops::i64_load(vm, 0, l1057, 8u32)?;
                    l1059 = s_i64_0;
                    vm.enter_call()?;
                    let __call_res = Self::f_f4198b7eedae(vm, dispatch, g_map, c_map, l1058, l1059, host);
                    vm.exit_call();
                    s_i32_0 = __call_res?;
                    l1060 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l1057, 0u32)?;
                    l1044 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l1060, 0u32)?;
                    l1046 = s_i32_0;
                    s_i64_0 = ops::i64_load(vm, 0, l1060, 8u32)?;
                    l1043 = s_i64_0;
                }
            }
            l1061 = l11;
            l1062 = 2235i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l1061, l1062, host)?;
            'blk_89: {
                if s_i32_0 != 0 {
                    s_i32_0 = 34i32;
                } else {
                    l1063 = l11;
                    l1064 = 2236i32;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l1063, l1064, host)?;
                    'blk_90: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 35i32;
                        } else {
                            l1065 = l11;
                            l1066 = 2237i32;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l1065, l1066, host)?;
                            'blk_91: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = 36i32;
                                } else {
                                    s_i32_0 = 37i32;
                                }
                            }
                        }
                    }
                }
            }
            l1067 = s_i32_0;
            l1068 = l1067;
            l1069 = 0i32;
            s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 13usize, host)?;
            l1070 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
            l1071 = s_i32_0;
            ops::i32_store(vm, 0, l1071, 0u32, ops::i32_add(l1071, 16i32))?;
            ops::i32_store(vm, 0, l1071, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l1071, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l1071, 12u32, 1i32)?;
            l1072 = l1071;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
            l1073 = s_i32_0;
            ops::i32_store(vm, 0, l1073, 0u32, ops::i32_add(l1073, 16i32))?;
            ops::i32_store(vm, 0, l1073, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l1073, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l1073, 12u32, 1i32)?;
            l1074 = l1073;
            s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 14usize, host)?;
            l1075 = s_i32_0;
            l1076 = l1044;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 20i32, host)?;
            l1077 = s_i32_0;
            ops::i32_store(vm, 0, l1077, 0u32, ops::i32_add(l1077, 16i32))?;
            ops::i32_store(vm, 0, l1077, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l1077, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l1077, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l1077, 16u32, l1076)?;
            l1078 = l1077;
            l1079 = l1046;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 20i32, host)?;
            l1080 = s_i32_0;
            ops::i32_store(vm, 0, l1080, 0u32, ops::i32_add(l1080, 16i32))?;
            ops::i32_store(vm, 0, l1080, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l1080, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l1080, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l1080, 16u32, l1079)?;
            l1081 = l1080;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
            l1082 = s_i32_0;
            ops::i32_store(vm, 0, l1082, 0u32, ops::i32_add(l1082, 16i32))?;
            ops::i32_store(vm, 0, l1082, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l1082, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l1082, 12u32, 1i32)?;
            l1083 = l1082;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
            l1084 = s_i32_0;
            ops::i32_store(vm, 0, l1084, 0u32, ops::i32_add(l1084, 16i32))?;
            ops::i32_store(vm, 0, l1084, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l1084, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l1084, 12u32, 1i32)?;
            l1085 = l1084;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
            l1086 = s_i32_0;
            ops::i32_store(vm, 0, l1086, 0u32, ops::i32_add(l1086, 16i32))?;
            ops::i32_store(vm, 0, l1086, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l1086, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l1086, 12u32, 1i32)?;
            l1087 = l1086;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 15usize, l1068, l1069, l1070, l1072, l1074, l1075, l1078, l1081, l1083, l1085, l1087, host)?;
            l1088 = s_i32_0;
            l1089 = l1043;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
            l1090 = s_i32_0;
            ops::i32_store(vm, 0, l1090, 0u32, l1088)?;
            ops::i64_store(vm, 0, l1090, 8u32, l1089)?;
            l1091 = l1090;
            return Ok(l1091);
        } else {
        }
    }
    l1092 = l11;
    l1093 = 2552i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l1092, l1093, host)?;
    'blk_92: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            l1094 = l11;
            l1095 = 2459i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l1094, l1095, host)?;
        }
    }
    'blk_93: {
        if s_i32_0 != 0 {
            l1096 = l0;
            vm.deduct_1(host)?;
            l1097 = l14;
            vm.enter_call()?;
            let __call_res = Self::f_f4198b7eedae(vm, dispatch, g_map, c_map, l1096, l1097, host);
            vm.exit_call();
            s_i32_0 = __call_res?;
            l1098 = s_i32_0;
            l1099 = l11;
            l1100 = 2552i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l1099, l1100, host)?;
            'blk_94: {
                if s_i32_0 != 0 {
                    s_i32_0 = 38i32;
                } else {
                    s_i32_0 = 40i32;
                }
            }
            l1101 = s_i32_0;
            l1102 = l1101;
            l1103 = 0i32;
            s_i32_0 = ops::i32_load(vm, 0, l1098, 0u32)?;
            l1104 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 20i32, host)?;
            l1105 = s_i32_0;
            ops::i32_store(vm, 0, l1105, 0u32, ops::i32_add(l1105, 16i32))?;
            ops::i32_store(vm, 0, l1105, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l1105, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l1105, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l1105, 16u32, l1104)?;
            l1106 = l1105;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 9usize, l1102, l1103, l1106, host)?;
            l1107 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l1098, 8u32)?;
            l1108 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
            l1109 = s_i32_0;
            ops::i32_store(vm, 0, l1109, 0u32, l1107)?;
            ops::i64_store(vm, 0, l1109, 8u32, l1108)?;
            l1110 = l1109;
            return Ok(l1110);
        } else {
        }
    }
    l1111 = l11;
    vm.deduct_1(host)?;
    l1112 = 2456i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l1111, l1112, host)?;
    'blk_95: {
        if s_i32_0 != 0 {
            l1113 = l0;
            l1114 = l14;
            vm.enter_call()?;
            let __call_res = Self::f_f4198b7eedae(vm, dispatch, g_map, c_map, l1113, l1114, host);
            vm.exit_call();
            s_i32_0 = __call_res?;
            l1115 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l1115, 8u32)?;
            l1116 = s_i64_0;
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 23usize, 4i64, host)?;
            l1117 = s_i32_0;
            l1118 = 0i32;
            'blk_96: {
                'blk_97: loop {
                    vm.deduct_1(host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l1118, host)?;
                    if ops::i32_eqz(s_i32_0) != 0 {
                        break 'blk_96;
                    }
                    l1119 = l0;
                    l1120 = l1116;
                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l1119, l1120, host)?;
                    l1116 = s_i64_0;
                    l1121 = l1116;
                    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 2usize, l0, host)?;
                    l1122 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 3usize, l1121, l1122, host)?;
                    'blk_98: {
                        if s_i32_0 != 0 {
                            return Err(WasmTrap::Unreachable);
                        } else {
                        }
                    }
                    l1123 = l0;
                    l1124 = l1116;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l1123, l1124, host)?;
                    l1125 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l1125, host)?;
                    l1126 = s_i32_0;
                    l1127 = 2458i32;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 42usize, l1126, l1127, host)?;
                    'blk_99: {
                        if s_i32_0 != 0 {
                            l1118 = 1i32;
                        } else {
                            l1128 = l1116;
                            l1129 = 1i64;
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l1128, l1129, host)?;
                            l1116 = s_i64_0;
                            l1130 = l0;
                            l1131 = l1116;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 20usize, l1130, l1131, host)?;
                            l1132 = s_i32_0;
                            l1133 = l0;
                            s_i64_0 = ops::i64_load(vm, 0, l1132, 8u32)?;
                            l1134 = s_i64_0;
                            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l1133, l1134, host)?;
                            l1116 = s_i64_0;
                            l1135 = 0i32;
                            l1137 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 41usize, l1137, host)?;
                            l1136 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
                            l1139 = s_i32_0;
                            ops::i32_store(vm, 0, l1139, 0u32, ops::i32_add(l1139, 16i32))?;
                            ops::i32_store(vm, 0, l1139, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l1139, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l1139, 12u32, 1i32)?;
                            l1138 = l1139;
                            l1140 = l1116;
                            s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 2usize, l0, host)?;
                            l1141 = s_i64_0;
                            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 27usize, l1140, l1141, host)?;
                            'blk_100: {
                                if s_i32_0 != 0 {
                                    l1142 = l0;
                                    l1143 = l1116;
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l1142, l1143, host)?;
                                    l1144 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l1144, host)?;
                                    l1145 = s_i32_0;
                                    l1146 = 316i32;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l1145, l1146, host)?;
                                } else {
                                    s_i32_0 = 0i32;
                                }
                            }
                            'blk_101: {
                                if s_i32_0 != 0 {
                                    l1147 = l0;
                                    l1148 = l1116;
                                    l1149 = 1i64;
                                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l1148, l1149, host)?;
                                    l1150 = s_i64_0;
                                    l1151 = 316i32;
                                    s_i64_0 = dispatch.call_p_i32_i64_i32_ret_i64(vm, c_map, 31usize, l1147, l1150, l1151, host)?;
                                    l1116 = s_i64_0;
                                } else {
                                    l1152 = l0;
                                    l1153 = l1116;
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 22usize, l1152, l1153, host)?;
                                    l1154 = s_i32_0;
                                    l1155 = l0;
                                    s_i64_0 = ops::i64_load(vm, 0, l1154, 8u32)?;
                                    l1156 = s_i64_0;
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 20usize, l1155, l1156, host)?;
                                    l1157 = s_i32_0;
                                    l1135 = 1i32;
                                    s_i32_0 = ops::i32_load(vm, 0, l1154, 0u32)?;
                                    l1136 = s_i32_0;
                                    s_i32_0 = ops::i32_load(vm, 0, l1157, 0u32)?;
                                    l1138 = s_i32_0;
                                    s_i64_0 = ops::i64_load(vm, 0, l1157, 8u32)?;
                                    l1116 = s_i64_0;
                                }
                            }
                            l1158 = l0;
                            l1159 = l1116;
                            vm.enter_call()?;
                            let __call_res = Self::f_f4198b7eedae(vm, dispatch, g_map, c_map, l1158, l1159, host);
                            vm.exit_call();
                            s_i32_0 = __call_res?;
                            l1160 = s_i32_0;
                            l1161 = l1117;
                            s_i32_0 = ops::i32_load(vm, 0, l1132, 0u32)?;
                            l1162 = s_i32_0;
                            l1163 = l1135;
                            l1164 = l1136;
                            l1165 = l1138;
                            s_i32_0 = ops::i32_load(vm, 0, l1160, 0u32)?;
                            l1166 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 20i32, host)?;
                            l1167 = s_i32_0;
                            ops::i32_store(vm, 0, l1167, 0u32, l1162)?;
                            ops::i32_store8(vm, 0, l1167, 4u32, l1163)?;
                            ops::i32_store(vm, 0, l1167, 8u32, l1164)?;
                            ops::i32_store(vm, 0, l1167, 12u32, l1165)?;
                            ops::i32_store(vm, 0, l1167, 16u32, l1166)?;
                            l1168 = l1167;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 24usize, l1161, l1168, host)?;
                            s_i64_0 = ops::i64_load(vm, 0, l1160, 8u32)?;
                            l1116 = s_i64_0;
                        }
                    }
                    continue 'blk_97;
                    break 'blk_97;
                }
            }
            l1169 = l0;
            l1170 = l1116;
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l1169, l1170, host)?;
            l1116 = s_i64_0;
            l1171 = 0i32;
            s_i32_0 = ops::i32_load(vm, 0, l1115, 0u32)?;
            l1173 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 20i32, host)?;
            l1174 = s_i32_0;
            ops::i32_store(vm, 0, l1174, 0u32, ops::i32_add(l1174, 16i32))?;
            ops::i32_store(vm, 0, l1174, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l1174, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l1174, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l1174, 16u32, l1173)?;
            l1172 = l1174;
            l1175 = l1116;
            s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 2usize, l0, host)?;
            l1176 = s_i64_0;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 27usize, l1175, l1176, host)?;
            'blk_102: {
                if s_i32_0 != 0 {
                    l1177 = l0;
                    l1178 = l1116;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l1177, l1178, host)?;
                    l1179 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l1179, host)?;
                    l1180 = s_i32_0;
                    l1181 = 316i32;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l1180, l1181, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_103: {
                if s_i32_0 != 0 {
                    l1182 = l1116;
                    l1183 = 1i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l1182, l1183, host)?;
                    l1116 = s_i64_0;
                } else {
                    l1184 = l0;
                    l1185 = l1116;
                    vm.enter_call()?;
                    let __call_res = Self::f_f4198b7eedae(vm, dispatch, g_map, c_map, l1184, l1185, host);
                    vm.exit_call();
                    s_i32_0 = __call_res?;
                    l1186 = s_i32_0;
                    l1171 = 1i32;
                    s_i32_0 = ops::i32_load(vm, 0, l1115, 0u32)?;
                    l1187 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l1186, 0u32)?;
                    l1188 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 24i32, host)?;
                    l1189 = s_i32_0;
                    ops::i32_store(vm, 0, l1189, 0u32, ops::i32_add(l1189, 16i32))?;
                    ops::i32_store(vm, 0, l1189, 4u32, 2i32)?;
                    ops::i32_store(vm, 0, l1189, 8u32, 2i32)?;
                    ops::i32_store(vm, 0, l1189, 12u32, 1i32)?;
                    ops::i32_store(vm, 0, l1189, 16u32, l1187)?;
                    ops::i32_store(vm, 0, l1189, 20u32, l1188)?;
                    l1172 = l1189;
                    s_i64_0 = ops::i64_load(vm, 0, l1186, 8u32)?;
                    l1116 = s_i64_0;
                }
            }
            l1190 = l0;
            l1191 = l1116;
            l1192 = 2457i32;
            s_i64_0 = dispatch.call_p_i32_i64_i32_ret_i64(vm, c_map, 31usize, l1190, l1191, l1192, host)?;
            l1116 = s_i64_0;
            l1193 = 39i32;
            l1194 = l1171;
            s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 13usize, host)?;
            l1195 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
            l1196 = s_i32_0;
            ops::i32_store(vm, 0, l1196, 0u32, ops::i32_add(l1196, 16i32))?;
            ops::i32_store(vm, 0, l1196, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l1196, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l1196, 12u32, 1i32)?;
            l1197 = l1196;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
            l1198 = s_i32_0;
            ops::i32_store(vm, 0, l1198, 0u32, ops::i32_add(l1198, 16i32))?;
            ops::i32_store(vm, 0, l1198, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l1198, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l1198, 12u32, 1i32)?;
            l1199 = l1198;
            s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 14usize, host)?;
            l1200 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
            l1201 = s_i32_0;
            ops::i32_store(vm, 0, l1201, 0u32, ops::i32_add(l1201, 16i32))?;
            ops::i32_store(vm, 0, l1201, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l1201, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l1201, 12u32, 1i32)?;
            l1202 = l1201;
            l1203 = l1172;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
            l1204 = s_i32_0;
            ops::i32_store(vm, 0, l1204, 0u32, ops::i32_add(l1204, 16i32))?;
            ops::i32_store(vm, 0, l1204, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l1204, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l1204, 12u32, 1i32)?;
            l1205 = l1204;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 25usize, l1117, host)?;
            l1206 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
            l1207 = s_i32_0;
            ops::i32_store(vm, 0, l1207, 0u32, ops::i32_add(l1207, 16i32))?;
            ops::i32_store(vm, 0, l1207, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l1207, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l1207, 12u32, 1i32)?;
            l1208 = l1207;
            vm.deduct_1(host)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 15usize, l1193, l1194, l1195, l1197, l1199, l1200, l1202, l1203, l1205, l1206, l1208, host)?;
            l1209 = s_i32_0;
            l1210 = l1116;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
            l1211 = s_i32_0;
            ops::i32_store(vm, 0, l1211, 0u32, l1209)?;
            ops::i64_store(vm, 0, l1211, 8u32, l1210)?;
            l1212 = l1211;
            return Ok(l1212);
        } else {
        }
    }
    return Err(WasmTrap::Unreachable);
    }

    #[inline(never)]
    pub fn f_2f2daf28f1f3(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = 0i64;
    let mut l3: i32 = 0i32;
    let mut l4: i64 = 0i64;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i64 = 0i64;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut l10: i64 = 0i64;
    let mut l11: i32 = 0i32;
    let mut l12: i32 = 0i32;
    let mut l13: i64 = 0i64;
    let mut l14: i32 = 0i32;
    let mut l15: i32 = 0i32;
    let mut l16: i64 = 0i64;
    let mut l17: i32 = 0i32;
    let mut l18: i32 = 0i32;
    let mut l19: i32 = 0i32;
    let mut l20: i32 = 0i32;
    let mut l21: i64 = 0i64;
    let mut l22: i64 = 0i64;
    let mut l23: i64 = 0i64;
    let mut l24: i32 = 0i32;
    let mut l25: i64 = 0i64;
    let mut l26: i32 = 0i32;
    let mut l27: i32 = 0i32;
    let mut l28: i32 = 0i32;
    let mut l29: i32 = 0i32;
    let mut l30: i64 = 0i64;
    let mut l31: i64 = 0i64;
    let mut l32: i64 = 0i64;
    let mut l33: i32 = 0i32;
    let mut l34: i32 = 0i32;
    let mut l35: i64 = 0i64;
    let mut l36: i32 = 0i32;
    let mut l37: i32 = 0i32;
    let mut l38: i32 = 0i32;
    let mut l39: i32 = 0i32;
    let mut l40: i32 = 0i32;
    let mut l41: i32 = 0i32;
    let mut l42: i32 = 0i32;
    let mut l43: i32 = 0i32;
    let mut l44: i32 = 0i32;
    let mut l45: i64 = 0i64;
    let mut l46: i64 = 0i64;
    let mut l47: i64 = 0i64;
    let mut l48: i32 = 0i32;
    let mut l49: i64 = 0i64;
    let mut l50: i32 = 0i32;
    let mut l51: i32 = 0i32;
    let mut l52: i32 = 0i32;
    let mut l53: i64 = 0i64;
    let mut l54: i64 = 0i64;
    let mut l55: i32 = 0i32;
    let mut l56: i32 = 0i32;
    let mut l57: i64 = 0i64;
    let mut l58: i64 = 0i64;
    let mut l59: i64 = 0i64;
    let mut l60: i32 = 0i32;
    let mut l61: i64 = 0i64;
    let mut l62: i32 = 0i32;
    let mut l63: i32 = 0i32;
    let mut l64: i32 = 0i32;
    let mut l65: i32 = 0i32;
    let mut l66: i64 = 0i64;
    let mut l67: i64 = 0i64;
    let mut l68: i32 = 0i32;
    let mut l69: i32 = 0i32;
    let mut l70: i64 = 0i64;
    let mut l71: i64 = 0i64;
    let mut l72: i32 = 0i32;
    let mut l73: i32 = 0i32;
    let mut l74: i32 = 0i32;
    let mut l75: i64 = 0i64;
    let mut l76: i64 = 0i64;
    let mut l77: i64 = 0i64;
    let mut l78: i32 = 0i32;
    let mut l79: i64 = 0i64;
    let mut l80: i32 = 0i32;
    let mut l81: i32 = 0i32;
    let mut l82: i32 = 0i32;
    let mut l83: i64 = 0i64;
    let mut l84: i64 = 0i64;
    let mut l85: i32 = 0i32;
    let mut l86: i64 = 0i64;
    let mut l87: i32 = 0i32;
    let mut l88: i32 = 0i32;
    let mut l89: i32 = 0i32;
    let mut l90: i32 = 0i32;
    let mut l91: i64 = 0i64;
    let mut l92: i64 = 0i64;
    let mut l93: i64 = 0i64;
    let mut l94: i32 = 0i32;
    let mut l95: i64 = 0i64;
    let mut l96: i32 = 0i32;
    let mut l97: i32 = 0i32;
    let mut l98: i32 = 0i32;
    let mut l99: i32 = 0i32;
    let mut l100: i32 = 0i32;
    let mut l101: i32 = 0i32;
    let mut l102: i32 = 0i32;
    let mut l103: i32 = 0i32;
    let mut l104: i32 = 0i32;
    let mut l105: i32 = 0i32;
    let mut l106: i64 = 0i64;
    let mut l107: i64 = 0i64;
    let mut l108: i32 = 0i32;
    let mut l109: i32 = 0i32;
    let mut l110: i32 = 0i32;
    let mut l111: i64 = 0i64;
    let mut l112: i32 = 0i32;
    let mut l113: i32 = 0i32;
    let mut l114: i32 = 0i32;
    let mut l115: i32 = 0i32;
    let mut l116: i32 = 0i32;
    let mut l117: i32 = 0i32;
    let mut l118: i32 = 0i32;
    let mut l119: i32 = 0i32;
    let mut l120: i64 = 0i64;
    let mut l121: i32 = 0i32;
    let mut l122: i32 = 0i32;
    let mut l123: i64 = 0i64;
    let mut l124: i32 = 0i32;
    let mut l125: i32 = 0i32;
    let mut l126: i64 = 0i64;
    let mut l127: i32 = 0i32;
    let mut l128: i32 = 0i32;
    let mut l129: i32 = 0i32;
    let mut l130: i32 = 0i32;
    let mut l131: i32 = 0i32;
    let mut l132: i32 = 0i32;
    let mut l133: i32 = 0i32;
    let mut l134: i32 = 0i32;
    let mut l135: i32 = 0i32;
    let mut l136: i32 = 0i32;
    let mut l137: i64 = 0i64;
    let mut l138: i32 = 0i32;
    let mut l139: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l3 = l0;
    l4 = l1;
    l5 = 2203i32;
    s_i64_0 = dispatch.call_p_i32_i64_i32_ret_i64(vm, c_map, 1usize, l3, l4, l5, host)?;
    l2 = s_i64_0;
    l6 = l0;
    l7 = l2;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l6, l7, host)?;
    l8 = s_i32_0;
    l9 = l0;
    s_i64_0 = ops::i64_load(vm, 0, l8, 8u32)?;
    l10 = s_i64_0;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l9, l10, host)?;
    l11 = s_i32_0;
    l12 = l0;
    s_i64_0 = ops::i64_load(vm, 0, l11, 8u32)?;
    l13 = s_i64_0;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l12, l13, host)?;
    l14 = s_i32_0;
    l15 = l0;
    s_i64_0 = ops::i64_load(vm, 0, l14, 8u32)?;
    l16 = s_i64_0;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l15, l16, host)?;
    l17 = s_i32_0;
    s_i64_0 = ops::i64_load(vm, 0, l17, 8u32)?;
    l2 = s_i64_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 6usize, 4i64, host)?;
    l18 = s_i32_0;
    l19 = 0i32;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l19, host)?;
            if ops::i32_eqz(s_i32_0) != 0 {
                break 'blk_1;
            }
            l20 = l0;
            l21 = l2;
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 8usize, l20, l21, host)?;
            l2 = s_i64_0;
            l22 = l2;
            s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 9usize, l0, host)?;
            l23 = s_i64_0;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 10usize, l22, l23, host)?;
            'blk_3: {
                if s_i32_0 != 0 {
                    l24 = l0;
                    l25 = l2;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 11usize, l24, l25, host)?;
                    l26 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, l26, host)?;
                    l27 = s_i32_0;
                    l28 = 2205i32;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, l27, l28, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_4: {
                if s_i32_0 != 0 {
                    l29 = l0;
                    l30 = l2;
                    l31 = 1i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 14usize, l30, l31, host)?;
                    l32 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l29, l32, host)?;
                    l33 = s_i32_0;
                    l34 = l0;
                    s_i64_0 = ops::i64_load(vm, 0, l33, 8u32)?;
                    l35 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l34, l35, host)?;
                    l36 = s_i32_0;
                    l37 = l18;
                    s_i32_0 = ops::i32_load(vm, 0, l33, 0u32)?;
                    l38 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l36, 0u32)?;
                    l39 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, 8i32, host)?;
                    l40 = s_i32_0;
                    ops::i32_store(vm, 0, l40, 0u32, l38)?;
                    ops::i32_store(vm, 0, l40, 4u32, l39)?;
                    l41 = l40;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 16usize, l37, l41, host)?;
                    s_i64_0 = ops::i64_load(vm, 0, l36, 8u32)?;
                    l2 = s_i64_0;
                } else {
                    l19 = 1i32;
                }
            }
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 6usize, 4i64, host)?;
    l42 = s_i32_0;
    l43 = 0i32;
    'blk_5: {
        'blk_6: loop {
            vm.deduct_1(host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l43, host)?;
            if ops::i32_eqz(s_i32_0) != 0 {
                break 'blk_5;
            }
            l44 = l0;
            l45 = l2;
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 8usize, l44, l45, host)?;
            l2 = s_i64_0;
            l46 = l2;
            s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 9usize, l0, host)?;
            l47 = s_i64_0;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 10usize, l46, l47, host)?;
            'blk_7: {
                if s_i32_0 != 0 {
                    l48 = l0;
                    l49 = l2;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 11usize, l48, l49, host)?;
                    l50 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, l50, host)?;
                    l51 = s_i32_0;
                    l52 = 2206i32;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, l51, l52, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_8: {
                if s_i32_0 != 0 {
                    l53 = l2;
                    l54 = 1i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 14usize, l53, l54, host)?;
                    l2 = s_i64_0;
                    l55 = 0i32;
                    'blk_9: {
                        'blk_10: loop {
                            vm.deduct_1(host)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l55, host)?;
                            if ops::i32_eqz(s_i32_0) != 0 {
                                break 'blk_9;
                            }
                            l56 = l0;
                            l57 = l2;
                            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 8usize, l56, l57, host)?;
                            l2 = s_i64_0;
                            l58 = l2;
                            s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 9usize, l0, host)?;
                            l59 = s_i64_0;
                            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 17usize, l58, l59, host)?;
                            'blk_11: {
                                if s_i32_0 != 0 {
                                    return Err(WasmTrap::Unreachable);
                                } else {
                                }
                            }
                            l60 = l0;
                            l61 = l2;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 11usize, l60, l61, host)?;
                            l62 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, l62, host)?;
                            l63 = s_i32_0;
                            l64 = l63;
                            l65 = 2207i32;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, l64, l65, host)?;
                            'blk_12: {
                                if s_i32_0 != 0 {
                                    l66 = l2;
                                    l67 = 1i64;
                                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 14usize, l66, l67, host)?;
                                    l2 = s_i64_0;
                                    l55 = 1i32;
                                } else {
                                    l68 = l63;
                                    l69 = 2208i32;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 18usize, l68, l69, host)?;
                                    'blk_13: {
                                        if s_i32_0 != 0 {
                                            return Err(WasmTrap::Unreachable);
                                        } else {
                                        }
                                    }
                                    l70 = l2;
                                    l71 = 1i64;
                                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 14usize, l70, l71, host)?;
                                    l2 = s_i64_0;
                                    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 6usize, 4i64, host)?;
                                    l72 = s_i32_0;
                                    l73 = 0i32;
                                    'blk_14: {
                                        'blk_15: loop {
                                            vm.deduct_1(host)?;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l73, host)?;
                                            if ops::i32_eqz(s_i32_0) != 0 {
                                                break 'blk_14;
                                            }
                                            l74 = l0;
                                            l75 = l2;
                                            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 8usize, l74, l75, host)?;
                                            l2 = s_i64_0;
                                            l76 = l2;
                                            s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 9usize, l0, host)?;
                                            l77 = s_i64_0;
                                            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 17usize, l76, l77, host)?;
                                            'blk_16: {
                                                if s_i32_0 != 0 {
                                                    return Err(WasmTrap::Unreachable);
                                                } else {
                                                }
                                            }
                                            l78 = l0;
                                            l79 = l2;
                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 11usize, l78, l79, host)?;
                                            l80 = s_i32_0;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, l80, host)?;
                                            l81 = s_i32_0;
                                            l82 = 2209i32;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, l81, l82, host)?;
                                            'blk_17: {
                                                if s_i32_0 != 0 {
                                                    l83 = l2;
                                                    l84 = 1i64;
                                                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 14usize, l83, l84, host)?;
                                                    l2 = s_i64_0;
                                                    l73 = 1i32;
                                                } else {
                                                    l85 = l0;
                                                    l86 = l2;
                                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 19usize, l85, l86, host)?;
                                                    l87 = s_i32_0;
                                                    l88 = l72;
                                                    s_i32_0 = ops::i32_load(vm, 0, l87, 0u32)?;
                                                    l89 = s_i32_0;
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 16usize, l88, l89, host)?;
                                                    s_i64_0 = ops::i64_load(vm, 0, l87, 8u32)?;
                                                    l2 = s_i64_0;
                                                }
                                            }
                                            continue 'blk_15;
                                            break 'blk_15;
                                        }
                                    }
                                    l90 = l0;
                                    l91 = l2;
                                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 8usize, l90, l91, host)?;
                                    l2 = s_i64_0;
                                    l92 = l2;
                                    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 9usize, l0, host)?;
                                    l93 = s_i64_0;
                                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 17usize, l92, l93, host)?;
                                    'blk_18: {
                                        if s_i32_0 != 0 {
                                            return Err(WasmTrap::Unreachable);
                                        } else {
                                        }
                                    }
                                    l94 = l0;
                                    l95 = l2;
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 11usize, l94, l95, host)?;
                                    l96 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, l96, host)?;
                                    l97 = s_i32_0;
                                    l98 = l97;
                                    l99 = 316i32;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, l98, l99, host)?;
                                    'blk_19: {
                                        if s_i32_0 != 0 {
                                            l100 = l42;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 20usize, l72, host)?;
                                            l101 = s_i32_0;
                                            l102 = 0i32;
                                            s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 21usize, host)?;
                                            l103 = s_i32_0;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, 12i32, host)?;
                                            l104 = s_i32_0;
                                            ops::i32_store(vm, 0, l104, 0u32, l101)?;
                                            ops::i32_store8(vm, 0, l104, 4u32, l102)?;
                                            ops::i32_store(vm, 0, l104, 8u32, l103)?;
                                            l105 = l104;
                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 16usize, l100, l105, host)?;
                                            l106 = l2;
                                            l107 = 1i64;
                                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 14usize, l106, l107, host)?;
                                            l2 = s_i64_0;
                                        } else {
                                            l108 = l97;
                                            l109 = 2454i32;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, l108, l109, host)?;
                                            'blk_20: {
                                                if s_i32_0 != 0 {
                                                    return Err(WasmTrap::Unreachable);
                                                } else {
                                                    l110 = l0;
                                                    l111 = l2;
                                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 19usize, l110, l111, host)?;
                                                    l112 = s_i32_0;
                                                    l113 = l42;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 20usize, l72, host)?;
                                                    l114 = s_i32_0;
                                                    l115 = 2i32;
                                                    s_i32_0 = ops::i32_load(vm, 0, l112, 0u32)?;
                                                    l116 = s_i32_0;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, 12i32, host)?;
                                                    l117 = s_i32_0;
                                                    ops::i32_store(vm, 0, l117, 0u32, l114)?;
                                                    ops::i32_store8(vm, 0, l117, 4u32, l115)?;
                                                    ops::i32_store(vm, 0, l117, 8u32, l116)?;
                                                    l118 = l117;
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 16usize, l113, l118, host)?;
                                                    s_i64_0 = ops::i64_load(vm, 0, l112, 8u32)?;
                                                    l2 = s_i64_0;
                                                }
                                            }
                                        }
                                    }
                                    l119 = l0;
                                    l120 = l2;
                                    l121 = 2210i32;
                                    s_i64_0 = dispatch.call_p_i32_i64_i32_ret_i64(vm, c_map, 1usize, l119, l120, l121, host)?;
                                    l2 = s_i64_0;
                                }
                            }
                            continue 'blk_10;
                            break 'blk_10;
                        }
                    }
                } else {
                    l43 = 1i32;
                }
            }
            continue 'blk_6;
            break 'blk_6;
        }
    }
    l122 = l0;
    l123 = l2;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 19usize, l122, l123, host)?;
    l124 = s_i32_0;
    l125 = l0;
    s_i64_0 = ops::i64_load(vm, 0, l124, 8u32)?;
    l126 = s_i64_0;
    l127 = 2204i32;
    s_i64_0 = dispatch.call_p_i32_i64_i32_ret_i64(vm, c_map, 1usize, l125, l126, l127, host)?;
    l2 = s_i64_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l8, 0u32)?;
    l128 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l11, 0u32)?;
    l129 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l14, 0u32)?;
    l130 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l17, 0u32)?;
    l131 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 20usize, l18, host)?;
    l132 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 20usize, l42, host)?;
    l133 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l124, 0u32)?;
    l134 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, 28i32, host)?;
    l135 = s_i32_0;
    ops::i32_store8(vm, 0, l135, 0u32, l128)?;
    ops::i32_store(vm, 0, l135, 4u32, l129)?;
    ops::i32_store(vm, 0, l135, 8u32, l130)?;
    ops::i32_store(vm, 0, l135, 12u32, l131)?;
    ops::i32_store(vm, 0, l135, 16u32, l132)?;
    ops::i32_store(vm, 0, l135, 20u32, l133)?;
    ops::i32_store(vm, 0, l135, 24u32, l134)?;
    l136 = l135;
    l137 = l2;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, 16i32, host)?;
    l138 = s_i32_0;
    ops::i32_store(vm, 0, l138, 0u32, l136)?;
    ops::i64_store(vm, 0, l138, 8u32, l137)?;
    l139 = l138;
    return Ok(l139);
    }

    #[inline(never)]
    pub fn f_12a5eba83aff_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i64, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    'self_tail: loop {
        vm.deduct_1(host)?;
        let mut l2: i32 = 0i32;
        let mut l3: i64 = 0i64;
        let mut l4: i64 = 0i64;
        let mut l5: i64 = 0i64;
        let mut l6: i64 = 0i64;
        let mut l7: i32 = 0i32;
        let mut l8: i64 = 0i64;
        let mut l9: i32 = 0i32;
        let mut l10: i32 = 0i32;
        let mut l11: i64 = 0i64;
        let mut l12: i64 = 0i64;
        let mut l13: i64 = 0i64;
        let mut l14: i32 = 0i32;
        let mut l15: i32 = 0i32;
        let mut l16: i32 = 0i32;
        let mut l17: i32 = 0i32;
        let mut l18: i32 = 0i32;
        let mut l19: i32 = 0i32;
        let mut l20: i32 = 0i32;
        let mut l21: i32 = 0i32;
        let mut l22: i32 = 0i32;
        let mut l23: i32 = 0i32;
        let mut l24: i32 = 0i32;
        let mut l25: i32 = 0i32;
        let mut l26: i64 = 0i64;
        let mut l27: i32 = 0i32;
        let mut l28: i32 = 0i32;
        let mut l29: i32 = 0i32;
        let mut l30: i64 = 0i64;
        let mut l31: i32 = 0i32;
        let mut l32: i64 = 0i64;
        let mut l33: i32 = 0i32;
        let mut l34: i32 = 0i32;
        let mut l35: i32 = 0i32;
        let mut l36: i64 = 0i64;
        let mut l37: i32 = 0i32;
        let mut l38: i64 = 0i64;
        let mut l39: i32 = 0i32;
        let mut l40: i32 = 0i32;
        let mut l41: i32 = 0i32;
        let mut l42: i64 = 0i64;
        let mut l43: i32 = 0i32;
        let mut l44: i64 = 0i64;
        let mut l45: i32 = 0i32;
        let mut l46: i64 = 0i64;
        let mut l47: i64 = 0i64;
        let mut l48: i64 = 0i64;
        let mut l49: i32 = 0i32;
        let mut l50: i64 = 0i64;
        let mut l51: i32 = 0i32;
        let mut l52: i32 = 0i32;
        let mut l53: i32 = 0i32;
        let mut l54: i64 = 0i64;
        let mut l55: i64 = 0i64;
        let mut l56: i64 = 0i64;
        let mut l57: i32 = 0i32;
        let mut l58: i64 = 0i64;
        let mut l59: i64 = 0i64;
        let mut l60: i32 = 0i32;
        let mut l61: i32 = 0i32;
        let mut l62: i32 = 0i32;
        let mut l63: i64 = 0i64;
        let mut l64: i32 = 0i32;
        let mut l65: i64 = 0i64;
        let mut l66: i64 = 0i64;
        let mut l67: i64 = 0i64;
        let mut l68: i64 = 0i64;
        let mut l69: i64 = 0i64;
        let mut l70: i32 = 0i32;
        let mut l71: i64 = 0i64;
        let mut l72: i32 = 0i32;
        let mut l73: i64 = 0i64;
        let mut l74: i64 = 0i64;
        let mut l75: i64 = 0i64;
        let mut l76: i64 = 0i64;
        let mut l77: i64 = 0i64;
        let mut l78: i64 = 0i64;
        let mut l79: i64 = 0i64;
        let mut l80: i64 = 0i64;
        let mut l81: i32 = 0i32;
        let mut l82: i64 = 0i64;
        let mut l83: i32 = 0i32;
        let mut l84: i32 = 0i32;
        let mut l85: i64 = 0i64;
        let mut l86: i64 = 0i64;
        let mut l87: i64 = 0i64;
        let mut l88: i32 = 0i32;
        let mut l89: i64 = 0i64;
        let mut l90: i32 = 0i32;
        let mut l91: i32 = 0i32;
        let mut l92: i32 = 0i32;
        let mut l93: i32 = 0i32;
        let mut l94: i64 = 0i64;
        let mut l95: i32 = 0i32;
        let mut l96: i64 = 0i64;
        let mut l97: i32 = 0i32;
        let mut l98: i64 = 0i64;
        let mut l99: i64 = 0i64;
        let mut l100: i64 = 0i64;
        let mut l101: i32 = 0i32;
        let mut l102: i64 = 0i64;
        let mut l103: i32 = 0i32;
        let mut l104: i32 = 0i32;
        let mut l105: i32 = 0i32;
        let mut l106: i64 = 0i64;
        let mut l107: i64 = 0i64;
        let mut l108: i64 = 0i64;
        let mut l109: i32 = 0i32;
        let mut l110: i64 = 0i64;
        let mut l111: i64 = 0i64;
        let mut l112: i32 = 0i32;
        let mut l113: i32 = 0i32;
        let mut l114: i32 = 0i32;
        let mut l115: i64 = 0i64;
        let mut l116: i64 = 0i64;
        let mut l117: i32 = 0i32;
        let mut l118: i64 = 0i64;
        let mut l119: i32 = 0i32;
        let mut l120: i64 = 0i64;
        let mut l121: i32 = 0i32;
        let mut l122: i32 = 0i32;
        let mut l123: i32 = 0i32;
        let mut l124: i64 = 0i64;
        let mut l125: i64 = 0i64;
        let mut l126: i32 = 0i32;
        let mut l127: i64 = 0i64;
        let mut l128: i32 = 0i32;
        let mut l129: i32 = 0i32;
        let mut l130: i64 = 0i64;
        let mut l131: i32 = 0i32;
        let mut l132: i32 = 0i32;
        let mut l133: i32 = 0i32;
        let mut l134: i64 = 0i64;
        let mut l135: i32 = 0i32;
        let mut l136: i32 = 0i32;
        let mut l137: i64 = 0i64;
        let mut l138: i32 = 0i32;
        let mut l139: i32 = 0i32;
        let mut l140: i64 = 0i64;
        let mut l141: i32 = 0i32;
        let mut l142: i64 = 0i64;
        let mut l143: i64 = 0i64;
        let mut l144: i64 = 0i64;
        let mut l145: i32 = 0i32;
        let mut l146: i64 = 0i64;
        let mut l147: i32 = 0i32;
        let mut l148: i32 = 0i32;
        let mut l149: i32 = 0i32;
        let mut l150: i64 = 0i64;
        let mut l151: i64 = 0i64;
        let mut l152: i32 = 0i32;
        let mut l153: i64 = 0i64;
        let mut l154: i32 = 0i32;
        let mut l155: i32 = 0i32;
        let mut l156: i64 = 0i64;
        let mut l157: i32 = 0i32;
        let mut l158: i64 = 0i64;
        let mut l159: i32 = 0i32;
        let mut l160: i32 = 0i32;
        let mut l161: i32 = 0i32;
        let mut l162: i64 = 0i64;
        let mut l163: i32 = 0i32;
        let mut l164: i32 = 0i32;
        let mut l165: i64 = 0i64;
        let mut l166: i32 = 0i32;
        let mut l167: i64 = 0i64;
        let mut l168: i32 = 0i32;
        let mut l169: i64 = 0i64;
        let mut l170: i64 = 0i64;
        let mut l171: i64 = 0i64;
        let mut l172: i32 = 0i32;
        let mut l173: i64 = 0i64;
        let mut l174: i32 = 0i32;
        let mut l175: i32 = 0i32;
        let mut l176: i32 = 0i32;
        let mut l177: i64 = 0i64;
        let mut l178: i64 = 0i64;
        let mut l179: i64 = 0i64;
        let mut l180: i32 = 0i32;
        let mut l181: i64 = 0i64;
        let mut l182: i32 = 0i32;
        let mut l183: i32 = 0i32;
        let mut l184: i32 = 0i32;
        let mut l185: i64 = 0i64;
        let mut l186: i32 = 0i32;
        let mut l187: i32 = 0i32;
        let mut l188: i64 = 0i64;
        let mut l189: i32 = 0i32;
        let mut l190: i32 = 0i32;
        let mut l191: i64 = 0i64;
        let mut l192: i32 = 0i32;
        let mut l193: i32 = 0i32;
        let mut l194: i64 = 0i64;
        let mut l195: i32 = 0i32;
        let mut l196: i32 = 0i32;
        let mut l197: i64 = 0i64;
        let mut l198: i32 = 0i32;
        let mut l199: i64 = 0i64;
        let mut l200: i64 = 0i64;
        let mut l201: i64 = 0i64;
        let mut l202: i32 = 0i32;
        let mut l203: i64 = 0i64;
        let mut l204: i32 = 0i32;
        let mut l205: i32 = 0i32;
        let mut l206: i32 = 0i32;
        let mut l207: i64 = 0i64;
        let mut l208: i64 = 0i64;
        let mut l209: i32 = 0i32;
        let mut l210: i64 = 0i64;
        let mut l211: i32 = 0i32;
        let mut l212: i32 = 0i32;
        let mut l213: i64 = 0i64;
        let mut l214: i32 = 0i32;
        let mut l215: i32 = 0i32;
        let mut l216: i64 = 0i64;
        let mut l217: i32 = 0i32;
        let mut l218: i32 = 0i32;
        let mut l219: i32 = 0i32;
        let mut l220: i64 = 0i64;
        let mut l221: i32 = 0i32;
        let mut l222: i32 = 0i32;
        let mut l223: i32 = 0i32;
        let mut l224: i64 = 0i64;
        let mut l225: i32 = 0i32;
        let mut l226: i64 = 0i64;
        let mut l227: i32 = 0i32;
        let mut l228: i64 = 0i64;
        let mut l229: i64 = 0i64;
        let mut l230: i64 = 0i64;
        let mut l231: i32 = 0i32;
        let mut l232: i64 = 0i64;
        let mut l233: i32 = 0i32;
        let mut l234: i32 = 0i32;
        let mut l235: i32 = 0i32;
        let mut l236: i64 = 0i64;
        let mut l237: i64 = 0i64;
        let mut l238: i64 = 0i64;
        let mut l239: i32 = 0i32;
        let mut l240: i64 = 0i64;
        let mut l241: i64 = 0i64;
        let mut l242: i32 = 0i32;
        let mut l243: i32 = 0i32;
        let mut l244: i64 = 0i64;
        let mut l245: i32 = 0i32;
        let mut l246: i64 = 0i64;
        let mut l247: i64 = 0i64;
        let mut l248: i64 = 0i64;
        let mut l249: i32 = 0i32;
        let mut l250: i64 = 0i64;
        let mut l251: i32 = 0i32;
        let mut l252: i32 = 0i32;
        let mut l253: i32 = 0i32;
        let mut l254: i64 = 0i64;
        let mut l255: i64 = 0i64;
        let mut l256: i64 = 0i64;
        let mut l257: i32 = 0i32;
        let mut l258: i64 = 0i64;
        let mut l259: i64 = 0i64;
        let mut l260: i32 = 0i32;
        let mut l261: i32 = 0i32;
        let mut l262: i32 = 0i32;
        let mut l263: i32 = 0i32;
        let mut l264: i32 = 0i32;
        let mut l265: i64 = 0i64;
        let mut l266: i64 = 0i64;
        let mut l267: i64 = 0i64;
        let mut l268: i32 = 0i32;
        let mut l269: i32 = 0i32;
        let mut l270: i32 = 0i32;
        let mut l271: i32 = 0i32;
        let mut l272: i64 = 0i64;
        let mut l273: i64 = 0i64;
        let mut l274: i32 = 0i32;
        let mut l275: i32 = 0i32;
        let mut l276: i32 = 0i32;
        let mut l277: i64 = 0i64;
        let mut l278: i32 = 0i32;
        let mut l279: i32 = 0i32;
        let mut l280: i64 = 0i64;
        let mut l281: i32 = 0i32;
        let mut l282: i32 = 0i32;
        let mut l283: i32 = 0i32;
        let mut l284: i64 = 0i64;
        let mut l285: i64 = 0i64;
        let mut l286: i32 = 0i32;
        let mut l287: i32 = 0i32;
        let mut l288: i64 = 0i64;
        let mut l289: i32 = 0i32;
        let mut l290: i64 = 0i64;
        let mut l291: i64 = 0i64;
        let mut l292: i64 = 0i64;
        let mut l293: i32 = 0i32;
        let mut l294: i64 = 0i64;
        let mut l295: i32 = 0i32;
        let mut l296: i32 = 0i32;
        let mut l297: i32 = 0i32;
        let mut l298: i64 = 0i64;
        let mut l299: i64 = 0i64;
        let mut l300: i64 = 0i64;
        let mut l301: i32 = 0i32;
        let mut l302: i64 = 0i64;
        let mut l303: i32 = 0i32;
        let mut l304: i32 = 0i32;
        let mut l305: i32 = 0i32;
        let mut l306: i32 = 0i32;
        let mut l307: i32 = 0i32;
        let mut l308: i64 = 0i64;
        let mut l309: i64 = 0i64;
        let mut l310: i32 = 0i32;
        let mut l311: i64 = 0i64;
        let mut l312: i32 = 0i32;
        let mut l313: i64 = 0i64;
        let mut l314: i32 = 0i32;
        let mut l315: i32 = 0i32;
        let mut l316: i32 = 0i32;
        let mut l317: i32 = 0i32;
        let mut l318: i32 = 0i32;
        let mut l319: i32 = 0i32;
        let mut l320: i32 = 0i32;
        let mut l321: i32 = 0i32;
        let mut l322: i32 = 0i32;
        let mut l323: i32 = 0i32;
        let mut l324: i32 = 0i32;
        let mut l325: i32 = 0i32;
        let mut l326: i32 = 0i32;
        let mut l327: i64 = 0i64;
        let mut l328: i32 = 0i32;
        let mut l329: i32 = 0i32;
        let mut l330: i32 = 0i32;
        let mut l331: i32 = 0i32;
        let mut l332: i32 = 0i32;
        let mut l333: i32 = 0i32;
        let mut l334: i32 = 0i32;
        let mut l335: i32 = 0i32;
        let mut l336: i32 = 0i32;
        let mut l337: i32 = 0i32;
        let mut l338: i32 = 0i32;
        let mut l339: i32 = 0i32;
        let mut l340: i32 = 0i32;
        let mut l341: i32 = 0i32;
        let mut l342: i32 = 0i32;
        let mut l343: i32 = 0i32;
        let mut l344: i32 = 0i32;
        let mut l345: i32 = 0i32;
        let mut l346: i32 = 0i32;
        let mut l347: i32 = 0i32;
        let mut l348: i32 = 0i32;
        let mut l349: i32 = 0i32;
        let mut l350: i32 = 0i32;
        let mut l351: i32 = 0i32;
        let mut l352: i32 = 0i32;
        let mut l353: i32 = 0i32;
        let mut l354: i64 = 0i64;
        let mut l355: i64 = 0i64;
        let mut l356: i32 = 0i32;
        let mut l357: i32 = 0i32;
        let mut l358: i32 = 0i32;
        let mut l359: i32 = 0i32;
        let mut l360: i32 = 0i32;
        let mut l361: i32 = 0i32;
        let mut l362: i32 = 0i32;
        let mut l363: i64 = 0i64;
        let mut l364: i64 = 0i64;
        let mut l365: i64 = 0i64;
        dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
        l2 = l0;
        l3 = l1;
        s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l2, l3, host)?;
        l4 = s_i64_0;
        l5 = l4;
        s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 2usize, l0, host)?;
        l6 = s_i64_0;
        s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 3usize, l5, l6, host)?;
        'blk_1: {
            if s_i32_0 != 0 {
                return Err(WasmTrap::Unreachable);
            } else {
            }
        }
        l7 = l0;
        l8 = l4;
        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l7, l8, host)?;
        l9 = s_i32_0;
        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l9, host)?;
        l10 = s_i32_0;
        l11 = l4;
        l12 = 1i64;
        s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l11, l12, host)?;
        l13 = s_i64_0;
        l14 = l10;
        l15 = 517i32;
        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l14, l15, host)?;
        'blk_2: {
            if s_i32_0 != 0 {
                s_i32_0 = 1i32;
            } else {
                l16 = l10;
                l17 = 518i32;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l16, l17, host)?;
                'blk_3: {
                    if s_i32_0 != 0 {
                        s_i32_0 = 1i32;
                    } else {
                        l18 = l10;
                        l19 = 2451i32;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l18, l19, host)?;
                        'blk_4: {
                            if s_i32_0 != 0 {
                                s_i32_0 = 1i32;
                            } else {
                                l20 = l10;
                                l21 = 2452i32;
                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l20, l21, host)?;
                                'blk_5: {
                                    if s_i32_0 != 0 {
                                        s_i32_0 = 1i32;
                                    } else {
                                        l22 = l10;
                                        l23 = 2454i32;
                                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l22, l23, host)?;
                                        'blk_6: {
                                            if s_i32_0 != 0 {
                                                s_i32_0 = 1i32;
                                            } else {
                                                l24 = l10;
                                                l25 = 2455i32;
                                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l24, l25, host)?;
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
        'blk_7: {
            if s_i32_0 != 0 {
                l26 = l13;
                return Ok(ctb_wasm_substitutes_dispatch::TailStep_i64::Done(l26));
            } else {
            }
        }
        l27 = l10;
        l28 = 6i32;
        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l27, l28, host)?;
        'blk_8: {
            if s_i32_0 != 0 {
                l29 = l0;
                l30 = l4;
                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 8usize, l29, l30, host)?;
                l31 = s_i32_0;
                s_i32_0 = ops::i32_load8_u(vm, 0, l31, 0u32)?;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_0, host)?;
                'blk_9: {
                    if s_i32_0 != 0 {
                        return Err(WasmTrap::Unreachable);
                    } else {
                    }
                }
                s_i64_0 = ops::i64_load(vm, 0, l31, 16u32)?;
                l32 = s_i64_0;
                return Ok(ctb_wasm_substitutes_dispatch::TailStep_i64::Done(l32));
            } else {
            }
        }
        l33 = l10;
        l34 = 203i32;
        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l33, l34, host)?;
        'blk_10: {
            if s_i32_0 != 0 {
                l35 = l0;
                l36 = l4;
                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 10usize, l35, l36, host)?;
                l37 = s_i32_0;
                s_i32_0 = ops::i32_load8_u(vm, 0, l37, 0u32)?;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_0, host)?;
                'blk_11: {
                    if s_i32_0 != 0 {
                        return Err(WasmTrap::Unreachable);
                    } else {
                    }
                }
                s_i64_0 = ops::i64_load(vm, 0, l37, 8u32)?;
                l38 = s_i64_0;
                return Ok(ctb_wasm_substitutes_dispatch::TailStep_i64::Done(l38));
            } else {
            }
        }
        l39 = l10;
        l40 = 2578i32;
        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l39, l40, host)?;
        'blk_12: {
            if s_i32_0 != 0 {
                l41 = l0;
                l42 = l13;
                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 11usize, l41, l42, host)?;
                l43 = s_i32_0;
                s_i64_0 = ops::i64_load(vm, 0, l43, 8u32)?;
                l44 = s_i64_0;
                'blk_13: {
                    'blk_14: loop {
                        vm.deduct_1(host)?;
                        if ops::i32_eqz(1i32) != 0 {
                            break 'blk_13;
                        }
                        l45 = l0;
                        l46 = l44;
                        s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l45, l46, host)?;
                        l44 = s_i64_0;
                        l47 = l44;
                        s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 2usize, l0, host)?;
                        l48 = s_i64_0;
                        s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 3usize, l47, l48, host)?;
                        'blk_15: {
                            if s_i32_0 != 0 {
                                return Err(WasmTrap::Unreachable);
                            } else {
                            }
                        }
                        l49 = l0;
                        l50 = l44;
                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l49, l50, host)?;
                        l51 = s_i32_0;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l51, host)?;
                        l52 = s_i32_0;
                        l53 = 2579i32;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l52, l53, host)?;
                        'blk_16: {
                            if s_i32_0 != 0 {
                                l54 = l44;
                                l55 = 1i64;
                                s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l54, l55, host)?;
                                l56 = s_i64_0;
                                return Ok(ctb_wasm_substitutes_dispatch::TailStep_i64::Done(l56));
                            } else {
                                l57 = l0;
                                l58 = l44;
                                vm.enter_call()?;
                                let __call_res = Self::f_12a5eba83aff(vm, dispatch, g_map, c_map, l57, l58, host);
                                vm.exit_call();
                                s_i64_0 = __call_res?;
                                l44 = s_i64_0;
                            }
                        }
                        continue 'blk_14;
                        break 'blk_14;
                    }
                }
                l59 = l44;
                return Ok(ctb_wasm_substitutes_dispatch::TailStep_i64::Done(l59));
            } else {
            }
        }
        l60 = l10;
        l61 = 2215i32;
        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l60, l61, host)?;
        'blk_17: {
            if s_i32_0 != 0 {
                l62 = l0;
                l63 = l13;
                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 12usize, l62, l63, host)?;
                l64 = s_i32_0;
                s_i64_0 = ops::i64_load(vm, 0, l64, 0u32)?;
                l65 = s_i64_0;
                s_i64_0 = ops::i64_load(vm, 0, l64, 8u32)?;
                l66 = s_i64_0;
                l67 = 0i64;
                'blk_18: {
                    'blk_19: loop {
                        vm.deduct_1(host)?;
                        l68 = l67;
                        l69 = l65;
                        s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 13usize, l68, l69, host)?;
                        'blk_20: {
                            if s_i32_0 != 0 {
                                l70 = l0;
                                l71 = l66;
                                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 14usize, l70, l71, host)?;
                            } else {
                                s_i32_0 = 0i32;
                            }
                        }
                        if ops::i32_eqz(s_i32_0) != 0 {
                            break 'blk_18;
                        }
                        l72 = l0;
                        l73 = l66;
                        s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 15usize, l72, l73, host)?;
                        l66 = s_i64_0;
                        l74 = l67;
                        l75 = 1i64;
                        s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l74, l75, host)?;
                        l67 = s_i64_0;
                        continue 'blk_19;
                        break 'blk_19;
                    }
                }
                l76 = 0i64;
                'blk_21: {
                    'blk_22: loop {
                        vm.deduct_1(host)?;
                        l77 = l76;
                        l78 = l65;
                        s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 13usize, l77, l78, host)?;
                        if ops::i32_eqz(s_i32_0) != 0 {
                            break 'blk_21;
                        }
                        l79 = l76;
                        l80 = 0i64;
                        s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 16usize, l79, l80, host)?;
                        'blk_23: {
                            if s_i32_0 != 0 {
                                l81 = l0;
                                l82 = l66;
                                l83 = 312i32;
                                s_i64_0 = dispatch.call_p_i32_i64_i32_ret_i64(vm, c_map, 17usize, l81, l82, l83, host)?;
                                l66 = s_i64_0;
                            } else {
                            }
                        }
                        l84 = l0;
                        l85 = l66;
                        vm.enter_call()?;
                        let __call_res = Self::f_12a5eba83aff(vm, dispatch, g_map, c_map, l84, l85, host);
                        vm.exit_call();
                        s_i64_0 = __call_res?;
                        l66 = s_i64_0;
                        l86 = l76;
                        l87 = 1i64;
                        s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l86, l87, host)?;
                        l76 = s_i64_0;
                        continue 'blk_22;
                        break 'blk_22;
                    }
                }
                l88 = l0;
                l89 = l66;
                l90 = 2216i32;
                let __t0 = l88;
                let __t1 = l89;
                let __t2 = l90;
                return dispatch.tail_step_p_i32_i64_i32_ret_i64(c_map, 17usize, __t0, __t1, __t2);
            } else {
            }
        }
        l91 = l10;
        l92 = 2219i32;
        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l91, l92, host)?;
        'blk_24: {
            if s_i32_0 != 0 {
                l93 = l0;
                l94 = l13;
                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 18usize, l93, l94, host)?;
                l95 = s_i32_0;
                s_i64_0 = ops::i64_load(vm, 0, l95, 8u32)?;
                l96 = s_i64_0;
                'blk_25: {
                    'blk_26: loop {
                        vm.deduct_1(host)?;
                        if ops::i32_eqz(1i32) != 0 {
                            break 'blk_25;
                        }
                        l97 = l0;
                        l98 = l96;
                        s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l97, l98, host)?;
                        l96 = s_i64_0;
                        l99 = l96;
                        s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 2usize, l0, host)?;
                        l100 = s_i64_0;
                        s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 3usize, l99, l100, host)?;
                        'blk_27: {
                            if s_i32_0 != 0 {
                                return Err(WasmTrap::Unreachable);
                            } else {
                            }
                        }
                        l101 = l0;
                        l102 = l96;
                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l101, l102, host)?;
                        l103 = s_i32_0;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l103, host)?;
                        l104 = s_i32_0;
                        l105 = 2220i32;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l104, l105, host)?;
                        'blk_28: {
                            if s_i32_0 != 0 {
                                l106 = l96;
                                l107 = 1i64;
                                s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l106, l107, host)?;
                                l108 = s_i64_0;
                                return Ok(ctb_wasm_substitutes_dispatch::TailStep_i64::Done(l108));
                            } else {
                                l109 = l0;
                                l110 = l96;
                                vm.enter_call()?;
                                let __call_res = Self::f_12a5eba83aff(vm, dispatch, g_map, c_map, l109, l110, host);
                                vm.exit_call();
                                s_i64_0 = __call_res?;
                                l96 = s_i64_0;
                            }
                        }
                        continue 'blk_26;
                        break 'blk_26;
                    }
                }
                l111 = l96;
                return Ok(ctb_wasm_substitutes_dispatch::TailStep_i64::Done(l111));
            } else {
            }
        }
        l112 = l10;
        l113 = 2547i32;
        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l112, l113, host)?;
        'blk_29: {
            if s_i32_0 != 0 {
                l114 = l0;
                l115 = l13;
                vm.enter_call()?;
                let __call_res = Self::f_12a5eba83aff(vm, dispatch, g_map, c_map, l114, l115, host);
                vm.exit_call();
                s_i64_0 = __call_res?;
                l116 = s_i64_0;
                l117 = l0;
                l118 = l116;
                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 12usize, l117, l118, host)?;
                l119 = s_i32_0;
                s_i64_0 = ops::i64_load(vm, 0, l119, 8u32)?;
                l120 = s_i64_0;
                vm.deduct_1(host)?;
                return Ok(ctb_wasm_substitutes_dispatch::TailStep_i64::Done(l120));
            } else {
            }
        }
        l121 = l10;
        l122 = 2548i32;
        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l121, l122, host)?;
        'blk_30: {
            if s_i32_0 != 0 {
                l123 = l0;
                l124 = l13;
                vm.enter_call()?;
                let __call_res = Self::f_12a5eba83aff(vm, dispatch, g_map, c_map, l123, l124, host);
                vm.exit_call();
                s_i64_0 = __call_res?;
                l125 = s_i64_0;
                l126 = l0;
                l127 = l125;
                vm.deduct_1(host)?;
                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 12usize, l126, l127, host)?;
                l128 = s_i32_0;
                l129 = l0;
                s_i64_0 = ops::i64_load(vm, 0, l128, 8u32)?;
                l130 = s_i64_0;
                let __t3 = l129;
                let __t4 = l130;
                l0 = __t3;
                l1 = __t4;
                continue 'self_tail;
            } else {
            }
        }
        l131 = l10;
        l132 = 2580i32;
        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l131, l132, host)?;
        'blk_31: {
            if s_i32_0 != 0 {
                l133 = l0;
                l134 = l13;
                vm.deduct_1(host)?;
                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 11usize, l133, l134, host)?;
                l135 = s_i32_0;
                l136 = l0;
                s_i64_0 = ops::i64_load(vm, 0, l135, 8u32)?;
                l137 = s_i64_0;
                let __t5 = l136;
                let __t6 = l137;
                l0 = __t5;
                l1 = __t6;
                continue 'self_tail;
            } else {
            }
        }
        l138 = l10;
        l139 = 2202i32;
        vm.deduct_1(host)?;
        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l138, l139, host)?;
        'blk_32: {
            if s_i32_0 != 0 {
                l141 = l0;
                l142 = l13;
                s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l141, l142, host)?;
                l140 = s_i64_0;
                l143 = l140;
                s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 2usize, l0, host)?;
                l144 = s_i64_0;
                s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 13usize, l143, l144, host)?;
                'blk_33: {
                    if s_i32_0 != 0 {
                        l145 = l0;
                        l146 = l140;
                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l145, l146, host)?;
                        l147 = s_i32_0;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l147, host)?;
                        l148 = s_i32_0;
                        l149 = 316i32;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l148, l149, host)?;
                    } else {
                        s_i32_0 = 0i32;
                    }
                }
                'blk_34: {
                    if s_i32_0 != 0 {
                        l150 = l140;
                        l151 = 1i64;
                        s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l150, l151, host)?;
                        l140 = s_i64_0;
                    } else {
                        l152 = l0;
                        l153 = l140;
                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 11usize, l152, l153, host)?;
                        l154 = s_i32_0;
                        s_i64_0 = ops::i64_load(vm, 0, l154, 8u32)?;
                        l140 = s_i64_0;
                    }
                }
                l155 = l0;
                l156 = l140;
                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 18usize, l155, l156, host)?;
                l157 = s_i32_0;
                s_i64_0 = ops::i64_load(vm, 0, l157, 8u32)?;
                l158 = s_i64_0;
                return Ok(ctb_wasm_substitutes_dispatch::TailStep_i64::Done(l158));
            } else {
            }
        }
        l159 = l10;
        l160 = 2198i32;
        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l159, l160, host)?;
        'blk_35: {
            if s_i32_0 != 0 {
                l161 = l0;
                l162 = l13;
                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 11usize, l161, l162, host)?;
                l163 = s_i32_0;
                l164 = l0;
                s_i64_0 = ops::i64_load(vm, 0, l163, 8u32)?;
                l165 = s_i64_0;
                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 19usize, l164, l165, host)?;
                l166 = s_i32_0;
                l168 = l0;
                s_i64_0 = ops::i64_load(vm, 0, l166, 8u32)?;
                l169 = s_i64_0;
                s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l168, l169, host)?;
                l167 = s_i64_0;
                l170 = l167;
                s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 2usize, l0, host)?;
                l171 = s_i64_0;
                s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 13usize, l170, l171, host)?;
                'blk_36: {
                    if s_i32_0 != 0 {
                        l172 = l0;
                        l173 = l167;
                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l172, l173, host)?;
                        l174 = s_i32_0;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l174, host)?;
                        l175 = s_i32_0;
                        l176 = 316i32;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l175, l176, host)?;
                    } else {
                        s_i32_0 = 0i32;
                    }
                }
                'blk_37: {
                    if s_i32_0 != 0 {
                        l177 = l167;
                        l178 = 1i64;
                        s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l177, l178, host)?;
                        l179 = s_i64_0;
                        return Ok(ctb_wasm_substitutes_dispatch::TailStep_i64::Done(l179));
                    } else {
                        l180 = l0;
                        l181 = l167;
                        let __t7 = l180;
                        let __t8 = l181;
                        l0 = __t7;
                        l1 = __t8;
                        continue 'self_tail;
                    }
                }
                return Err(WasmTrap::Unreachable);
            } else {
            }
        }
        l182 = l10;
        l183 = 2199i32;
        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l182, l183, host)?;
        'blk_38: {
            if s_i32_0 != 0 {
                l184 = l0;
                l185 = l13;
                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 20usize, l184, l185, host)?;
                l186 = s_i32_0;
                l187 = l0;
                s_i64_0 = ops::i64_load(vm, 0, l186, 8u32)?;
                l188 = s_i64_0;
                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 11usize, l187, l188, host)?;
                l189 = s_i32_0;
                l190 = l0;
                s_i64_0 = ops::i64_load(vm, 0, l189, 8u32)?;
                l191 = s_i64_0;
                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 19usize, l190, l191, host)?;
                l192 = s_i32_0;
                l193 = l0;
                s_i64_0 = ops::i64_load(vm, 0, l192, 8u32)?;
                l194 = s_i64_0;
                let __t9 = l193;
                let __t10 = l194;
                l0 = __t9;
                l1 = __t10;
                continue 'self_tail;
            } else {
            }
        }
        l195 = l10;
        l196 = 2201i32;
        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l195, l196, host)?;
        'blk_39: {
            if s_i32_0 != 0 {
                l198 = l0;
                l199 = l13;
                s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l198, l199, host)?;
                l197 = s_i64_0;
                l200 = l197;
                s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 2usize, l0, host)?;
                l201 = s_i64_0;
                s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 13usize, l200, l201, host)?;
                'blk_40: {
                    if s_i32_0 != 0 {
                        l202 = l0;
                        l203 = l197;
                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l202, l203, host)?;
                        l204 = s_i32_0;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l204, host)?;
                        l205 = s_i32_0;
                        l206 = 316i32;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l205, l206, host)?;
                    } else {
                        s_i32_0 = 0i32;
                    }
                }
                'blk_41: {
                    if s_i32_0 != 0 {
                        l207 = l197;
                        l208 = 1i64;
                        s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l207, l208, host)?;
                        l197 = s_i64_0;
                    } else {
                        l209 = l0;
                        l210 = l197;
                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 11usize, l209, l210, host)?;
                        l211 = s_i32_0;
                        s_i64_0 = ops::i64_load(vm, 0, l211, 8u32)?;
                        l197 = s_i64_0;
                    }
                }
                l212 = l0;
                l213 = l197;
                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 19usize, l212, l213, host)?;
                l214 = s_i32_0;
                l215 = l0;
                s_i64_0 = ops::i64_load(vm, 0, l214, 8u32)?;
                l216 = s_i64_0;
                let __t11 = l215;
                let __t12 = l216;
                l0 = __t11;
                l1 = __t12;
                continue 'self_tail;
            } else {
            }
        }
        l217 = l10;
        l218 = 2203i32;
        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l217, l218, host)?;
        'blk_42: {
            if s_i32_0 != 0 {
                l219 = l0;
                l220 = l4;
                vm.deduct_1(host)?;
                let __t13 = l219;
                let __t14 = l220;
                return dispatch.tail_step_p_i32_i64_ret_i64(c_map, 21usize, __t13, __t14);
            } else {
            }
        }
        l221 = l10;
        l222 = 2211i32;
        vm.deduct_1(host)?;
        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l221, l222, host)?;
        'blk_43: {
            if s_i32_0 != 0 {
                l223 = l0;
                l224 = l13;
                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 18usize, l223, l224, host)?;
                l225 = s_i32_0;
                s_i64_0 = ops::i64_load(vm, 0, l225, 8u32)?;
                l226 = s_i64_0;
                'blk_44: {
                    'blk_45: loop {
                        vm.deduct_1(host)?;
                        if ops::i32_eqz(1i32) != 0 {
                            break 'blk_44;
                        }
                        l227 = l0;
                        l228 = l226;
                        s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l227, l228, host)?;
                        l226 = s_i64_0;
                        l229 = l226;
                        s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 2usize, l0, host)?;
                        l230 = s_i64_0;
                        s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 3usize, l229, l230, host)?;
                        'blk_46: {
                            if s_i32_0 != 0 {
                                return Err(WasmTrap::Unreachable);
                            } else {
                            }
                        }
                        l231 = l0;
                        l232 = l226;
                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l231, l232, host)?;
                        l233 = s_i32_0;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l233, host)?;
                        l234 = s_i32_0;
                        l235 = 2212i32;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l234, l235, host)?;
                        'blk_47: {
                            if s_i32_0 != 0 {
                                l236 = l226;
                                l237 = 1i64;
                                s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l236, l237, host)?;
                                l238 = s_i64_0;
                                return Ok(ctb_wasm_substitutes_dispatch::TailStep_i64::Done(l238));
                            } else {
                                l239 = l0;
                                l240 = l226;
                                vm.enter_call()?;
                                let __call_res = Self::f_12a5eba83aff(vm, dispatch, g_map, c_map, l239, l240, host);
                                vm.exit_call();
                                s_i64_0 = __call_res?;
                                l226 = s_i64_0;
                            }
                        }
                        continue 'blk_45;
                        break 'blk_45;
                    }
                }
                l241 = l226;
                return Ok(ctb_wasm_substitutes_dispatch::TailStep_i64::Done(l241));
            } else {
            }
        }
        l242 = l10;
        l243 = 2213i32;
        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l242, l243, host)?;
        'blk_48: {
            if s_i32_0 != 0 {
                l244 = l13;
                'blk_49: {
                    'blk_50: loop {
                        vm.deduct_1(host)?;
                        if ops::i32_eqz(1i32) != 0 {
                            break 'blk_49;
                        }
                        l245 = l0;
                        l246 = l244;
                        s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l245, l246, host)?;
                        l244 = s_i64_0;
                        l247 = l244;
                        s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 2usize, l0, host)?;
                        l248 = s_i64_0;
                        s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 3usize, l247, l248, host)?;
                        'blk_51: {
                            if s_i32_0 != 0 {
                                return Err(WasmTrap::Unreachable);
                            } else {
                            }
                        }
                        l249 = l0;
                        l250 = l244;
                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l249, l250, host)?;
                        l251 = s_i32_0;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l251, host)?;
                        l252 = s_i32_0;
                        l253 = 2214i32;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l252, l253, host)?;
                        'blk_52: {
                            if s_i32_0 != 0 {
                                l254 = l244;
                                l255 = 1i64;
                                s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l254, l255, host)?;
                                l256 = s_i64_0;
                                return Ok(ctb_wasm_substitutes_dispatch::TailStep_i64::Done(l256));
                            } else {
                                l257 = l0;
                                l258 = l244;
                                vm.enter_call()?;
                                let __call_res = Self::f_12a5eba83aff(vm, dispatch, g_map, c_map, l257, l258, host);
                                vm.exit_call();
                                s_i64_0 = __call_res?;
                                l244 = s_i64_0;
                            }
                        }
                        continue 'blk_50;
                        break 'blk_50;
                    }
                }
                l259 = l244;
                return Ok(ctb_wasm_substitutes_dispatch::TailStep_i64::Done(l259));
            } else {
            }
        }
        l260 = l10;
        l261 = 2448i32;
        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l260, l261, host)?;
        'blk_53: {
            if s_i32_0 != 0 {
                l262 = l0;
                l263 = l0;
                l264 = l0;
                l265 = l13;
                vm.enter_call()?;
                let __call_res = Self::f_12a5eba83aff(vm, dispatch, g_map, c_map, l264, l265, host);
                vm.exit_call();
                s_i64_0 = __call_res?;
                l266 = s_i64_0;
                vm.enter_call()?;
                let __call_res = Self::f_12a5eba83aff(vm, dispatch, g_map, c_map, l263, l266, host);
                vm.exit_call();
                s_i64_0 = __call_res?;
                l267 = s_i64_0;
                let __t15 = l262;
                let __t16 = l267;
                l0 = __t15;
                l1 = __t16;
                continue 'self_tail;
            } else {
            }
        }
        l268 = l10;
        l269 = 2449i32;
        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l268, l269, host)?;
        'blk_54: {
            if s_i32_0 != 0 {
                l270 = l0;
                l271 = l0;
                l272 = l13;
                vm.enter_call()?;
                let __call_res = Self::f_12a5eba83aff(vm, dispatch, g_map, c_map, l271, l272, host);
                vm.exit_call();
                s_i64_0 = __call_res?;
                l273 = s_i64_0;
                let __t17 = l270;
                let __t18 = l273;
                l0 = __t17;
                l1 = __t18;
                continue 'self_tail;
            } else {
            }
        }
        l274 = l10;
        l275 = 2450i32;
        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l274, l275, host)?;
        'blk_55: {
            if s_i32_0 != 0 {
                l276 = l0;
                l277 = l13;
                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 11usize, l276, l277, host)?;
                l278 = s_i32_0;
                l279 = l0;
                s_i64_0 = ops::i64_load(vm, 0, l278, 8u32)?;
                l280 = s_i64_0;
                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 19usize, l279, l280, host)?;
                l281 = s_i32_0;
                l282 = l0;
                l283 = l0;
                s_i64_0 = ops::i64_load(vm, 0, l281, 8u32)?;
                l284 = s_i64_0;
                vm.enter_call()?;
                let __call_res = Self::f_12a5eba83aff(vm, dispatch, g_map, c_map, l283, l284, host);
                vm.exit_call();
                s_i64_0 = __call_res?;
                l285 = s_i64_0;
                let __t19 = l282;
                let __t20 = l285;
                l0 = __t19;
                l1 = __t20;
                continue 'self_tail;
            } else {
            }
        }
        l286 = l10;
        l287 = 2453i32;
        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l286, l287, host)?;
        'blk_56: {
            if s_i32_0 != 0 {
                l289 = l0;
                l290 = l13;
                s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l289, l290, host)?;
                l288 = s_i64_0;
                l291 = l288;
                s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 2usize, l0, host)?;
                l292 = s_i64_0;
                s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 13usize, l291, l292, host)?;
                'blk_57: {
                    if s_i32_0 != 0 {
                        l293 = l0;
                        l294 = l288;
                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l293, l294, host)?;
                        l295 = s_i32_0;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l295, host)?;
                        l296 = s_i32_0;
                        l297 = 316i32;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l296, l297, host)?;
                    } else {
                        s_i32_0 = 0i32;
                    }
                }
                'blk_58: {
                    if s_i32_0 != 0 {
                        l298 = l288;
                        l299 = 1i64;
                        s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l298, l299, host)?;
                        l300 = s_i64_0;
                        return Ok(ctb_wasm_substitutes_dispatch::TailStep_i64::Done(l300));
                    } else {
                        l301 = l0;
                        l302 = l288;
                        let __t21 = l301;
                        let __t22 = l302;
                        l0 = __t21;
                        l1 = __t22;
                        continue 'self_tail;
                    }
                }
                return Err(WasmTrap::Unreachable);
            } else {
            }
        }
        l303 = l10;
        l304 = 2541i32;
        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l303, l304, host)?;
        'blk_59: {
            if s_i32_0 != 0 {
                s_i32_0 = 1i32;
            } else {
                l305 = l10;
                l306 = 2542i32;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l305, l306, host)?;
            }
        }
        'blk_60: {
            if s_i32_0 != 0 {
                l307 = l0;
                l308 = l13;
                vm.enter_call()?;
                let __call_res = Self::f_12a5eba83aff(vm, dispatch, g_map, c_map, l307, l308, host);
                vm.exit_call();
                s_i64_0 = __call_res?;
                l309 = s_i64_0;
                l310 = l0;
                l311 = l309;
                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 11usize, l310, l311, host)?;
                l312 = s_i32_0;
                s_i64_0 = ops::i64_load(vm, 0, l312, 8u32)?;
                l313 = s_i64_0;
                return Ok(ctb_wasm_substitutes_dispatch::TailStep_i64::Done(l313));
            } else {
            }
        }
        l314 = l10;
        l315 = 2517i32;
        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l314, l315, host)?;
        'blk_61: {
            if s_i32_0 != 0 {
                s_i32_0 = 1i32;
            } else {
                l316 = l10;
                l317 = 2524i32;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l316, l317, host)?;
                'blk_62: {
                    if s_i32_0 != 0 {
                        s_i32_0 = 1i32;
                    } else {
                        l318 = l10;
                        l319 = 2529i32;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 22usize, l318, l319, host)?;
                        'blk_63: {
                            if s_i32_0 != 0 {
                                l320 = l10;
                                l321 = 2532i32;
                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 23usize, l320, l321, host)?;
                            } else {
                                s_i32_0 = 0i32;
                            }
                        }
                        'blk_64: {
                            if s_i32_0 != 0 {
                                s_i32_0 = 1i32;
                            } else {
                                l322 = l10;
                                l323 = 2543i32;
                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l322, l323, host)?;
                                'blk_65: {
                                    if s_i32_0 != 0 {
                                        s_i32_0 = 1i32;
                                    } else {
                                        l324 = l10;
                                        l325 = 2585i32;
                                        vm.deduct_1(host)?;
                                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l324, l325, host)?;
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
        'blk_66: {
            if s_i32_0 != 0 {
                l326 = l0;
                vm.deduct_1(host)?;
                l327 = l13;
                let __t23 = l326;
                let __t24 = l327;
                l0 = __t23;
                l1 = __t24;
                continue 'self_tail;
            } else {
            }
        }
        l328 = l10;
        vm.deduct_1(host)?;
        l329 = 2512i32;
        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 22usize, l328, l329, host)?;
        'blk_67: {
            if s_i32_0 != 0 {
                l330 = l10;
                l331 = 2516i32;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 23usize, l330, l331, host)?;
            } else {
                s_i32_0 = 0i32;
            }
        }
        'blk_68: {
            if s_i32_0 != 0 {
                s_i32_0 = 1i32;
            } else {
                l332 = l10;
                l333 = 2518i32;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 22usize, l332, l333, host)?;
                'blk_69: {
                    if s_i32_0 != 0 {
                        l334 = l10;
                        l335 = 2523i32;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 23usize, l334, l335, host)?;
                    } else {
                        s_i32_0 = 0i32;
                    }
                }
                'blk_70: {
                    if s_i32_0 != 0 {
                        s_i32_0 = 1i32;
                    } else {
                        l336 = l10;
                        l337 = 2525i32;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 22usize, l336, l337, host)?;
                        'blk_71: {
                            if s_i32_0 != 0 {
                                l338 = l10;
                                l339 = 2528i32;
                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 23usize, l338, l339, host)?;
                            } else {
                                s_i32_0 = 0i32;
                            }
                        }
                        'blk_72: {
                            if s_i32_0 != 0 {
                                s_i32_0 = 1i32;
                            } else {
                                l340 = l10;
                                l341 = 2533i32;
                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 22usize, l340, l341, host)?;
                                'blk_73: {
                                    if s_i32_0 != 0 {
                                        l342 = l10;
                                        l343 = 2540i32;
                                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 23usize, l342, l343, host)?;
                                    } else {
                                        s_i32_0 = 0i32;
                                    }
                                }
                                'blk_74: {
                                    if s_i32_0 != 0 {
                                        s_i32_0 = 1i32;
                                    } else {
                                        l344 = l10;
                                        l345 = 2544i32;
                                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l344, l345, host)?;
                                        'blk_75: {
                                            if s_i32_0 != 0 {
                                                s_i32_0 = 1i32;
                                            } else {
                                                l346 = l10;
                                                l347 = 2546i32;
                                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l346, l347, host)?;
                                                'blk_76: {
                                                    if s_i32_0 != 0 {
                                                        s_i32_0 = 1i32;
                                                    } else {
                                                        l348 = l10;
                                                        l349 = 2581i32;
                                                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 22usize, l348, l349, host)?;
                                                        'blk_77: {
                                                            if s_i32_0 != 0 {
                                                                l350 = l10;
                                                                l351 = 2583i32;
                                                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 23usize, l350, l351, host)?;
                                                            } else {
                                                                s_i32_0 = 0i32;
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
        'blk_78: {
            if s_i32_0 != 0 {
                l352 = l0;
                l353 = l0;
                l354 = l13;
                vm.enter_call()?;
                let __call_res = Self::f_12a5eba83aff(vm, dispatch, g_map, c_map, l353, l354, host);
                vm.exit_call();
                s_i64_0 = __call_res?;
                l355 = s_i64_0;
                let __t25 = l352;
                let __t26 = l355;
                l0 = __t25;
                l1 = __t26;
                continue 'self_tail;
            } else {
            }
        }
        l356 = l10;
        l357 = 2545i32;
        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l356, l357, host)?;
        'blk_79: {
            if s_i32_0 != 0 {
                s_i32_0 = 1i32;
            } else {
                l358 = l10;
                l359 = 2584i32;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l358, l359, host)?;
            }
        }
        'blk_80: {
            if s_i32_0 != 0 {
                l360 = l0;
                l361 = l0;
                l362 = l0;
                l363 = l13;
                vm.enter_call()?;
                let __call_res = Self::f_12a5eba83aff(vm, dispatch, g_map, c_map, l362, l363, host);
                vm.exit_call();
                s_i64_0 = __call_res?;
                l364 = s_i64_0;
                vm.enter_call()?;
                let __call_res = Self::f_12a5eba83aff(vm, dispatch, g_map, c_map, l361, l364, host);
                vm.exit_call();
                s_i64_0 = __call_res?;
                l365 = s_i64_0;
                let __t27 = l360;
                let __t28 = l365;
                l0 = __t27;
                l1 = __t28;
                continue 'self_tail;
            } else {
            }
        }
        return Err(WasmTrap::Unreachable);
        return Err(WasmTrap::Unreachable);
    }
    }

    #[inline(never)]
    pub fn f_12a5eba83aff(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap> {
        let step = Self::f_12a5eba83aff_step(vm, dispatch, g_map, c_map, p0, p1, host)?;
        dispatch.trampoline_i64(vm, step, host)
    }

    #[inline(never)]
    pub fn f_3794284d0240(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = 0i64;
    let mut l3: i32 = 0i32;
    let mut l4: i64 = 0i64;
    let mut l5: i32 = 0i32;
    let mut l6: i64 = 0i64;
    let mut l7: i64 = 0i64;
    let mut l8: i64 = 0i64;
    let mut l9: i32 = 0i32;
    let mut l10: i64 = 0i64;
    let mut l11: i64 = 0i64;
    let mut l12: i64 = 0i64;
    let mut l13: i32 = 0i32;
    let mut l14: i64 = 0i64;
    let mut l15: i32 = 0i32;
    let mut l16: i32 = 0i32;
    let mut l17: i32 = 0i32;
    let mut l18: i32 = 0i32;
    let mut l19: i64 = 0i64;
    let mut l20: i64 = 0i64;
    let mut l21: i32 = 0i32;
    let mut l22: i32 = 0i32;
    let mut l23: i64 = 0i64;
    let mut l24: i64 = 0i64;
    let mut l25: i32 = 0i32;
    let mut l26: i32 = 0i32;
    let mut l27: i64 = 0i64;
    let mut l28: i64 = 0i64;
    let mut l29: i64 = 0i64;
    let mut l30: i64 = 0i64;
    let mut l31: i64 = 0i64;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l3 = l0;
    l4 = l1;
    l5 = 2203i32;
    s_i64_0 = dispatch.call_p_i32_i64_i32_ret_i64(vm, c_map, 1usize, l3, l4, l5, host)?;
    l2 = s_i64_0;
    l6 = 1i64;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            l7 = l6;
            l8 = 0i64;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, l7, l8, host)?;
            if ops::i32_eqz(s_i32_0) != 0 {
                break 'blk_1;
            }
            l9 = l0;
            l10 = l2;
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 3usize, l9, l10, host)?;
            l2 = s_i64_0;
            l11 = l2;
            s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 4usize, l0, host)?;
            l12 = s_i64_0;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 5usize, l11, l12, host)?;
            'blk_3: {
                if s_i32_0 != 0 {
                    return Err(WasmTrap::Unreachable);
                } else {
                }
            }
            l13 = l0;
            l14 = l2;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l13, l14, host)?;
            l15 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l15, host)?;
            l16 = s_i32_0;
            l17 = l16;
            l18 = 255i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l17, l18, host)?;
            'blk_4: {
                if s_i32_0 != 0 {
                    l19 = l2;
                    l20 = 2i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 9usize, l19, l20, host)?;
                    l2 = s_i64_0;
                } else {
                    l21 = l16;
                    l22 = 2203i32;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l21, l22, host)?;
                    'blk_5: {
                        if s_i32_0 != 0 {
                            l23 = l6;
                            l24 = 1i64;
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 9usize, l23, l24, host)?;
                            l6 = s_i64_0;
                        } else {
                            l25 = l16;
                            l26 = 2204i32;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l25, l26, host)?;
                            'blk_6: {
                                if s_i32_0 != 0 {
                                    l27 = l6;
                                    l28 = 1i64;
                                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 10usize, l27, l28, host)?;
                                    l6 = s_i64_0;
                                } else {
                                }
                            }
                        }
                    }
                    l29 = l2;
                    l30 = 1i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 9usize, l29, l30, host)?;
                    l2 = s_i64_0;
                }
            }
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l31 = l2;
    return Ok(l31);
    }

    #[inline(never)]
    pub fn f_48759f4dffc7(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = 0i64;
    let mut l3: i32 = 0i32;
    let mut l4: i64 = 0i64;
    let mut l5: i64 = 0i64;
    let mut l6: i64 = 0i64;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut l10: i32 = 0i32;
    let mut l11: i32 = 0i32;
    let mut l12: i32 = 0i32;
    let mut l13: i64 = 0i64;
    let mut l14: i32 = 0i32;
    let mut l15: i32 = 0i32;
    let mut l16: i32 = 0i32;
    let mut l17: i32 = 0i32;
    let mut l18: i64 = 0i64;
    let mut l19: i64 = 0i64;
    let mut l20: i64 = 0i64;
    let mut l21: i32 = 0i32;
    let mut l22: i32 = 0i32;
    let mut l23: i32 = 0i32;
    let mut l24: i64 = 0i64;
    let mut l25: i32 = 0i32;
    let mut l26: i32 = 0i32;
    let mut l27: i32 = 0i32;
    let mut l28: i32 = 0i32;
    let mut l29: i64 = 0i64;
    let mut l30: i64 = 0i64;
    let mut l31: i64 = 0i64;
    let mut l32: i32 = 0i32;
    let mut l33: i64 = 0i64;
    let mut l34: i32 = 0i32;
    let mut l35: i32 = 0i32;
    let mut l36: i32 = 0i32;
    let mut l37: i32 = 0i32;
    let mut l38: i64 = 0i64;
    let mut l39: i64 = 0i64;
    let mut l40: i64 = 0i64;
    let mut l41: i32 = 0i32;
    let mut l42: i32 = 0i32;
    let mut l43: i32 = 0i32;
    let mut l44: i32 = 0i32;
    let mut l45: i32 = 0i32;
    let mut l46: i32 = 0i32;
    let mut l47: i64 = 0i64;
    let mut l48: i64 = 0i64;
    let mut l49: i64 = 0i64;
    let mut l50: i32 = 0i32;
    let mut l51: i64 = 0i64;
    let mut l52: i32 = 0i32;
    let mut l53: i32 = 0i32;
    let mut l54: i32 = 0i32;
    let mut l55: i64 = 0i64;
    let mut l56: i64 = 0i64;
    let mut l57: i32 = 0i32;
    let mut l58: i64 = 0i64;
    let mut l59: i32 = 0i32;
    let mut l60: i32 = 0i32;
    let mut l61: i64 = 0i64;
    let mut l62: i32 = 0i32;
    let mut l63: i32 = 0i32;
    let mut l64: i64 = 0i64;
    let mut l65: i32 = 0i32;
    let mut l66: i32 = 0i32;
    let mut l67: i64 = 0i64;
    let mut l68: i64 = 0i64;
    let mut l69: i32 = 0i32;
    let mut l70: i64 = 0i64;
    let mut l71: i32 = 0i32;
    let mut l72: i32 = 0i32;
    let mut l73: i32 = 0i32;
    let mut l74: i64 = 0i64;
    let mut l75: i64 = 0i64;
    let mut l76: i32 = 0i32;
    let mut l77: i64 = 0i64;
    let mut l78: i32 = 0i32;
    let mut l79: i32 = 0i32;
    let mut l80: i32 = 0i32;
    let mut l81: i32 = 0i32;
    let mut l82: i32 = 0i32;
    let mut l83: i32 = 0i32;
    let mut l84: i32 = 0i32;
    let mut l85: i32 = 0i32;
    let mut l86: i32 = 0i32;
    let mut l87: i32 = 0i32;
    let mut l88: i32 = 0i32;
    let mut l89: i32 = 0i32;
    let mut l90: i64 = 0i64;
    let mut l91: i32 = 0i32;
    let mut l92: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l3 = l0;
    l4 = l1;
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l3, l4, host)?;
    l2 = s_i64_0;
    l5 = l2;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 2usize, l0, host)?;
    l6 = s_i64_0;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 3usize, l5, l6, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            return Err(WasmTrap::Unreachable);
        } else {
        }
    }
    l7 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
    l9 = s_i32_0;
    ops::i32_store(vm, 0, l9, 0u32, ops::i32_add(l9, 16i32))?;
    ops::i32_store(vm, 0, l9, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l9, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l9, 12u32, 1i32)?;
    l8 = l9;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
    l11 = s_i32_0;
    ops::i32_store(vm, 0, l11, 0u32, ops::i32_add(l11, 16i32))?;
    ops::i32_store(vm, 0, l11, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l11, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l11, 12u32, 1i32)?;
    l10 = l11;
    l12 = l0;
    l13 = l2;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l12, l13, host)?;
    l14 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l14, host)?;
    l15 = s_i32_0;
    l16 = 2194i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l15, l16, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            l17 = l0;
            l18 = l2;
            l19 = 1i64;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 8usize, l18, l19, host)?;
            l20 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l17, l20, host)?;
            l21 = s_i32_0;
            l7 = 1i32;
            s_i32_0 = ops::i32_load(vm, 0, l21, 0u32)?;
            l8 = s_i32_0;
            l22 = l8;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l22, host)?;
            l10 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l21, 8u32)?;
            l2 = s_i64_0;
        } else {
            l23 = l0;
            l24 = l2;
            l25 = 316i32;
            s_i64_0 = dispatch.call_p_i32_i64_i32_ret_i64(vm, c_map, 11usize, l23, l24, l25, host)?;
            l2 = s_i64_0;
        }
    }
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 12usize, 4i64, host)?;
    l26 = s_i32_0;
    l27 = 0i32;
    'blk_3: {
        'blk_4: loop {
            vm.deduct_1(host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, l27, host)?;
            if ops::i32_eqz(s_i32_0) != 0 {
                break 'blk_3;
            }
            l28 = l0;
            l29 = l2;
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l28, l29, host)?;
            l2 = s_i64_0;
            l30 = l2;
            s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 2usize, l0, host)?;
            l31 = s_i64_0;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 14usize, l30, l31, host)?;
            'blk_5: {
                if s_i32_0 != 0 {
                    l32 = l0;
                    l33 = l2;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l32, l33, host)?;
                    l34 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l34, host)?;
                    l35 = s_i32_0;
                    l36 = 2195i32;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l35, l36, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_6: {
                if s_i32_0 != 0 {
                    l37 = l0;
                    l38 = l2;
                    l39 = 1i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 8usize, l38, l39, host)?;
                    l40 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l37, l40, host)?;
                    l41 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l41, 0u32)?;
                    l42 = s_i32_0;
                    l43 = l42;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l43, host)?;
                    l44 = s_i32_0;
                    s_i64_0 = ops::i64_load(vm, 0, l41, 8u32)?;
                    l2 = s_i64_0;
                    l45 = 0i32;
                    'blk_7: {
                        'blk_8: loop {
                            vm.deduct_1(host)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, l45, host)?;
                            if ops::i32_eqz(s_i32_0) != 0 {
                                break 'blk_7;
                            }
                            l46 = l0;
                            l47 = l2;
                            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l46, l47, host)?;
                            l2 = s_i64_0;
                            l48 = l2;
                            s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 2usize, l0, host)?;
                            l49 = s_i64_0;
                            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 3usize, l48, l49, host)?;
                            'blk_9: {
                                if s_i32_0 != 0 {
                                    return Err(WasmTrap::Unreachable);
                                } else {
                                }
                            }
                            l50 = l0;
                            l51 = l2;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l50, l51, host)?;
                            l52 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l52, host)?;
                            l53 = s_i32_0;
                            l54 = 2196i32;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l53, l54, host)?;
                            'blk_10: {
                                if s_i32_0 != 0 {
                                    l55 = l2;
                                    l56 = 1i64;
                                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 8usize, l55, l56, host)?;
                                    l2 = s_i64_0;
                                    l45 = 1i32;
                                } else {
                                    l57 = l0;
                                    l58 = l2;
                                    l59 = 2197i32;
                                    s_i64_0 = dispatch.call_p_i32_i64_i32_ret_i64(vm, c_map, 11usize, l57, l58, l59, host)?;
                                    l2 = s_i64_0;
                                    l60 = l0;
                                    l61 = l2;
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 15usize, l60, l61, host)?;
                                    l62 = s_i32_0;
                                    l63 = l0;
                                    s_i64_0 = ops::i64_load(vm, 0, l62, 8u32)?;
                                    l64 = s_i64_0;
                                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l63, l64, host)?;
                                    l2 = s_i64_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                                    l66 = s_i32_0;
                                    ops::i32_store(vm, 0, l66, 0u32, ops::i32_add(l66, 16i32))?;
                                    ops::i32_store(vm, 0, l66, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l66, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l66, 12u32, 1i32)?;
                                    l65 = l66;
                                    l67 = l2;
                                    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 2usize, l0, host)?;
                                    l68 = s_i64_0;
                                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 14usize, l67, l68, host)?;
                                    'blk_11: {
                                        if s_i32_0 != 0 {
                                            l69 = l0;
                                            l70 = l2;
                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l69, l70, host)?;
                                            l71 = s_i32_0;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l71, host)?;
                                            l72 = s_i32_0;
                                            l73 = 316i32;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l72, l73, host)?;
                                        } else {
                                            s_i32_0 = 0i32;
                                        }
                                    }
                                    'blk_12: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = ops::i32_load(vm, 0, l62, 0u32)?;
                                            s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 0u32)?;
                                            'blk_13: {
                                                if s_i32_0 != 0 {
                                                    return Err(WasmTrap::Unreachable);
                                                } else {
                                                }
                                            }
                                            l74 = l2;
                                            l75 = 1i64;
                                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 8usize, l74, l75, host)?;
                                            l2 = s_i64_0;
                                        } else {
                                            l76 = l0;
                                            l77 = l2;
                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 16usize, l76, l77, host)?;
                                            l78 = s_i32_0;
                                            s_i32_0 = ops::i32_load(vm, 0, l78, 0u32)?;
                                            l65 = s_i32_0;
                                            s_i64_0 = ops::i64_load(vm, 0, l78, 8u32)?;
                                            l2 = s_i64_0;
                                        }
                                    }
                                    l79 = l26;
                                    l80 = l42;
                                    l81 = l44;
                                    s_i32_0 = ops::i32_load(vm, 0, l62, 0u32)?;
                                    l82 = s_i32_0;
                                    l83 = l65;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                                    l84 = s_i32_0;
                                    ops::i32_store(vm, 0, l84, 0u32, l80)?;
                                    ops::i32_store(vm, 0, l84, 4u32, l81)?;
                                    ops::i32_store(vm, 0, l84, 8u32, l82)?;
                                    ops::i32_store(vm, 0, l84, 12u32, l83)?;
                                    l85 = l84;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 17usize, l79, l85, host)?;
                                }
                            }
                            continue 'blk_8;
                            break 'blk_8;
                        }
                    }
                } else {
                    l27 = 1i32;
                }
            }
            continue 'blk_4;
            break 'blk_4;
        }
    }
    l86 = l7;
    l87 = l8;
    l88 = l10;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 18usize, l26, host)?;
    l89 = s_i32_0;
    l90 = l2;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 24i32, host)?;
    l91 = s_i32_0;
    ops::i32_store8(vm, 0, l91, 0u32, l86)?;
    ops::i32_store(vm, 0, l91, 4u32, l87)?;
    ops::i32_store(vm, 0, l91, 8u32, l88)?;
    ops::i32_store(vm, 0, l91, 12u32, l89)?;
    ops::i64_store(vm, 0, l91, 16u32, l90)?;
    l92 = l91;
    return Ok(l92);
    }

    #[inline(never)]
    pub fn f_5b7e50fb8b59(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i64 = 0i64;
    let mut l4: i32 = 0i32;
    let mut l5: i64 = 0i64;
    let mut l6: i32 = 0i32;
    let mut l7: i64 = 0i64;
    let mut l8: i32 = 0i32;
    let mut l9: i64 = 0i64;
    let mut l10: i32 = 0i32;
    let mut l11: i32 = 0i32;
    let mut l12: i32 = 0i32;
    let mut l13: i32 = 0i32;
    let mut l14: i32 = 0i32;
    let mut l15: i64 = 0i64;
    let mut l16: i64 = 0i64;
    let mut l17: i64 = 0i64;
    let mut l18: i32 = 0i32;
    let mut l19: i64 = 0i64;
    let mut l20: i32 = 0i32;
    let mut l21: i32 = 0i32;
    let mut l22: i32 = 0i32;
    let mut l23: i32 = 0i32;
    let mut l24: i64 = 0i64;
    let mut l25: i64 = 0i64;
    let mut l26: i32 = 0i32;
    let mut l27: i32 = 0i32;
    let mut l28: i32 = 0i32;
    let mut l29: i64 = 0i64;
    let mut l30: i64 = 0i64;
    let mut l31: i64 = 0i64;
    let mut l32: i32 = 0i32;
    let mut l33: i32 = 0i32;
    let mut l34: i64 = 0i64;
    let mut l35: i32 = 0i32;
    let mut l36: i32 = 0i32;
    let mut l37: i64 = 0i64;
    let mut l38: i32 = 0i32;
    let mut l39: i32 = 0i32;
    let mut l40: i32 = 0i32;
    let mut l41: i32 = 0i32;
    let mut l42: i64 = 0i64;
    let mut l43: i64 = 0i64;
    let mut l44: i64 = 0i64;
    let mut l45: i32 = 0i32;
    let mut l46: i64 = 0i64;
    let mut l47: i32 = 0i32;
    let mut l48: i32 = 0i32;
    let mut l49: i32 = 0i32;
    let mut l50: i64 = 0i64;
    let mut l51: i64 = 0i64;
    let mut l52: i32 = 0i32;
    let mut l53: i64 = 0i64;
    let mut l54: i32 = 0i32;
    let mut l55: i32 = 0i32;
    let mut l56: i32 = 0i32;
    let mut l57: i32 = 0i32;
    let mut l58: i32 = 0i32;
    let mut l59: i32 = 0i32;
    let mut l60: i32 = 0i32;
    let mut l61: i32 = 0i32;
    let mut l62: i32 = 0i32;
    let mut l63: i32 = 0i32;
    let mut l64: i32 = 0i32;
    let mut l65: i32 = 0i32;
    let mut l66: i32 = 0i32;
    let mut l67: i32 = 0i32;
    let mut l68: i32 = 0i32;
    let mut l69: i32 = 0i32;
    let mut l70: i32 = 0i32;
    let mut l71: i32 = 0i32;
    let mut l72: i32 = 0i32;
    let mut l73: i32 = 0i32;
    let mut l74: i32 = 0i32;
    let mut l75: i32 = 0i32;
    let mut l76: i64 = 0i64;
    let mut l77: i64 = 0i64;
    let mut l78: i64 = 0i64;
    let mut l79: i32 = 0i32;
    let mut l80: i32 = 0i32;
    let mut l81: i64 = 0i64;
    let mut l82: i32 = 0i32;
    let mut l83: i32 = 0i32;
    let mut l84: i64 = 0i64;
    let mut l85: i32 = 0i32;
    let mut l86: i32 = 0i32;
    let mut l87: i64 = 0i64;
    let mut l88: i32 = 0i32;
    let mut l89: i32 = 0i32;
    let mut l90: i32 = 0i32;
    let mut l91: i32 = 0i32;
    let mut l92: i32 = 0i32;
    let mut l93: i32 = 0i32;
    let mut l94: i32 = 0i32;
    let mut l95: i32 = 0i32;
    let mut l96: i32 = 0i32;
    let mut l97: i32 = 0i32;
    let mut l98: i32 = 0i32;
    let mut l99: i64 = 0i64;
    let mut l100: i64 = 0i64;
    let mut l101: i64 = 0i64;
    let mut l102: i32 = 0i32;
    let mut l103: i32 = 0i32;
    let mut l104: i64 = 0i64;
    let mut l105: i32 = 0i32;
    let mut l106: i32 = 0i32;
    let mut l107: i64 = 0i64;
    let mut l108: i32 = 0i32;
    let mut l109: i32 = 0i32;
    let mut l110: i64 = 0i64;
    let mut l111: i32 = 0i32;
    let mut l112: i64 = 0i64;
    let mut l113: i32 = 0i32;
    let mut l114: i32 = 0i32;
    let mut l115: i32 = 0i32;
    let mut l116: i64 = 0i64;
    let mut l117: i64 = 0i64;
    let mut l118: i64 = 0i64;
    let mut l119: i32 = 0i32;
    let mut l120: i64 = 0i64;
    let mut l121: i32 = 0i32;
    let mut l122: i32 = 0i32;
    let mut l123: i32 = 0i32;
    let mut l124: i32 = 0i32;
    let mut l125: i64 = 0i64;
    let mut l126: i64 = 0i64;
    let mut l127: i64 = 0i64;
    let mut l128: i32 = 0i32;
    let mut l129: i32 = 0i32;
    let mut l130: i64 = 0i64;
    let mut l131: i32 = 0i32;
    let mut l132: i32 = 0i32;
    let mut l133: i32 = 0i32;
    let mut l134: i32 = 0i32;
    let mut l135: i32 = 0i32;
    let mut l136: i32 = 0i32;
    let mut l137: i32 = 0i32;
    let mut l138: i64 = 0i64;
    let mut l139: i32 = 0i32;
    let mut l140: i32 = 0i32;
    let mut l141: i32 = 0i32;
    let mut l142: i32 = 0i32;
    let mut l143: i32 = 0i32;
    let mut l144: i32 = 0i32;
    let mut l145: i32 = 0i32;
    let mut l146: i32 = 0i32;
    let mut l147: i32 = 0i32;
    let mut l148: i32 = 0i32;
    let mut l149: i32 = 0i32;
    let mut l150: i32 = 0i32;
    let mut l151: i64 = 0i64;
    let mut l152: i64 = 0i64;
    let mut l153: i32 = 0i32;
    let mut l154: i32 = 0i32;
    let mut l155: i32 = 0i32;
    let mut l156: i32 = 0i32;
    let mut l157: i32 = 0i32;
    let mut l158: i32 = 0i32;
    let mut l159: i32 = 0i32;
    let mut l160: i32 = 0i32;
    let mut l161: i32 = 0i32;
    let mut l162: i32 = 0i32;
    let mut l163: i32 = 0i32;
    let mut l164: i32 = 0i32;
    let mut l165: i32 = 0i32;
    let mut l166: i32 = 0i32;
    let mut l167: i32 = 0i32;
    let mut l168: i64 = 0i64;
    let mut l169: i32 = 0i32;
    let mut l170: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l2 = l0;
    l3 = l1;
    l4 = 2192i32;
    s_i64_0 = dispatch.call_p_i32_i64_i32_ret_i64(vm, c_map, 1usize, l2, l3, l4, host)?;
    l5 = s_i64_0;
    l6 = l0;
    l7 = l5;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l6, l7, host)?;
    l8 = s_i32_0;
    s_i64_0 = ops::i64_load(vm, 0, l8, 16u32)?;
    l9 = s_i64_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, 4i64, host)?;
    l10 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, 4i64, host)?;
    l11 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, 8i64, host)?;
    l12 = s_i32_0;
    l13 = 0i32;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l13, host)?;
            if ops::i32_eqz(s_i32_0) != 0 {
                break 'blk_1;
            }
            l14 = l0;
            l15 = l9;
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 5usize, l14, l15, host)?;
            l9 = s_i64_0;
            l16 = l9;
            s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 6usize, l0, host)?;
            l17 = s_i64_0;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 7usize, l16, l17, host)?;
            'blk_3: {
                if s_i32_0 != 0 {
                    return Err(WasmTrap::Unreachable);
                } else {
                }
            }
            l18 = l0;
            l19 = l9;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 8usize, l18, l19, host)?;
            l20 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l20, host)?;
            l21 = s_i32_0;
            l22 = l21;
            l23 = 2193i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l22, l23, host)?;
            'blk_4: {
                if s_i32_0 != 0 {
                    l24 = l9;
                    l25 = 1i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 11usize, l24, l25, host)?;
                    l9 = s_i64_0;
                    l13 = 1i32;
                } else {
                    l26 = l21;
                    l27 = 2217i32;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l26, l27, host)?;
                    'blk_5: {
                        if s_i32_0 != 0 {
                            l28 = l0;
                            l29 = l9;
                            l30 = 1i64;
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 11usize, l29, l30, host)?;
                            l31 = s_i64_0;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 12usize, l28, l31, host)?;
                            l32 = s_i32_0;
                            l33 = l0;
                            s_i64_0 = ops::i64_load(vm, 0, l32, 8u32)?;
                            l34 = s_i64_0;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 13usize, l33, l34, host)?;
                            l35 = s_i32_0;
                            l36 = l0;
                            s_i64_0 = ops::i64_load(vm, 0, l35, 8u32)?;
                            l37 = s_i64_0;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 14usize, l36, l37, host)?;
                            l38 = s_i32_0;
                            s_i64_0 = ops::i64_load(vm, 0, l38, 8u32)?;
                            l9 = s_i64_0;
                            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, 4i64, host)?;
                            l39 = s_i32_0;
                            l40 = 0i32;
                            'blk_6: {
                                'blk_7: loop {
                                    vm.deduct_1(host)?;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l40, host)?;
                                    if ops::i32_eqz(s_i32_0) != 0 {
                                        break 'blk_6;
                                    }
                                    l41 = l0;
                                    l42 = l9;
                                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 5usize, l41, l42, host)?;
                                    l9 = s_i64_0;
                                    l43 = l9;
                                    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 6usize, l0, host)?;
                                    l44 = s_i64_0;
                                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 7usize, l43, l44, host)?;
                                    'blk_8: {
                                        if s_i32_0 != 0 {
                                            return Err(WasmTrap::Unreachable);
                                        } else {
                                        }
                                    }
                                    l45 = l0;
                                    l46 = l9;
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 8usize, l45, l46, host)?;
                                    l47 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l47, host)?;
                                    l48 = s_i32_0;
                                    l49 = 2218i32;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l48, l49, host)?;
                                    'blk_9: {
                                        if s_i32_0 != 0 {
                                            l50 = l9;
                                            l51 = 1i64;
                                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 11usize, l50, l51, host)?;
                                            l9 = s_i64_0;
                                            l40 = 1i32;
                                        } else {
                                            l52 = l0;
                                            l53 = l9;
                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 15usize, l52, l53, host)?;
                                            l54 = s_i32_0;
                                            l55 = l39;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 16usize, 16i32, host)?;
                                            l56 = s_i32_0;
                                            ops::i32_store(vm, 0, l56, 0u32, ops::i32_add(l56, 16i32))?;
                                            ops::i32_store(vm, 0, l56, 4u32, 0i32)?;
                                            ops::i32_store(vm, 0, l56, 8u32, 0i32)?;
                                            ops::i32_store(vm, 0, l56, 12u32, 1i32)?;
                                            l57 = l56;
                                            s_i32_0 = ops::i32_load(vm, 0, l54, 0u32)?;
                                            l58 = s_i32_0;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 16usize, 8i32, host)?;
                                            l59 = s_i32_0;
                                            ops::i32_store(vm, 0, l59, 0u32, l57)?;
                                            ops::i32_store(vm, 0, l59, 4u32, l58)?;
                                            l60 = l59;
                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 17usize, l55, l60, host)?;
                                            s_i64_0 = ops::i64_load(vm, 0, l54, 8u32)?;
                                            l9 = s_i64_0;
                                        }
                                    }
                                    continue 'blk_7;
                                    break 'blk_7;
                                }
                            }
                            l61 = l10;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l32, 0u32)?;
                            l62 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l35, 0u32)?;
                            l63 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l38, 0u32)?;
                            l64 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 18usize, l39, host)?;
                            l65 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 16usize, 16i32, host)?;
                            l66 = s_i32_0;
                            ops::i32_store8(vm, 0, l66, 0u32, l62)?;
                            ops::i32_store(vm, 0, l66, 4u32, l63)?;
                            ops::i32_store(vm, 0, l66, 8u32, l64)?;
                            ops::i32_store(vm, 0, l66, 12u32, l65)?;
                            l67 = l66;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 17usize, l61, l67, host)?;
                        } else {
                            l68 = l21;
                            l69 = 2199i32;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l68, l69, host)?;
                            'blk_10: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    l70 = l21;
                                    l71 = 2200i32;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l70, l71, host)?;
                                }
                            }
                            'blk_11: {
                                if s_i32_0 != 0 {
                                    l72 = l21;
                                    l73 = 2200i32;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l72, l73, host)?;
                                    l74 = s_i32_0;
                                    l75 = l0;
                                    l76 = l9;
                                    l77 = 1i64;
                                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 11usize, l76, l77, host)?;
                                    l78 = s_i64_0;
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 13usize, l75, l78, host)?;
                                    l79 = s_i32_0;
                                    l80 = l0;
                                    s_i64_0 = ops::i64_load(vm, 0, l79, 8u32)?;
                                    l81 = s_i64_0;
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 15usize, l80, l81, host)?;
                                    l82 = s_i32_0;
                                    l83 = l0;
                                    s_i64_0 = ops::i64_load(vm, 0, l82, 8u32)?;
                                    l84 = s_i64_0;
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 14usize, l83, l84, host)?;
                                    l85 = s_i32_0;
                                    l86 = l0;
                                    s_i64_0 = ops::i64_load(vm, 0, l85, 8u32)?;
                                    l87 = s_i64_0;
                                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 19usize, l86, l87, host)?;
                                    l9 = s_i64_0;
                                    l88 = l11;
                                    l89 = l74;
                                    s_i32_0 = ops::i32_load(vm, 0, l79, 0u32)?;
                                    l90 = s_i32_0;
                                    s_i32_0 = ops::i32_load(vm, 0, l82, 0u32)?;
                                    l91 = s_i32_0;
                                    s_i32_0 = ops::i32_load(vm, 0, l85, 0u32)?;
                                    l92 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 20usize, host)?;
                                    l93 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 16usize, 20i32, host)?;
                                    l94 = s_i32_0;
                                    ops::i32_store8(vm, 0, l94, 0u32, l89)?;
                                    ops::i32_store(vm, 0, l94, 4u32, l90)?;
                                    ops::i32_store(vm, 0, l94, 8u32, l91)?;
                                    ops::i32_store(vm, 0, l94, 12u32, l92)?;
                                    ops::i32_store(vm, 0, l94, 16u32, l93)?;
                                    l95 = l94;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 17usize, l88, l95, host)?;
                                } else {
                                    l96 = l21;
                                    l97 = 2203i32;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l96, l97, host)?;
                                    'blk_12: {
                                        if s_i32_0 != 0 {
                                            l98 = l0;
                                            l99 = l9;
                                            l100 = 1i64;
                                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 11usize, l99, l100, host)?;
                                            l101 = s_i64_0;
                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 12usize, l98, l101, host)?;
                                            l102 = s_i32_0;
                                            l103 = l0;
                                            s_i64_0 = ops::i64_load(vm, 0, l102, 8u32)?;
                                            l104 = s_i64_0;
                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 13usize, l103, l104, host)?;
                                            l105 = s_i32_0;
                                            l106 = l0;
                                            s_i64_0 = ops::i64_load(vm, 0, l105, 8u32)?;
                                            l107 = s_i64_0;
                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 15usize, l106, l107, host)?;
                                            l108 = s_i32_0;
                                            l109 = l0;
                                            s_i64_0 = ops::i64_load(vm, 0, l108, 8u32)?;
                                            l110 = s_i64_0;
                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 14usize, l109, l110, host)?;
                                            l111 = s_i32_0;
                                            s_i64_0 = ops::i64_load(vm, 0, l111, 8u32)?;
                                            l112 = s_i64_0;
                                            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, 4i64, host)?;
                                            l113 = s_i32_0;
                                            l114 = 0i32;
                                            'blk_13: {
                                                'blk_14: loop {
                                                    vm.deduct_1(host)?;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l114, host)?;
                                                    if ops::i32_eqz(s_i32_0) != 0 {
                                                        break 'blk_13;
                                                    }
                                                    l115 = l0;
                                                    l116 = l112;
                                                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 5usize, l115, l116, host)?;
                                                    l112 = s_i64_0;
                                                    l117 = l112;
                                                    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 6usize, l0, host)?;
                                                    l118 = s_i64_0;
                                                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 21usize, l117, l118, host)?;
                                                    'blk_15: {
                                                        if s_i32_0 != 0 {
                                                            l119 = l0;
                                                            l120 = l112;
                                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 8usize, l119, l120, host)?;
                                                            l121 = s_i32_0;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l121, host)?;
                                                            l122 = s_i32_0;
                                                            l123 = 2205i32;
                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l122, l123, host)?;
                                                        } else {
                                                            s_i32_0 = 0i32;
                                                        }
                                                    }
                                                    'blk_16: {
                                                        if s_i32_0 != 0 {
                                                            l124 = l0;
                                                            l125 = l112;
                                                            l126 = 1i64;
                                                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 11usize, l125, l126, host)?;
                                                            l127 = s_i64_0;
                                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 15usize, l124, l127, host)?;
                                                            l128 = s_i32_0;
                                                            l129 = l0;
                                                            s_i64_0 = ops::i64_load(vm, 0, l128, 8u32)?;
                                                            l130 = s_i64_0;
                                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 14usize, l129, l130, host)?;
                                                            l131 = s_i32_0;
                                                            l132 = l113;
                                                            s_i32_0 = ops::i32_load(vm, 0, l128, 0u32)?;
                                                            l133 = s_i32_0;
                                                            s_i32_0 = ops::i32_load(vm, 0, l131, 0u32)?;
                                                            l134 = s_i32_0;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 16usize, 8i32, host)?;
                                                            l135 = s_i32_0;
                                                            ops::i32_store(vm, 0, l135, 0u32, l133)?;
                                                            ops::i32_store(vm, 0, l135, 4u32, l134)?;
                                                            l136 = l135;
                                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 17usize, l132, l136, host)?;
                                                            s_i64_0 = ops::i64_load(vm, 0, l131, 8u32)?;
                                                            l112 = s_i64_0;
                                                        } else {
                                                            l114 = 1i32;
                                                        }
                                                    }
                                                    continue 'blk_14;
                                                    break 'blk_14;
                                                }
                                            }
                                            l137 = l0;
                                            l138 = l9;
                                            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 22usize, l137, l138, host)?;
                                            l9 = s_i64_0;
                                            l139 = l12;
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l102, 0u32)?;
                                            l140 = s_i32_0;
                                            s_i32_0 = ops::i32_load(vm, 0, l105, 0u32)?;
                                            l141 = s_i32_0;
                                            s_i32_0 = ops::i32_load(vm, 0, l108, 0u32)?;
                                            l142 = s_i32_0;
                                            s_i32_0 = ops::i32_load(vm, 0, l111, 0u32)?;
                                            l143 = s_i32_0;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 18usize, l113, host)?;
                                            l144 = s_i32_0;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 16usize, 16i32, host)?;
                                            l145 = s_i32_0;
                                            ops::i32_store(vm, 0, l145, 0u32, ops::i32_add(l145, 16i32))?;
                                            ops::i32_store(vm, 0, l145, 4u32, 0i32)?;
                                            ops::i32_store(vm, 0, l145, 8u32, 0i32)?;
                                            ops::i32_store(vm, 0, l145, 12u32, 1i32)?;
                                            l146 = l145;
                                            s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 20usize, host)?;
                                            l147 = s_i32_0;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 16usize, 28i32, host)?;
                                            l148 = s_i32_0;
                                            ops::i32_store8(vm, 0, l148, 0u32, l140)?;
                                            ops::i32_store(vm, 0, l148, 4u32, l141)?;
                                            ops::i32_store(vm, 0, l148, 8u32, l142)?;
                                            ops::i32_store(vm, 0, l148, 12u32, l143)?;
                                            ops::i32_store(vm, 0, l148, 16u32, l144)?;
                                            ops::i32_store(vm, 0, l148, 20u32, l146)?;
                                            ops::i32_store(vm, 0, l148, 24u32, l147)?;
                                            l149 = l148;
                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 17usize, l139, l149, host)?;
                                        } else {
                                            return Err(WasmTrap::Unreachable);
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l150 = 0i32;
    l151 = l1;
    l152 = l9;
    s_i32_0 = ops::i32_load8_u(vm, 0, l8, 0u32)?;
    l153 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l8, 4u32)?;
    l154 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l8, 8u32)?;
    l155 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l8, 12u32)?;
    l156 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 18usize, l10, host)?;
    l157 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 16usize, 16i32, host)?;
    l158 = s_i32_0;
    ops::i32_store(vm, 0, l158, 0u32, ops::i32_add(l158, 16i32))?;
    ops::i32_store(vm, 0, l158, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l158, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l158, 12u32, 1i32)?;
    l159 = l158;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 16usize, 16i32, host)?;
    l160 = s_i32_0;
    ops::i32_store(vm, 0, l160, 0u32, ops::i32_add(l160, 16i32))?;
    ops::i32_store(vm, 0, l160, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l160, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l160, 12u32, 1i32)?;
    l161 = l160;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 16usize, 16i32, host)?;
    l162 = s_i32_0;
    ops::i32_store(vm, 0, l162, 0u32, ops::i32_add(l162, 16i32))?;
    ops::i32_store(vm, 0, l162, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l162, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l162, 12u32, 1i32)?;
    l163 = l162;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 18usize, l11, host)?;
    l164 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 18usize, l12, host)?;
    l165 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 16usize, 64i32, host)?;
    l166 = s_i32_0;
    ops::i32_store8(vm, 0, l166, 0u32, l150)?;
    ops::i64_store(vm, 0, l166, 8u32, l151)?;
    ops::i64_store(vm, 0, l166, 16u32, l152)?;
    ops::i32_store8(vm, 0, l166, 24u32, l153)?;
    ops::i32_store(vm, 0, l166, 28u32, l154)?;
    ops::i32_store(vm, 0, l166, 32u32, l155)?;
    ops::i32_store(vm, 0, l166, 36u32, l156)?;
    ops::i32_store(vm, 0, l166, 40u32, l157)?;
    ops::i32_store(vm, 0, l166, 44u32, l159)?;
    ops::i32_store(vm, 0, l166, 48u32, l161)?;
    ops::i32_store(vm, 0, l166, 52u32, l163)?;
    ops::i32_store(vm, 0, l166, 56u32, l164)?;
    ops::i32_store(vm, 0, l166, 60u32, l165)?;
    l167 = l166;
    l168 = l9;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 16usize, 16i32, host)?;
    l169 = s_i32_0;
    ops::i32_store(vm, 0, l169, 0u32, l167)?;
    ops::i64_store(vm, 0, l169, 8u32, l168)?;
    l170 = l169;
    return Ok(l170);
    }

    #[inline(never)]
    pub fn f_9bf89b6bf414(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i64 = 0i64;
    let mut l4: i32 = 0i32;
    let mut l5: i64 = 0i64;
    let mut l6: i32 = 0i32;
    let mut l7: i64 = 0i64;
    let mut l8: i32 = 0i32;
    let mut l9: i64 = 0i64;
    let mut l10: i32 = 0i32;
    let mut l11: i32 = 0i32;
    let mut l12: i32 = 0i32;
    let mut l13: i32 = 0i32;
    let mut l14: i32 = 0i32;
    let mut l15: i32 = 0i32;
    let mut l16: i32 = 0i32;
    let mut l17: i64 = 0i64;
    let mut l18: i64 = 0i64;
    let mut l19: i64 = 0i64;
    let mut l20: i32 = 0i32;
    let mut l21: i64 = 0i64;
    let mut l22: i32 = 0i32;
    let mut l23: i32 = 0i32;
    let mut l24: i32 = 0i32;
    let mut l25: i32 = 0i32;
    let mut l26: i64 = 0i64;
    let mut l27: i64 = 0i64;
    let mut l28: i32 = 0i32;
    let mut l29: i32 = 0i32;
    let mut l30: i32 = 0i32;
    let mut l31: i64 = 0i64;
    let mut l32: i64 = 0i64;
    let mut l33: i64 = 0i64;
    let mut l34: i32 = 0i32;
    let mut l35: i32 = 0i32;
    let mut l36: i64 = 0i64;
    let mut l37: i32 = 0i32;
    let mut l38: i32 = 0i32;
    let mut l39: i64 = 0i64;
    let mut l40: i32 = 0i32;
    let mut l41: i32 = 0i32;
    let mut l42: i64 = 0i64;
    let mut l43: i32 = 0i32;
    let mut l44: i32 = 0i32;
    let mut l45: i64 = 0i64;
    let mut l46: i32 = 0i32;
    let mut l47: i32 = 0i32;
    let mut l48: i32 = 0i32;
    let mut l49: i32 = 0i32;
    let mut l50: i32 = 0i32;
    let mut l51: i32 = 0i32;
    let mut l52: i32 = 0i32;
    let mut l53: i32 = 0i32;
    let mut l54: i32 = 0i32;
    let mut l55: i32 = 0i32;
    let mut l56: i32 = 0i32;
    let mut l57: i32 = 0i32;
    let mut l58: i64 = 0i64;
    let mut l59: i64 = 0i64;
    let mut l60: i64 = 0i64;
    let mut l61: i32 = 0i32;
    let mut l62: i32 = 0i32;
    let mut l63: i64 = 0i64;
    let mut l64: i32 = 0i32;
    let mut l65: i32 = 0i32;
    let mut l66: i64 = 0i64;
    let mut l67: i32 = 0i32;
    let mut l68: i32 = 0i32;
    let mut l69: i32 = 0i32;
    let mut l70: i32 = 0i32;
    let mut l71: i64 = 0i64;
    let mut l72: i64 = 0i64;
    let mut l73: i64 = 0i64;
    let mut l74: i32 = 0i32;
    let mut l75: i64 = 0i64;
    let mut l76: i32 = 0i32;
    let mut l77: i32 = 0i32;
    let mut l78: i32 = 0i32;
    let mut l79: i64 = 0i64;
    let mut l80: i64 = 0i64;
    let mut l81: i32 = 0i32;
    let mut l82: i64 = 0i64;
    let mut l83: i32 = 0i32;
    let mut l84: i32 = 0i32;
    let mut l85: i64 = 0i64;
    let mut l86: i32 = 0i32;
    let mut l87: i32 = 0i32;
    let mut l88: i64 = 0i64;
    let mut l89: i32 = 0i32;
    let mut l90: i32 = 0i32;
    let mut l91: i32 = 0i32;
    let mut l92: i32 = 0i32;
    let mut l93: i32 = 0i32;
    let mut l94: i32 = 0i32;
    let mut l95: i64 = 0i64;
    let mut l96: i64 = 0i64;
    let mut l97: i32 = 0i32;
    let mut l98: i32 = 0i32;
    let mut l99: i32 = 0i32;
    let mut l100: i32 = 0i32;
    let mut l101: i32 = 0i32;
    let mut l102: i32 = 0i32;
    let mut l103: i32 = 0i32;
    let mut l104: i32 = 0i32;
    let mut l105: i32 = 0i32;
    let mut l106: i32 = 0i32;
    let mut l107: i64 = 0i64;
    let mut l108: i64 = 0i64;
    let mut l109: i64 = 0i64;
    let mut l110: i32 = 0i32;
    let mut l111: i32 = 0i32;
    let mut l112: i64 = 0i64;
    let mut l113: i32 = 0i32;
    let mut l114: i32 = 0i32;
    let mut l115: i64 = 0i64;
    let mut l116: i32 = 0i32;
    let mut l117: i32 = 0i32;
    let mut l118: i32 = 0i32;
    let mut l119: i32 = 0i32;
    let mut l120: i64 = 0i64;
    let mut l121: i64 = 0i64;
    let mut l122: i64 = 0i64;
    let mut l123: i32 = 0i32;
    let mut l124: i64 = 0i64;
    let mut l125: i32 = 0i32;
    let mut l126: i32 = 0i32;
    let mut l127: i32 = 0i32;
    let mut l128: i64 = 0i64;
    let mut l129: i64 = 0i64;
    let mut l130: i32 = 0i32;
    let mut l131: i64 = 0i64;
    let mut l132: i32 = 0i32;
    let mut l133: i32 = 0i32;
    let mut l134: i64 = 0i64;
    let mut l135: i32 = 0i32;
    let mut l136: i32 = 0i32;
    let mut l137: i32 = 0i32;
    let mut l138: i64 = 0i64;
    let mut l139: i64 = 0i64;
    let mut l140: i32 = 0i32;
    let mut l141: i64 = 0i64;
    let mut l142: i32 = 0i32;
    let mut l143: i32 = 0i32;
    let mut l144: i32 = 0i32;
    let mut l145: i64 = 0i64;
    let mut l146: i64 = 0i64;
    let mut l147: i32 = 0i32;
    let mut l148: i64 = 0i64;
    let mut l149: i32 = 0i32;
    let mut l150: i32 = 0i32;
    let mut l151: i64 = 0i64;
    let mut l152: i32 = 0i32;
    let mut l153: i32 = 0i32;
    let mut l154: i32 = 0i32;
    let mut l155: i32 = 0i32;
    let mut l156: i32 = 0i32;
    let mut l157: i32 = 0i32;
    let mut l158: i32 = 0i32;
    let mut l159: i32 = 0i32;
    let mut l160: i32 = 0i32;
    let mut l161: i32 = 0i32;
    let mut l162: i32 = 0i32;
    let mut l163: i32 = 0i32;
    let mut l164: i32 = 0i32;
    let mut l165: i32 = 0i32;
    let mut l166: i32 = 0i32;
    let mut l167: i32 = 0i32;
    let mut l168: i32 = 0i32;
    let mut l169: i32 = 0i32;
    let mut l170: i32 = 0i32;
    let mut l171: i32 = 0i32;
    let mut l172: i32 = 0i32;
    let mut l173: i32 = 0i32;
    let mut l174: i64 = 0i64;
    let mut l175: i64 = 0i64;
    let mut l176: i64 = 0i64;
    let mut l177: i32 = 0i32;
    let mut l178: i32 = 0i32;
    let mut l179: i64 = 0i64;
    let mut l180: i32 = 0i32;
    let mut l181: i32 = 0i32;
    let mut l182: i64 = 0i64;
    let mut l183: i32 = 0i32;
    let mut l184: i32 = 0i32;
    let mut l185: i64 = 0i64;
    let mut l186: i32 = 0i32;
    let mut l187: i32 = 0i32;
    let mut l188: i32 = 0i32;
    let mut l189: i32 = 0i32;
    let mut l190: i32 = 0i32;
    let mut l191: i32 = 0i32;
    let mut l192: i32 = 0i32;
    let mut l193: i32 = 0i32;
    let mut l194: i32 = 0i32;
    let mut l195: i32 = 0i32;
    let mut l196: i32 = 0i32;
    let mut l197: i32 = 0i32;
    let mut l198: i64 = 0i64;
    let mut l199: i32 = 0i32;
    let mut l200: i32 = 0i32;
    let mut l201: i32 = 0i32;
    let mut l202: i32 = 0i32;
    let mut l203: i64 = 0i64;
    let mut l204: i64 = 0i64;
    let mut l205: i32 = 0i32;
    let mut l206: i32 = 0i32;
    let mut l207: i32 = 0i32;
    let mut l208: i32 = 0i32;
    let mut l209: i32 = 0i32;
    let mut l210: i32 = 0i32;
    let mut l211: i32 = 0i32;
    let mut l212: i32 = 0i32;
    let mut l213: i32 = 0i32;
    let mut l214: i32 = 0i32;
    let mut l215: i32 = 0i32;
    let mut l216: i32 = 0i32;
    let mut l217: i32 = 0i32;
    let mut l218: i64 = 0i64;
    let mut l219: i32 = 0i32;
    let mut l220: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l2 = l0;
    l3 = l1;
    l4 = 2221i32;
    s_i64_0 = dispatch.call_p_i32_i64_i32_ret_i64(vm, c_map, 1usize, l2, l3, l4, host)?;
    l5 = s_i64_0;
    l6 = l0;
    l7 = l5;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l6, l7, host)?;
    l8 = s_i32_0;
    s_i64_0 = ops::i64_load(vm, 0, l8, 16u32)?;
    l9 = s_i64_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, 4i64, host)?;
    l10 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, 4i64, host)?;
    l11 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, 4i64, host)?;
    l12 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, 4i64, host)?;
    l13 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, 8i64, host)?;
    l14 = s_i32_0;
    l15 = 0i32;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l15, host)?;
            if ops::i32_eqz(s_i32_0) != 0 {
                break 'blk_1;
            }
            l16 = l0;
            l17 = l9;
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 5usize, l16, l17, host)?;
            l9 = s_i64_0;
            l18 = l9;
            s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 6usize, l0, host)?;
            l19 = s_i64_0;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 7usize, l18, l19, host)?;
            'blk_3: {
                if s_i32_0 != 0 {
                    return Err(WasmTrap::Unreachable);
                } else {
                }
            }
            l20 = l0;
            l21 = l9;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 8usize, l20, l21, host)?;
            l22 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l22, host)?;
            l23 = s_i32_0;
            l24 = l23;
            l25 = 2222i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l24, l25, host)?;
            'blk_4: {
                if s_i32_0 != 0 {
                    l26 = l9;
                    l27 = 1i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 11usize, l26, l27, host)?;
                    l9 = s_i64_0;
                    l15 = 1i32;
                } else {
                    l28 = l23;
                    l29 = 2223i32;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l28, l29, host)?;
                    'blk_5: {
                        if s_i32_0 != 0 {
                            l30 = l0;
                            l31 = l9;
                            l32 = 1i64;
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 11usize, l31, l32, host)?;
                            l33 = s_i64_0;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 12usize, l30, l33, host)?;
                            l34 = s_i32_0;
                            l35 = l0;
                            s_i64_0 = ops::i64_load(vm, 0, l34, 8u32)?;
                            l36 = s_i64_0;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 12usize, l35, l36, host)?;
                            l37 = s_i32_0;
                            l38 = l0;
                            s_i64_0 = ops::i64_load(vm, 0, l37, 8u32)?;
                            l39 = s_i64_0;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 13usize, l38, l39, host)?;
                            l40 = s_i32_0;
                            l41 = l0;
                            s_i64_0 = ops::i64_load(vm, 0, l40, 8u32)?;
                            l42 = s_i64_0;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 14usize, l41, l42, host)?;
                            l43 = s_i32_0;
                            l44 = l0;
                            s_i64_0 = ops::i64_load(vm, 0, l43, 8u32)?;
                            l45 = s_i64_0;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 15usize, l44, l45, host)?;
                            l46 = s_i32_0;
                            l47 = l11;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l34, 0u32)?;
                            l48 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l37, 0u32)?;
                            l49 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l40, 0u32)?;
                            l50 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l46, 0u32)?;
                            l51 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l43, 0u32)?;
                            l52 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 16usize, 16i32, host)?;
                            l53 = s_i32_0;
                            ops::i32_store8(vm, 0, l53, 0u32, l48)?;
                            ops::i32_store8(vm, 0, l53, 1u32, l49)?;
                            ops::i32_store(vm, 0, l53, 4u32, l50)?;
                            ops::i32_store(vm, 0, l53, 8u32, l51)?;
                            ops::i32_store(vm, 0, l53, 12u32, l52)?;
                            l54 = l53;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 17usize, l47, l54, host)?;
                            s_i64_0 = ops::i64_load(vm, 0, l46, 8u32)?;
                            l9 = s_i64_0;
                        } else {
                            l55 = l23;
                            l56 = 2224i32;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l55, l56, host)?;
                            'blk_6: {
                                if s_i32_0 != 0 {
                                    l57 = l0;
                                    l58 = l9;
                                    l59 = 1i64;
                                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 11usize, l58, l59, host)?;
                                    l60 = s_i64_0;
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 12usize, l57, l60, host)?;
                                    l61 = s_i32_0;
                                    l62 = l0;
                                    s_i64_0 = ops::i64_load(vm, 0, l61, 8u32)?;
                                    l63 = s_i64_0;
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 13usize, l62, l63, host)?;
                                    l64 = s_i32_0;
                                    l65 = l0;
                                    s_i64_0 = ops::i64_load(vm, 0, l64, 8u32)?;
                                    l66 = s_i64_0;
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 15usize, l65, l66, host)?;
                                    l67 = s_i32_0;
                                    s_i64_0 = ops::i64_load(vm, 0, l67, 8u32)?;
                                    l9 = s_i64_0;
                                    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, 4i64, host)?;
                                    l68 = s_i32_0;
                                    l69 = 0i32;
                                    'blk_7: {
                                        'blk_8: loop {
                                            vm.deduct_1(host)?;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l69, host)?;
                                            if ops::i32_eqz(s_i32_0) != 0 {
                                                break 'blk_7;
                                            }
                                            l70 = l0;
                                            l71 = l9;
                                            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 5usize, l70, l71, host)?;
                                            l9 = s_i64_0;
                                            l72 = l9;
                                            s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 6usize, l0, host)?;
                                            l73 = s_i64_0;
                                            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 7usize, l72, l73, host)?;
                                            'blk_9: {
                                                if s_i32_0 != 0 {
                                                    return Err(WasmTrap::Unreachable);
                                                } else {
                                                }
                                            }
                                            l74 = l0;
                                            l75 = l9;
                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 8usize, l74, l75, host)?;
                                            l76 = s_i32_0;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l76, host)?;
                                            l77 = s_i32_0;
                                            l78 = 2225i32;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l77, l78, host)?;
                                            'blk_10: {
                                                if s_i32_0 != 0 {
                                                    l79 = l9;
                                                    l80 = 1i64;
                                                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 11usize, l79, l80, host)?;
                                                    l9 = s_i64_0;
                                                    l69 = 1i32;
                                                } else {
                                                    l81 = l0;
                                                    l82 = l9;
                                                    l83 = 2226i32;
                                                    s_i64_0 = dispatch.call_p_i32_i64_i32_ret_i64(vm, c_map, 1usize, l81, l82, l83, host)?;
                                                    l9 = s_i64_0;
                                                    l84 = l0;
                                                    l85 = l9;
                                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 14usize, l84, l85, host)?;
                                                    l86 = s_i32_0;
                                                    l87 = l0;
                                                    s_i64_0 = ops::i64_load(vm, 0, l86, 8u32)?;
                                                    l88 = s_i64_0;
                                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 15usize, l87, l88, host)?;
                                                    l89 = s_i32_0;
                                                    l90 = l68;
                                                    s_i32_0 = ops::i32_load(vm, 0, l89, 0u32)?;
                                                    l91 = s_i32_0;
                                                    s_i32_0 = ops::i32_load(vm, 0, l86, 0u32)?;
                                                    l92 = s_i32_0;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 16usize, 8i32, host)?;
                                                    l93 = s_i32_0;
                                                    ops::i32_store(vm, 0, l93, 0u32, l91)?;
                                                    ops::i32_store(vm, 0, l93, 4u32, l92)?;
                                                    l94 = l93;
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 17usize, l90, l94, host)?;
                                                    s_i64_0 = ops::i64_load(vm, 0, l89, 8u32)?;
                                                    l9 = s_i64_0;
                                                }
                                            }
                                            continue 'blk_8;
                                            break 'blk_8;
                                        }
                                    }
                                    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 18usize, l68, host)?;
                                    l95 = s_i64_0;
                                    l96 = 0i64;
                                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 19usize, l95, l96, host)?;
                                    'blk_11: {
                                        if s_i32_0 != 0 {
                                            return Err(WasmTrap::Unreachable);
                                        } else {
                                        }
                                    }
                                    l97 = l10;
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l61, 0u32)?;
                                    l98 = s_i32_0;
                                    s_i32_0 = ops::i32_load(vm, 0, l64, 0u32)?;
                                    l99 = s_i32_0;
                                    s_i32_0 = ops::i32_load(vm, 0, l67, 0u32)?;
                                    l100 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 20usize, l68, host)?;
                                    l101 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 16usize, 16i32, host)?;
                                    l102 = s_i32_0;
                                    ops::i32_store8(vm, 0, l102, 0u32, l98)?;
                                    ops::i32_store(vm, 0, l102, 4u32, l99)?;
                                    ops::i32_store(vm, 0, l102, 8u32, l100)?;
                                    ops::i32_store(vm, 0, l102, 12u32, l101)?;
                                    l103 = l102;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 17usize, l97, l103, host)?;
                                } else {
                                    l104 = l23;
                                    l105 = 2230i32;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l104, l105, host)?;
                                    'blk_12: {
                                        if s_i32_0 != 0 {
                                            l106 = l0;
                                            l107 = l9;
                                            l108 = 1i64;
                                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 11usize, l107, l108, host)?;
                                            l109 = s_i64_0;
                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 12usize, l106, l109, host)?;
                                            l110 = s_i32_0;
                                            l111 = l0;
                                            s_i64_0 = ops::i64_load(vm, 0, l110, 8u32)?;
                                            l112 = s_i64_0;
                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 13usize, l111, l112, host)?;
                                            l113 = s_i32_0;
                                            l114 = l0;
                                            s_i64_0 = ops::i64_load(vm, 0, l113, 8u32)?;
                                            l115 = s_i64_0;
                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 15usize, l114, l115, host)?;
                                            l116 = s_i32_0;
                                            s_i64_0 = ops::i64_load(vm, 0, l116, 8u32)?;
                                            l9 = s_i64_0;
                                            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, 4i64, host)?;
                                            l117 = s_i32_0;
                                            l118 = 0i32;
                                            'blk_13: {
                                                'blk_14: loop {
                                                    vm.deduct_1(host)?;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l118, host)?;
                                                    if ops::i32_eqz(s_i32_0) != 0 {
                                                        break 'blk_13;
                                                    }
                                                    l119 = l0;
                                                    l120 = l9;
                                                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 5usize, l119, l120, host)?;
                                                    l9 = s_i64_0;
                                                    l121 = l9;
                                                    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 6usize, l0, host)?;
                                                    l122 = s_i64_0;
                                                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 7usize, l121, l122, host)?;
                                                    'blk_15: {
                                                        if s_i32_0 != 0 {
                                                            return Err(WasmTrap::Unreachable);
                                                        } else {
                                                        }
                                                    }
                                                    l123 = l0;
                                                    l124 = l9;
                                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 8usize, l123, l124, host)?;
                                                    l125 = s_i32_0;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l125, host)?;
                                                    l126 = s_i32_0;
                                                    l127 = 2231i32;
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l126, l127, host)?;
                                                    'blk_16: {
                                                        if s_i32_0 != 0 {
                                                            l128 = l9;
                                                            l129 = 1i64;
                                                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 11usize, l128, l129, host)?;
                                                            l9 = s_i64_0;
                                                            l118 = 1i32;
                                                        } else {
                                                            l130 = l0;
                                                            l131 = l9;
                                                            l132 = 2232i32;
                                                            s_i64_0 = dispatch.call_p_i32_i64_i32_ret_i64(vm, c_map, 1usize, l130, l131, l132, host)?;
                                                            l9 = s_i64_0;
                                                            l133 = l0;
                                                            l134 = l9;
                                                            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 5usize, l133, l134, host)?;
                                                            l9 = s_i64_0;
                                                            l135 = 0i32;
                                                            l137 = 0i32;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 21usize, l137, host)?;
                                                            l136 = s_i32_0;
                                                            l138 = l9;
                                                            s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 6usize, l0, host)?;
                                                            l139 = s_i64_0;
                                                            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 22usize, l138, l139, host)?;
                                                            'blk_17: {
                                                                if s_i32_0 != 0 {
                                                                    l140 = l0;
                                                                    l141 = l9;
                                                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 8usize, l140, l141, host)?;
                                                                    l142 = s_i32_0;
                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l142, host)?;
                                                                    l143 = s_i32_0;
                                                                    l144 = 316i32;
                                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l143, l144, host)?;
                                                                } else {
                                                                    s_i32_0 = 0i32;
                                                                }
                                                            }
                                                            'blk_18: {
                                                                if s_i32_0 != 0 {
                                                                    l145 = l9;
                                                                    l146 = 1i64;
                                                                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 11usize, l145, l146, host)?;
                                                                    l9 = s_i64_0;
                                                                } else {
                                                                    l147 = l0;
                                                                    l148 = l9;
                                                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 14usize, l147, l148, host)?;
                                                                    l149 = s_i32_0;
                                                                    l135 = 1i32;
                                                                    s_i32_0 = ops::i32_load(vm, 0, l149, 0u32)?;
                                                                    l136 = s_i32_0;
                                                                    s_i64_0 = ops::i64_load(vm, 0, l149, 8u32)?;
                                                                    l9 = s_i64_0;
                                                                }
                                                            }
                                                            l150 = l0;
                                                            l151 = l9;
                                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 15usize, l150, l151, host)?;
                                                            l152 = s_i32_0;
                                                            l153 = l117;
                                                            s_i32_0 = ops::i32_load(vm, 0, l152, 0u32)?;
                                                            l154 = s_i32_0;
                                                            l155 = l135;
                                                            l156 = l136;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 16usize, 12i32, host)?;
                                                            l157 = s_i32_0;
                                                            ops::i32_store(vm, 0, l157, 0u32, l154)?;
                                                            ops::i32_store8(vm, 0, l157, 4u32, l155)?;
                                                            ops::i32_store(vm, 0, l157, 8u32, l156)?;
                                                            l158 = l157;
                                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 17usize, l153, l158, host)?;
                                                            s_i64_0 = ops::i64_load(vm, 0, l152, 8u32)?;
                                                            l9 = s_i64_0;
                                                        }
                                                    }
                                                    continue 'blk_14;
                                                    break 'blk_14;
                                                }
                                            }
                                            l159 = l12;
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l110, 0u32)?;
                                            l160 = s_i32_0;
                                            s_i32_0 = ops::i32_load(vm, 0, l113, 0u32)?;
                                            l161 = s_i32_0;
                                            s_i32_0 = ops::i32_load(vm, 0, l116, 0u32)?;
                                            l162 = s_i32_0;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 20usize, l117, host)?;
                                            l163 = s_i32_0;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 16usize, 16i32, host)?;
                                            l164 = s_i32_0;
                                            ops::i32_store8(vm, 0, l164, 0u32, l160)?;
                                            ops::i32_store(vm, 0, l164, 4u32, l161)?;
                                            ops::i32_store(vm, 0, l164, 8u32, l162)?;
                                            ops::i32_store(vm, 0, l164, 12u32, l163)?;
                                            l165 = l164;
                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 17usize, l159, l165, host)?;
                                        } else {
                                            l166 = l23;
                                            l167 = 2199i32;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l166, l167, host)?;
                                            'blk_19: {
                                                if s_i32_0 != 0 {
                                                    s_i32_0 = 1i32;
                                                } else {
                                                    l168 = l23;
                                                    l169 = 2200i32;
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l168, l169, host)?;
                                                }
                                            }
                                            'blk_20: {
                                                if s_i32_0 != 0 {
                                                    l170 = l23;
                                                    l171 = 2200i32;
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l170, l171, host)?;
                                                    l172 = s_i32_0;
                                                    l173 = l0;
                                                    l174 = l9;
                                                    l175 = 1i64;
                                                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 11usize, l174, l175, host)?;
                                                    l176 = s_i64_0;
                                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 13usize, l173, l176, host)?;
                                                    l177 = s_i32_0;
                                                    l178 = l0;
                                                    s_i64_0 = ops::i64_load(vm, 0, l177, 8u32)?;
                                                    l179 = s_i64_0;
                                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 14usize, l178, l179, host)?;
                                                    l180 = s_i32_0;
                                                    l181 = l0;
                                                    s_i64_0 = ops::i64_load(vm, 0, l180, 8u32)?;
                                                    l182 = s_i64_0;
                                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 15usize, l181, l182, host)?;
                                                    l183 = s_i32_0;
                                                    l184 = l0;
                                                    s_i64_0 = ops::i64_load(vm, 0, l183, 8u32)?;
                                                    l185 = s_i64_0;
                                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 23usize, l184, l185, host)?;
                                                    l186 = s_i32_0;
                                                    l187 = l13;
                                                    l188 = l172;
                                                    s_i32_0 = ops::i32_load(vm, 0, l177, 0u32)?;
                                                    l189 = s_i32_0;
                                                    s_i32_0 = ops::i32_load(vm, 0, l180, 0u32)?;
                                                    l190 = s_i32_0;
                                                    s_i32_0 = ops::i32_load(vm, 0, l183, 0u32)?;
                                                    l191 = s_i32_0;
                                                    s_i32_0 = ops::i32_load(vm, 0, l186, 0u32)?;
                                                    l192 = s_i32_0;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 16usize, 20i32, host)?;
                                                    l193 = s_i32_0;
                                                    ops::i32_store8(vm, 0, l193, 0u32, l188)?;
                                                    ops::i32_store(vm, 0, l193, 4u32, l189)?;
                                                    ops::i32_store(vm, 0, l193, 8u32, l190)?;
                                                    ops::i32_store(vm, 0, l193, 12u32, l191)?;
                                                    ops::i32_store(vm, 0, l193, 16u32, l192)?;
                                                    l194 = l193;
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 17usize, l187, l194, host)?;
                                                    s_i64_0 = ops::i64_load(vm, 0, l186, 8u32)?;
                                                    l9 = s_i64_0;
                                                } else {
                                                    l195 = l23;
                                                    l196 = 2203i32;
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l195, l196, host)?;
                                                    'blk_21: {
                                                        if s_i32_0 != 0 {
                                                            l197 = l0;
                                                            l198 = l9;
                                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 24usize, l197, l198, host)?;
                                                            l199 = s_i32_0;
                                                            l200 = l14;
                                                            s_i32_0 = ops::i32_load(vm, 0, l199, 0u32)?;
                                                            l201 = s_i32_0;
                                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 17usize, l200, l201, host)?;
                                                            s_i64_0 = ops::i64_load(vm, 0, l199, 8u32)?;
                                                            l9 = s_i64_0;
                                                        } else {
                                                            return Err(WasmTrap::Unreachable);
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l202 = 1i32;
    l203 = l1;
    l204 = l9;
    s_i32_0 = ops::i32_load8_u(vm, 0, l8, 0u32)?;
    l205 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l8, 4u32)?;
    l206 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l8, 8u32)?;
    l207 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l8, 12u32)?;
    l208 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 16usize, 16i32, host)?;
    l209 = s_i32_0;
    ops::i32_store(vm, 0, l209, 0u32, ops::i32_add(l209, 16i32))?;
    ops::i32_store(vm, 0, l209, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l209, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l209, 12u32, 1i32)?;
    l210 = l209;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 20usize, l10, host)?;
    l211 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 20usize, l11, host)?;
    l212 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 20usize, l12, host)?;
    l213 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 20usize, l13, host)?;
    l214 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 20usize, l14, host)?;
    l215 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 16usize, 64i32, host)?;
    l216 = s_i32_0;
    ops::i32_store8(vm, 0, l216, 0u32, l202)?;
    ops::i64_store(vm, 0, l216, 8u32, l203)?;
    ops::i64_store(vm, 0, l216, 16u32, l204)?;
    ops::i32_store8(vm, 0, l216, 24u32, l205)?;
    ops::i32_store(vm, 0, l216, 28u32, l206)?;
    ops::i32_store(vm, 0, l216, 32u32, l207)?;
    ops::i32_store(vm, 0, l216, 36u32, l208)?;
    ops::i32_store(vm, 0, l216, 40u32, l210)?;
    ops::i32_store(vm, 0, l216, 44u32, l211)?;
    ops::i32_store(vm, 0, l216, 48u32, l212)?;
    ops::i32_store(vm, 0, l216, 52u32, l213)?;
    ops::i32_store(vm, 0, l216, 56u32, l214)?;
    ops::i32_store(vm, 0, l216, 60u32, l215)?;
    l217 = l216;
    l218 = l9;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 16usize, 16i32, host)?;
    l219 = s_i32_0;
    ops::i32_store(vm, 0, l219, 0u32, l217)?;
    ops::i64_store(vm, 0, l219, 8u32, l218)?;
    l220 = l219;
    return Ok(l220);
    }

    #[inline(never)]
    pub fn f_17defaf40a1d(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut l10: i32 = 0i32;
    let mut l11: i32 = 0i32;
    let mut l12: i32 = 0i32;
    let mut l13: i32 = 0i32;
    let mut l14: i32 = 0i32;
    let mut l15: i32 = 0i32;
    let mut l16: i32 = 0i32;
    let mut l17: i32 = 0i32;
    let mut l18: i32 = 0i32;
    let mut l19: i32 = 0i32;
    let mut l20: i32 = 0i32;
    let mut l21: i32 = 0i32;
    let mut l22: i32 = 0i32;
    let mut l23: i32 = 0i32;
    let mut l24: i32 = 0i32;
    let mut l25: i32 = 0i32;
    let mut l26: i32 = 0i32;
    let mut l27: i32 = 0i32;
    let mut l28: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l1 = l0;
    l2 = 0i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l1, l2, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
            l3 = s_i32_0;
            ops::i32_store(vm, 0, l3, 0u32, ops::i32_add(l3, 16i32))?;
            ops::i32_store(vm, 0, l3, 4u32, 8i32)?;
            ops::i32_store(vm, 0, l3, 8u32, 8i32)?;
            ops::i32_store(vm, 0, l3, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l3, 16u32, 7382634971110077555i64)?;
            l4 = l3;
            return Ok(l4);
        } else {
        }
    }
    l5 = l0;
    l6 = 1i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l5, l6, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
            l7 = s_i32_0;
            ops::i32_store(vm, 0, l7, 0u32, ops::i32_add(l7, 16i32))?;
            ops::i32_store(vm, 0, l7, 4u32, 8i32)?;
            ops::i32_store(vm, 0, l7, 8u32, 8i32)?;
            ops::i32_store(vm, 0, l7, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l7, 16u32, 4049353342795936883i64)?;
            l8 = l7;
            return Ok(l8);
        } else {
        }
    }
    l9 = l0;
    l10 = 2i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l9, l10, host)?;
    'blk_3: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
            l11 = s_i32_0;
            ops::i32_store(vm, 0, l11, 0u32, ops::i32_add(l11, 16i32))?;
            ops::i32_store(vm, 0, l11, 4u32, 8i32)?;
            ops::i32_store(vm, 0, l11, 8u32, 8i32)?;
            ops::i32_store(vm, 0, l11, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l11, 16u32, 4049353394335544435i64)?;
            l12 = l11;
            return Ok(l12);
        } else {
        }
    }
    l13 = l0;
    l14 = 3i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l13, l14, host)?;
    'blk_4: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 26i32, host)?;
            l15 = s_i32_0;
            ops::i32_store(vm, 0, l15, 0u32, ops::i32_add(l15, 16i32))?;
            ops::i32_store(vm, 0, l15, 4u32, 10i32)?;
            ops::i32_store(vm, 0, l15, 8u32, 10i32)?;
            ops::i32_store(vm, 0, l15, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l15, 16u32, 7595155167006454899i64)?;
            ops::i32_store8(vm, 0, l15, 24u32, 110i32)?;
            ops::i32_store8(vm, 0, l15, 25u32, 116i32)?;
            l16 = l15;
            return Ok(l16);
        } else {
        }
    }
    l17 = l0;
    l18 = 4i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l17, l18, host)?;
    'blk_5: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 23i32, host)?;
            l19 = s_i32_0;
            ops::i32_store(vm, 0, l19, 0u32, ops::i32_add(l19, 16i32))?;
            ops::i32_store(vm, 0, l19, 4u32, 7i32)?;
            ops::i32_store(vm, 0, l19, 8u32, 7i32)?;
            ops::i32_store(vm, 0, l19, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l19, 16u32, 115i32)?;
            ops::i32_store8(vm, 0, l19, 17u32, 116i32)?;
            ops::i32_store8(vm, 0, l19, 18u32, 100i32)?;
            ops::i32_store8(vm, 0, l19, 19u32, 47i32)?;
            ops::i32_store8(vm, 0, l19, 20u32, 114i32)?;
            ops::i32_store8(vm, 0, l19, 21u32, 97i32)?;
            ops::i32_store8(vm, 0, l19, 22u32, 116i32)?;
            l20 = l19;
            return Ok(l20);
        } else {
        }
    }
    l21 = l0;
    l22 = 5i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l21, l22, host)?;
    'blk_6: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 25i32, host)?;
            l23 = s_i32_0;
            ops::i32_store(vm, 0, l23, 0u32, ops::i32_add(l23, 16i32))?;
            ops::i32_store(vm, 0, l23, 4u32, 9i32)?;
            ops::i32_store(vm, 0, l23, 8u32, 9i32)?;
            ops::i32_store(vm, 0, l23, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l23, 16u32, 8317413368766166131i64)?;
            ops::i32_store8(vm, 0, l23, 24u32, 116i32)?;
            l24 = l23;
            return Ok(l24);
        } else {
        }
    }
    l25 = l0;
    l26 = 6i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l25, l26, host)?;
    'blk_7: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 23i32, host)?;
            l27 = s_i32_0;
            ops::i32_store(vm, 0, l27, 0u32, ops::i32_add(l27, 16i32))?;
            ops::i32_store(vm, 0, l27, 4u32, 7i32)?;
            ops::i32_store(vm, 0, l27, 8u32, 7i32)?;
            ops::i32_store(vm, 0, l27, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l27, 16u32, 115i32)?;
            ops::i32_store8(vm, 0, l27, 17u32, 116i32)?;
            ops::i32_store8(vm, 0, l27, 18u32, 100i32)?;
            vm.deduct_1(host)?;
            ops::i32_store8(vm, 0, l27, 19u32, 47i32)?;
            ops::i32_store8(vm, 0, l27, 20u32, 100i32)?;
            ops::i32_store8(vm, 0, l27, 21u32, 99i32)?;
            ops::i32_store8(vm, 0, l27, 22u32, 115i32)?;
            l28 = l27;
            return Ok(l28);
        } else {
        }
    }
    return Err(WasmTrap::Unreachable);
    }

    #[inline(never)]
    pub fn f_81aaf577d58e(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut l10: i64 = 0i64;
    let mut l11: i64 = 0i64;
    let mut l12: i32 = 0i32;
    let mut l13: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l2 = l0;
    s_i32_0 = ops::i32_load(vm, 0, l2, 0u32)?;
    l3 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l2, 4u32)?;
    l4 = s_i32_0;
    l5 = 0i32;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l5, l4) != 0 {
                break 'blk_1;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l3, ops::i32_mul(l5, 4i32)), 0u32)?;
            l6 = s_i32_0;
            'blk_3: {
                s_i32_0 = ops::i32_load(vm, 0, l6, 8u32)?;
                l7 = s_i32_0;
                s_i32_0 = ops::i32_load8_u(vm, 0, l7, 0u32)?;
                'blk_4: {
                    if s_i32_0 != 0 {
                        s_i32_0 = ops::i32_load(vm, 0, l7, 4u32)?;
                        l8 = s_i32_0;
                        l9 = l1;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l8, l9, host)?;
                        'blk_5: {
                            if s_i32_0 != 0 {
                                s_i32_0 = ops::i32_load(vm, 0, l6, 12u32)?;
                                s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 2usize, s_i32_0, host)?;
                                l10 = s_i64_0;
                                l11 = 0i64;
                                s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 3usize, l10, l11, host)?;
                            } else {
                                s_i32_0 = 0i32;
                            }
                        }
                    } else {
                        s_i32_0 = 0i32;
                    }
                }
                'blk_6: {
                    if s_i32_0 != 0 {
                        l12 = 1i32;
                        return Ok(l12);
                    } else {
                    }
                }
            }
            l5 = ops::i32_add(l5, 1i32);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l13 = 0i32;
    return Ok(l13);
    }

    #[inline(never)]
    pub fn f_102d2af1469a(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = p3;
    let mut l4: i32 = p4;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut l10: i64 = 0i64;
    let mut l11: i64 = 0i64;
    let mut l12: i64 = 0i64;
    let mut l13: i32 = 0i32;
    let mut l14: i64 = 0i64;
    let mut l15: i32 = 0i32;
    let mut l16: i32 = 0i32;
    let mut l17: i32 = 0i32;
    let mut l18: i64 = 0i64;
    let mut l19: i64 = 0i64;
    let mut l20: i32 = 0i32;
    let mut l21: i32 = 0i32;
    let mut l22: i32 = 0i32;
    let mut l23: i32 = 0i32;
    let mut l24: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l5 = l1;
    l6 = l3;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l6, host)?;
    l7 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l5, l7, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            return Ok(());
        } else {
        }
    }
    l8 = l2;
    l9 = l4;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l8, l9, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            return Ok(());
        } else {
        }
    }
    l10 = 0i64;
    'blk_3: {
        'blk_4: loop {
            vm.deduct_1(host)?;
            l11 = l10;
            s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 4usize, l0, host)?;
            l12 = s_i64_0;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 5usize, l11, l12, host)?;
            if ops::i32_eqz(s_i32_0) != 0 {
                break 'blk_3;
            }
            l13 = l0;
            l14 = l10;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l13, l14, host)?;
            l15 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l15, 4u32)?;
            l16 = s_i32_0;
            l17 = l4;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l16, l17, host)?;
            'blk_5: {
                if s_i32_0 != 0 {
                    return Ok(());
                } else {
                }
            }
            l18 = l10;
            l19 = 1i64;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 8usize, l18, l19, host)?;
            l10 = s_i64_0;
            continue 'blk_4;
            break 'blk_4;
        }
    }
    l20 = l0;
    l21 = l3;
    l22 = l4;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 8i32, host)?;
    l23 = s_i32_0;
    ops::i32_store8(vm, 0, l23, 0u32, l21)?;
    ops::i32_store(vm, 0, l23, 4u32, l22)?;
    l24 = l23;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l20, l24, host)?;
    return Ok(());
    }

    #[inline(never)]
    pub fn f_006115e2f149_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_void, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = p3;
    let mut l4: i32 = p4;
    let mut l5: i64 = p5;
    let mut l6: i64 = 0i64;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut l10: i32 = 0i32;
    let mut l11: i32 = 0i32;
    let mut l12: i32 = 0i32;
    let mut l13: i32 = 0i32;
    let mut l14: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l6 = l5;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, l6, host)?;
    l7 = s_i32_0;
    l8 = l1;
    l9 = l2;
    l10 = l3;
    l11 = l4;
    l12 = l7;
    dispatch.call_p_i32_i32_i32_i32_i32_ret_void(vm, c_map, 2usize, l8, l9, l10, l11, l12, host)?;
    l13 = l0;
    l14 = l7;
    let __t0 = l13;
    let __t1 = l14;
    return dispatch.tail_step_p_i32_i32_ret_void(c_map, 3usize, __t0, __t1);
    }

    #[inline(never)]
    pub fn f_006115e2f149(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
        let step = Self::f_006115e2f149_step(vm, dispatch, g_map, c_map, p0, p1, p2, p3, p4, p5, host)?;
        dispatch.trampoline_void(vm, step, host)
    }

    #[inline(never)]
    pub fn f_c41548ff9f0a(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = p3;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i64 = 0i64;
    let mut l7: i64 = 0i64;
    let mut l8: i64 = 0i64;
    let mut l9: i32 = 0i32;
    let mut l10: i64 = 0i64;
    let mut l11: i32 = 0i32;
    let mut l12: i32 = 0i32;
    let mut l13: i32 = 0i32;
    let mut l14: i64 = 0i64;
    let mut l15: i64 = 0i64;
    let mut l16: i32 = 0i32;
    let mut l17: i32 = 0i32;
    let mut l18: i32 = 0i32;
    let mut l19: i32 = 0i32;
    let mut l20: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l4 = l1;
    l5 = l3;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l4, l5, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            return Ok(());
        } else {
        }
    }
    l6 = 0i64;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            l7 = l6;
            s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 2usize, l0, host)?;
            l8 = s_i64_0;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 3usize, l7, l8, host)?;
            if ops::i32_eqz(s_i32_0) != 0 {
                break 'blk_2;
            }
            l9 = l0;
            l10 = l6;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l9, l10, host)?;
            l11 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l11, 4u32)?;
            l12 = s_i32_0;
            l13 = l3;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l12, l13, host)?;
            'blk_4: {
                if s_i32_0 != 0 {
                    return Ok(());
                } else {
                }
            }
            l14 = l6;
            l15 = 1i64;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l14, l15, host)?;
            l6 = s_i64_0;
            continue 'blk_3;
            break 'blk_3;
        }
    }
    l16 = l0;
    l17 = l2;
    l18 = l3;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 8i32, host)?;
    l19 = s_i32_0;
    ops::i32_store(vm, 0, l19, 0u32, l17)?;
    ops::i32_store(vm, 0, l19, 4u32, l18)?;
    l20 = l19;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l16, l20, host)?;
    return Ok(());
    }

    #[inline(never)]
    pub fn f_cfb1f76c67ae(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = p3;
    let mut l4: i32 = p4;
    let mut l5: i64 = 0i64;
    let mut l6: i64 = 0i64;
    let mut l7: i64 = 0i64;
    let mut l8: i32 = 0i32;
    let mut l9: i64 = 0i64;
    let mut l10: i32 = 0i32;
    let mut l11: i32 = 0i32;
    let mut l12: i32 = 0i32;
    let mut l13: i32 = 0i32;
    let mut l14: i32 = 0i32;
    let mut l15: i32 = 0i32;
    let mut l16: i64 = 0i64;
    let mut l17: i64 = 0i64;
    let mut l18: i32 = 0i32;
    let mut l19: i32 = 0i32;
    let mut l20: i64 = 0i64;
    let mut l21: i32 = 0i32;
    let mut l22: i32 = 0i32;
    let mut l23: i32 = 0i32;
    let mut l24: i32 = 0i32;
    let mut l25: i32 = 0i32;
    let mut l26: i32 = 0i32;
    let mut l27: i32 = 0i32;
    let mut l28: i32 = 0i32;
    let mut l29: i32 = 0i32;
    let mut l30: i32 = 0i32;
    let mut l31: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l5 = 0i64;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            l6 = l5;
            s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l0, host)?;
            l7 = s_i64_0;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, l6, l7, host)?;
            if ops::i32_eqz(s_i32_0) != 0 {
                break 'blk_1;
            }
            l8 = l0;
            l9 = l5;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l8, l9, host)?;
            l10 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l10, 0u32)?;
            l11 = s_i32_0;
            l12 = l1;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l11, l12, host)?;
            'blk_3: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l10, 4u32)?;
                    l13 = s_i32_0;
                    l14 = l2;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l13, l14, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_4: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l10, 8u32)?;
                    l15 = s_i32_0;
                    return Ok(l15);
                } else {
                }
            }
            l16 = l5;
            l17 = 1i64;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l16, l17, host)?;
            l5 = s_i64_0;
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 25i32, host)?;
    l18 = s_i32_0;
    ops::i32_store(vm, 0, l18, 0u32, ops::i32_add(l18, 16i32))?;
    ops::i32_store(vm, 0, l18, 4u32, 9i32)?;
    ops::i32_store(vm, 0, l18, 8u32, 9i32)?;
    ops::i32_store(vm, 0, l18, 12u32, 1i32)?;
    ops::i64_store(vm, 0, l18, 16u32, 8101247163372363615i64)?;
    ops::i32_store8(vm, 0, l18, 24u32, 95i32)?;
    l19 = l18;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l0, host)?;
    l20 = s_i64_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 8usize, l20, host)?;
    l21 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l19, l21, host)?;
    l22 = s_i32_0;
    l23 = l0;
    l24 = l1;
    l25 = l2;
    l26 = l22;
    l27 = l3;
    l28 = l4;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 20i32, host)?;
    l29 = s_i32_0;
    ops::i32_store8(vm, 0, l29, 0u32, l24)?;
    ops::i32_store(vm, 0, l29, 4u32, l25)?;
    ops::i32_store(vm, 0, l29, 8u32, l26)?;
    ops::i32_store(vm, 0, l29, 12u32, l27)?;
    ops::i32_store(vm, 0, l29, 16u32, l28)?;
    l30 = l29;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l23, l30, host)?;
    l31 = l22;
    return Ok(l31);
    }

    #[inline(never)]
    pub fn f_bf20c03f463a(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut l10: i32 = 0i32;
    let mut l11: i32 = 0i32;
    let mut l12: i32 = 0i32;
    let mut l13: i32 = 0i32;
    let mut l14: i32 = 0i32;
    let mut l15: i32 = 0i32;
    let mut l16: i32 = 0i32;
    let mut l17: i32 = 0i32;
    let mut l18: i32 = 0i32;
    let mut l19: i32 = 0i32;
    let mut l20: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l3 = l0;
    s_i32_0 = ops::i32_load(vm, 0, l3, 0u32)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l3, 4u32)?;
    l5 = s_i32_0;
    l6 = 0i32;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l6, l5) != 0 {
                break 'blk_1;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l4, ops::i32_mul(l6, 4i32)), 0u32)?;
            l7 = s_i32_0;
            'blk_3: {
                s_i32_0 = ops::i32_load8_u(vm, 0, l7, 4u32)?;
                l8 = s_i32_0;
                l9 = l1;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l8, l9, host)?;
                'blk_4: {
                    if s_i32_0 != 0 {
                        s_i32_0 = ops::i32_load(vm, 0, l7, 8u32)?;
                        l10 = s_i32_0;
                        l11 = l2;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l10, l11, host)?;
                    } else {
                        s_i32_0 = 0i32;
                    }
                }
                'blk_5: {
                    if s_i32_0 != 0 {
                        l12 = 1i32;
                        s_i32_0 = ops::i32_load(vm, 0, l7, 0u32)?;
                        l13 = s_i32_0;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                        l14 = s_i32_0;
                        ops::i32_store8(vm, 0, l14, 0u32, l12)?;
                        ops::i32_store(vm, 0, l14, 4u32, l13)?;
                        l15 = l14;
                        return Ok(l15);
                    } else {
                    }
                }
            }
            l6 = ops::i32_add(l6, 1i32);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l16 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l17 = s_i32_0;
    ops::i32_store(vm, 0, l17, 0u32, ops::i32_add(l17, 16i32))?;
    ops::i32_store(vm, 0, l17, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l17, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l17, 12u32, 1i32)?;
    l18 = l17;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
    l19 = s_i32_0;
    ops::i32_store8(vm, 0, l19, 0u32, l16)?;
    ops::i32_store(vm, 0, l19, 4u32, l18)?;
    l20 = l19;
    return Ok(l20);
    }

    #[inline(never)]
    pub fn f_9552ca735322(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i64 = 0i64;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i64 = 0i64;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut l10: i32 = 0i32;
    let mut l11: i32 = 0i32;
    let mut l12: i32 = 0i32;
    let mut l13: i32 = 0i32;
    let mut l14: i32 = 0i32;
    let mut l15: i32 = 0i32;
    let mut l16: i32 = 0i32;
    let mut l17: i32 = 0i32;
    let mut l18: i64 = 0i64;
    let mut l19: i32 = 0i32;
    let mut l20: i32 = 0i32;
    let mut l21: i32 = 0i32;
    let mut l22: i32 = 0i32;
    let mut l23: i32 = 0i32;
    let mut l24: i32 = 0i32;
    let mut l25: i32 = 0i32;
    let mut l26: i32 = 0i32;
    let mut l27: i32 = 0i32;
    let mut l28: i32 = 0i32;
    let mut l29: i64 = 0i64;
    let mut l30: i32 = 0i32;
    let mut l31: i32 = 0i32;
    let mut l32: i32 = 0i32;
    let mut l33: i32 = 0i32;
    let mut l34: i32 = 0i32;
    let mut l35: i32 = 0i32;
    let mut l36: i32 = 0i32;
    let mut l37: i32 = 0i32;
    let mut l38: i32 = 0i32;
    let mut l39: i32 = 0i32;
    let mut l40: i64 = 0i64;
    let mut l41: i32 = 0i32;
    let mut l42: i32 = 0i32;
    let mut l43: i32 = 0i32;
    let mut l44: i32 = 0i32;
    let mut l45: i32 = 0i32;
    let mut l46: i32 = 0i32;
    let mut l47: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l2, host)?;
    l3 = s_i64_0;
    l4 = l1;
    l5 = 0i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l4, l5, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l0, 12u32)?;
            l6 = s_i32_0;
            l7 = l3;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l6, l7, host)?;
            l8 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l8, 0u32)?;
            l9 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l8, 4u32)?;
            l10 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l8, 8u32)?;
            l11 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l8, 12u32)?;
            l12 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l13 = s_i32_0;
            ops::i32_store(vm, 0, l13, 0u32, l9)?;
            ops::i32_store8(vm, 0, l13, 4u32, l10)?;
            ops::i32_store(vm, 0, l13, 8u32, l11)?;
            ops::i32_store(vm, 0, l13, 12u32, l12)?;
            l14 = l13;
            return Ok(l14);
        } else {
        }
    }
    l15 = l1;
    l16 = 1i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l15, l16, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l0, 16u32)?;
            l17 = s_i32_0;
            l18 = l3;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l17, l18, host)?;
            l19 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l19, 0u32)?;
            l20 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l19, 4u32)?;
            l21 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l19, 8u32)?;
            l22 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l19, 12u32)?;
            l23 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l24 = s_i32_0;
            ops::i32_store(vm, 0, l24, 0u32, l20)?;
            ops::i32_store8(vm, 0, l24, 4u32, l21)?;
            ops::i32_store(vm, 0, l24, 8u32, l22)?;
            ops::i32_store(vm, 0, l24, 12u32, l23)?;
            l25 = l24;
            return Ok(l25);
        } else {
        }
    }
    l26 = l1;
    l27 = 2i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l26, l27, host)?;
    'blk_3: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l0, 20u32)?;
            l28 = s_i32_0;
            l29 = l3;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l28, l29, host)?;
            l30 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l30, 0u32)?;
            l31 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l30, 4u32)?;
            l32 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l30, 8u32)?;
            l33 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l30, 12u32)?;
            l34 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l35 = s_i32_0;
            ops::i32_store(vm, 0, l35, 0u32, l31)?;
            ops::i32_store8(vm, 0, l35, 4u32, l32)?;
            ops::i32_store(vm, 0, l35, 8u32, l33)?;
            ops::i32_store(vm, 0, l35, 12u32, l34)?;
            l36 = l35;
            return Ok(l36);
        } else {
        }
    }
    l37 = l1;
    l38 = 3i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l37, l38, host)?;
    'blk_4: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l0, 24u32)?;
            l39 = s_i32_0;
            l40 = l3;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l39, l40, host)?;
            l41 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l41, 0u32)?;
            l42 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l41, 4u32)?;
            l43 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l41, 8u32)?;
            l44 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l41, 12u32)?;
            l45 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l46 = s_i32_0;
            ops::i32_store(vm, 0, l46, 0u32, l42)?;
            ops::i32_store8(vm, 0, l46, 4u32, l43)?;
            ops::i32_store(vm, 0, l46, 8u32, l44)?;
            ops::i32_store(vm, 0, l46, 12u32, l45)?;
            l47 = l46;
            return Ok(l47);
        } else {
        }
    }
    return Err(WasmTrap::Unreachable);
    }

    #[inline(never)]
    pub fn f_5706b41859e8_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, p6: i32, p7: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_void, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = p3;
    let mut l4: i32 = p4;
    let mut l5: i32 = p5;
    let mut l6: i32 = p6;
    let mut l7: i32 = p7;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut l10: i32 = 0i32;
    let mut l11: i32 = 0i32;
    let mut l12: i32 = 0i32;
    let mut l13: i32 = 0i32;
    let mut l14: i32 = 0i32;
    let mut l15: i32 = 0i32;
    let mut l16: i32 = 0i32;
    let mut l17: i32 = 0i32;
    let mut l18: i32 = 0i32;
    let mut l19: i32 = 0i32;
    let mut l20: i64 = 0i64;
    let mut l21: i32 = 0i32;
    let mut l22: i32 = 0i32;
    let mut l23: i32 = 0i32;
    let mut l24: i32 = 0i32;
    let mut l25: i32 = 0i32;
    let mut l26: i32 = 0i32;
    let mut l27: i32 = 0i32;
    let mut l28: i32 = 0i32;
    let mut l29: i32 = 0i32;
    let mut l30: i32 = 0i32;
    let mut l31: i32 = 0i32;
    let mut l32: i32 = 0i32;
    let mut l33: i32 = 0i32;
    let mut l34: i32 = 0i32;
    let mut l35: i32 = 0i32;
    let mut l36: i32 = 0i32;
    let mut l37: i32 = 0i32;
    let mut l38: i32 = 0i32;
    let mut l39: i32 = 0i32;
    let mut l40: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l8 = l1;
    l9 = l6;
    l10 = l7;
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 1usize, l8, l9, l10, host)?;
    l11 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l11, 0u32)?;
    l12 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l11, 8u32)?;
    l13 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l11, 12u32)?;
    l14 = s_i32_0;
    l15 = l12;
    s_i32_0 = ops::i32_load(vm, 0, l2, 0u32)?;
    l16 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l15, l16, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l17 = l0;
            l18 = l14;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l17, l18, host)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_void::Done(()));
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
    l19 = s_i32_0;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 4usize, l12, host)?;
    l20 = s_i64_0;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l19, l20, host)?;
    l21 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l13, 0u32)?;
    'blk_2: {
        if s_i32_0 != 0 {
            l22 = l4;
            l23 = l3;
            l24 = l21;
            s_i32_0 = ops::i32_load(vm, 0, l13, 4u32)?;
            l25 = s_i32_0;
            dispatch.call_p_i32_i32_i32_i32_ret_void(vm, c_map, 6usize, l22, l23, l24, l25, host)?;
            l26 = l0;
            s_i32_0 = ops::i32_load(vm, 0, l13, 4u32)?;
            l27 = s_i32_0;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l26, l27, host)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_void::Done(()));
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l2, 4u32)?;
    l28 = s_i32_0;
    l29 = l6;
    l30 = l7;
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 8usize, l28, l29, l30, host)?;
    l31 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l31, 0u32)?;
    'blk_3: {
        if s_i32_0 != 0 {
            l32 = l0;
            s_i32_0 = ops::i32_load(vm, 0, l31, 4u32)?;
            l33 = s_i32_0;
            let __t0 = l32;
            let __t1 = l33;
            return dispatch.tail_step_p_i32_i32_ret_void(c_map, 3usize, __t0, __t1);
        } else {
            l34 = l0;
            l35 = l5;
            l36 = l6;
            l37 = l7;
            l38 = l21;
            l39 = l14;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 9usize, l35, l36, l37, l38, l39, host)?;
            l40 = s_i32_0;
            let __t2 = l34;
            let __t3 = l40;
            return dispatch.tail_step_p_i32_i32_ret_void(c_map, 3usize, __t2, __t3);
        }
    }
    return Err(WasmTrap::Unreachable);
    }

    #[inline(never)]
    pub fn f_5706b41859e8(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, p6: i32, p7: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
        let step = Self::f_5706b41859e8_step(vm, dispatch, g_map, c_map, p0, p1, p2, p3, p4, p5, p6, p7, host)?;
        dispatch.trampoline_void(vm, step, host)
    }

    #[inline(never)]
    pub fn f_e0834b204aaf(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, p6: i32, p7: i32, p8: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = p3;
    let mut l4: i32 = p4;
    let mut l5: i32 = p5;
    let mut l6: i32 = p6;
    let mut l7: i32 = p7;
    let mut l8: i32 = p8;
    let mut l9: i32 = 0i32;
    let mut l10: i32 = 0i32;
    let mut l11: i32 = 0i32;
    let mut l12: i32 = 0i32;
    let mut l13: i32 = 0i32;
    let mut l14: i32 = 0i32;
    let mut l15: i32 = 0i32;
    let mut l16: i32 = 0i32;
    let mut l17: i32 = 0i32;
    let mut l18: i32 = 0i32;
    let mut l19: i32 = 0i32;
    let mut l20: i32 = 0i32;
    let mut l21: i32 = 0i32;
    let mut l22: i32 = 0i32;
    let mut l23: i32 = 0i32;
    let mut l24: i32 = 0i32;
    let mut l25: i32 = 0i32;
    let mut l26: i32 = 0i32;
    let mut l27: i32 = 0i32;
    let mut l28: i32 = 0i32;
    let mut l29: i32 = 0i32;
    let mut l30: i32 = 0i32;
    let mut l31: i32 = 0i32;
    let mut l32: i32 = 0i32;
    let mut l33: i32 = 0i32;
    let mut l34: i32 = 0i32;
    let mut l35: i32 = 0i32;
    let mut l36: i32 = 0i32;
    let mut l37: i32 = 0i32;
    let mut l38: i32 = 0i32;
    let mut l39: i32 = 0i32;
    let mut l40: i32 = 0i32;
    let mut l41: i32 = 0i32;
    let mut l42: i32 = 0i32;
    let mut l43: i32 = 0i32;
    let mut l44: i32 = 0i32;
    let mut l45: i32 = 0i32;
    let mut l46: i32 = 0i32;
    let mut l47: i32 = 0i32;
    let mut l48: i32 = 0i32;
    let mut l49: i32 = 0i32;
    let mut l50: i32 = 0i32;
    let mut l51: i64 = 0i64;
    let mut l52: i32 = 0i32;
    let mut l53: i32 = 0i32;
    let mut l54: i32 = 0i32;
    let mut l55: i32 = 0i32;
    let mut l56: i32 = 0i32;
    let mut l57: i32 = 0i32;
    let mut l58: i32 = 0i32;
    let mut l59: i32 = 0i32;
    let mut l60: i32 = 0i32;
    let mut l61: i64 = 0i64;
    let mut l62: i32 = 0i32;
    let mut l63: i32 = 0i32;
    let mut l64: i32 = 0i32;
    let mut l65: i32 = 0i32;
    let mut l66: i32 = 0i32;
    let mut l67: i32 = 0i32;
    let mut l68: i32 = 0i32;
    let mut l69: i32 = 0i32;
    let mut l70: i32 = 0i32;
    let mut l71: i64 = 0i64;
    let mut l72: i32 = 0i32;
    let mut l73: i32 = 0i32;
    let mut l74: i32 = 0i32;
    let mut l75: i32 = 0i32;
    let mut l76: i32 = 0i32;
    let mut l77: i32 = 0i32;
    let mut l78: i32 = 0i32;
    let mut l79: i32 = 0i32;
    let mut l80: i32 = 0i32;
    let mut l81: i64 = 0i64;
    let mut l82: i32 = 0i32;
    let mut l83: i32 = 0i32;
    let mut l84: i32 = 0i32;
    let mut l85: i32 = 0i32;
    let mut l86: i32 = 0i32;
    let mut l87: i32 = 0i32;
    let mut l88: i32 = 0i32;
    let mut l89: i32 = 0i32;
    let mut l90: i32 = 0i32;
    let mut l91: i64 = 0i64;
    let mut l92: i32 = 0i32;
    let mut l93: i32 = 0i32;
    let mut l94: i32 = 0i32;
    let mut l95: i32 = 0i32;
    let mut l96: i32 = 0i32;
    let mut l97: i32 = 0i32;
    let mut l98: i32 = 0i32;
    let mut l99: i32 = 0i32;
    let mut l100: i32 = 0i32;
    let mut l101: i32 = 0i32;
    let mut l102: i32 = 0i32;
    let mut l103: i32 = 0i32;
    let mut l104: i32 = 0i32;
    let mut l105: i64 = 0i64;
    let mut l106: i32 = 0i32;
    let mut l107: i32 = 0i32;
    let mut l108: i32 = 0i32;
    let mut l109: i32 = 0i32;
    let mut l110: i32 = 0i32;
    let mut l111: i32 = 0i32;
    let mut l112: i32 = 0i32;
    let mut l113: i32 = 0i32;
    let mut l114: i32 = 0i32;
    let mut l115: i32 = 0i32;
    let mut l116: i32 = 0i32;
    let mut l117: i32 = 0i32;
    let mut l118: i32 = 0i32;
    let mut l119: i32 = 0i32;
    let mut l120: i32 = 0i32;
    let mut l121: i32 = 0i32;
    let mut l122: i32 = 0i32;
    let mut l123: i32 = 0i32;
    let mut l124: i32 = 0i32;
    let mut l125: i32 = 0i32;
    let mut l126: i32 = 0i32;
    let mut l127: i64 = 0i64;
    let mut l128: i32 = 0i32;
    let mut l129: i32 = 0i32;
    let mut l130: i32 = 0i32;
    let mut l131: i32 = 0i32;
    let mut l132: i32 = 0i32;
    let mut l133: i32 = 0i32;
    let mut l134: i32 = 0i32;
    let mut l135: i32 = 0i32;
    let mut l136: i32 = 0i32;
    let mut l137: i32 = 0i32;
    let mut l138: i32 = 0i32;
    let mut l139: i32 = 0i32;
    let mut l140: i32 = 0i32;
    let mut l141: i32 = 0i32;
    let mut l142: i64 = 0i64;
    let mut l143: i64 = 0i64;
    let mut l144: i64 = 0i64;
    let mut l145: i64 = 0i64;
    let mut l146: i64 = 0i64;
    let mut l147: i32 = 0i32;
    let mut l148: i32 = 0i32;
    let mut l149: i32 = 0i32;
    let mut l150: i32 = 0i32;
    let mut l151: i32 = 0i32;
    let mut l152: i32 = 0i32;
    let mut l153: i32 = 0i32;
    let mut l154: i32 = 0i32;
    let mut l155: i32 = 0i32;
    let mut l156: i32 = 0i32;
    let mut l157: i32 = 0i32;
    let mut l158: i64 = 0i64;
    let mut l159: i32 = 0i32;
    let mut l160: i64 = 0i64;
    let mut l161: i64 = 0i64;
    let mut l162: i32 = 0i32;
    let mut l163: i32 = 0i32;
    let mut l164: i32 = 0i32;
    let mut l165: i32 = 0i32;
    let mut l166: i32 = 0i32;
    let mut l167: i32 = 0i32;
    let mut l168: i32 = 0i32;
    let mut l169: i32 = 0i32;
    let mut l170: i32 = 0i32;
    let mut l171: i32 = 0i32;
    let mut l172: i32 = 0i32;
    let mut l173: i32 = 0i32;
    let mut l174: i32 = 0i32;
    let mut l175: i32 = 0i32;
    let mut l176: i32 = 0i32;
    let mut l177: i32 = 0i32;
    let mut l178: i32 = 0i32;
    let mut l179: i32 = 0i32;
    let mut l180: i32 = 0i32;
    let mut l181: i32 = 0i32;
    let mut l182: i32 = 0i32;
    let mut l183: i32 = 0i32;
    let mut l184: i32 = 0i32;
    let mut l185: i32 = 0i32;
    let mut l186: i32 = 0i32;
    let mut l187: i32 = 0i32;
    let mut l188: i32 = 0i32;
    let mut l189: i64 = 0i64;
    let mut l190: i32 = 0i32;
    let mut l191: i32 = 0i32;
    let mut l192: i32 = 0i32;
    let mut l193: i32 = 0i32;
    let mut l194: i32 = 0i32;
    let mut l195: i32 = 0i32;
    let mut l196: i64 = 0i64;
    let mut l197: i32 = 0i32;
    let mut l198: i32 = 0i32;
    let mut l199: i32 = 0i32;
    let mut l200: i32 = 0i32;
    let mut l201: i32 = 0i32;
    let mut l202: i32 = 0i32;
    let mut l203: i32 = 0i32;
    let mut l204: i32 = 0i32;
    let mut l205: i32 = 0i32;
    let mut l206: i32 = 0i32;
    let mut l207: i32 = 0i32;
    let mut l208: i32 = 0i32;
    let mut l209: i32 = 0i32;
    let mut l210: i32 = 0i32;
    let mut l211: i32 = 0i32;
    let mut l212: i32 = 0i32;
    let mut l213: i32 = 0i32;
    let mut l214: i32 = 0i32;
    let mut l215: i32 = 0i32;
    let mut l216: i32 = 0i32;
    let mut l217: i32 = 0i32;
    let mut l218: i32 = 0i32;
    let mut l219: i32 = 0i32;
    let mut l220: i32 = 0i32;
    let mut l221: i32 = 0i32;
    let mut l222: i32 = 0i32;
    let mut l223: i32 = 0i32;
    let mut l224: i32 = 0i32;
    let mut l225: i32 = 0i32;
    let mut l226: i32 = 0i32;
    let mut l227: i32 = 0i32;
    let mut l228: i32 = 0i32;
    let mut l229: i32 = 0i32;
    let mut l230: i32 = 0i32;
    let mut l231: i32 = 0i32;
    let mut l232: i32 = 0i32;
    let mut l233: i32 = 0i32;
    let mut l234: i32 = 0i32;
    let mut l235: i32 = 0i32;
    let mut l236: i32 = 0i32;
    let mut l237: i32 = 0i32;
    let mut l238: i32 = 0i32;
    let mut l239: i32 = 0i32;
    let mut l240: i32 = 0i32;
    let mut l241: i32 = 0i32;
    let mut l242: i32 = 0i32;
    let mut l243: i32 = 0i32;
    let mut l244: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load8_u(vm, 0, l8, 0u32)?;
    l9 = s_i32_0;
    l10 = l9;
    l11 = 0i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l10, l11, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l12 = l0;
            l13 = 1425i32;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l12, l13, host)?;
            return Ok(());
        } else {
        }
    }
    l14 = l9;
    l15 = 1i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l14, l15, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            l16 = l0;
            l17 = 1426i32;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l16, l17, host)?;
            return Ok(());
        } else {
        }
    }
    l18 = l9;
    l19 = 2i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l18, l19, host)?;
    'blk_3: {
        if s_i32_0 != 0 {
            l20 = l0;
            l21 = 1424i32;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l20, l21, host)?;
            return Ok(());
        } else {
        }
    }
    l22 = l9;
    l23 = 3i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l22, l23, host)?;
    'blk_4: {
        if s_i32_0 != 0 {
            l24 = l0;
            l25 = 203i32;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l24, l25, host)?;
            return Ok(());
        } else {
        }
    }
    l26 = l9;
    l27 = 4i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l26, l27, host)?;
    'blk_5: {
        if s_i32_0 != 0 {
            l28 = l0;
            l29 = 208i32;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l28, l29, host)?;
            return Ok(());
        } else {
        }
    }
    l30 = l9;
    l31 = 5i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l30, l31, host)?;
    'blk_6: {
        if s_i32_0 != 0 {
            l32 = l0;
            l33 = 207i32;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l32, l33, host)?;
            return Ok(());
        } else {
        }
    }
    l34 = l9;
    l35 = 6i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l34, l35, host)?;
    'blk_7: {
        if s_i32_0 != 0 {
            l36 = l0;
            l37 = 210i32;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l36, l37, host)?;
            return Ok(());
        } else {
        }
    }
    l38 = l9;
    l39 = 7i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l38, l39, host)?;
    'blk_8: {
        if s_i32_0 != 0 {
            l40 = l0;
            l41 = 209i32;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l40, l41, host)?;
            return Ok(());
        } else {
        }
    }
    l42 = l9;
    l43 = 8i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l42, l43, host)?;
    'blk_9: {
        if s_i32_0 != 0 {
            l44 = l0;
            l45 = 2673i32;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l44, l45, host)?;
            l46 = l0;
            l47 = l5;
            l48 = l3;
            l49 = l4;
            l50 = 1i32;
            l51 = 8589980642i64;
            dispatch.call_p_i32_i32_i32_i32_i32_i64_ret_void(vm, c_map, 4usize, l46, l47, l48, l49, l50, l51, host)?;
            return Ok(());
        } else {
        }
    }
    l52 = l9;
    l53 = 9i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l52, l53, host)?;
    'blk_10: {
        if s_i32_0 != 0 {
            l54 = l0;
            l55 = 2673i32;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l54, l55, host)?;
            l56 = l0;
            l57 = l5;
            l58 = l3;
            l59 = l4;
            l60 = 2i32;
            l61 = 8589980643i64;
            dispatch.call_p_i32_i32_i32_i32_i32_i64_ret_void(vm, c_map, 4usize, l56, l57, l58, l59, l60, l61, host)?;
            return Ok(());
        } else {
        }
    }
    l62 = l9;
    l63 = 10i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l62, l63, host)?;
    'blk_11: {
        if s_i32_0 != 0 {
            l64 = l0;
            l65 = 2673i32;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l64, l65, host)?;
            l66 = l0;
            l67 = l5;
            l68 = l3;
            l69 = l4;
            l70 = 3i32;
            l71 = 8589982082i64;
            dispatch.call_p_i32_i32_i32_i32_i32_i64_ret_void(vm, c_map, 4usize, l66, l67, l68, l69, l70, l71, host)?;
            return Ok(());
        } else {
        }
    }
    l72 = l9;
    l73 = 11i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l72, l73, host)?;
    'blk_12: {
        if s_i32_0 != 0 {
            l74 = l0;
            l75 = 2673i32;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l74, l75, host)?;
            l76 = l0;
            l77 = l5;
            vm.deduct_1(host)?;
            l78 = l3;
            l79 = l4;
            l80 = 4i32;
            l81 = 8589982083i64;
            dispatch.call_p_i32_i32_i32_i32_i32_i64_ret_void(vm, c_map, 4usize, l76, l77, l78, l79, l80, l81, host)?;
            return Ok(());
        } else {
        }
    }
    l82 = l9;
    l83 = 12i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l82, l83, host)?;
    'blk_13: {
        if s_i32_0 != 0 {
            l84 = l0;
            vm.deduct_1(host)?;
            l85 = 2673i32;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l84, l85, host)?;
            l86 = l0;
            l87 = l5;
            l88 = l3;
            l89 = l4;
            l90 = 0i32;
            l91 = 8589980641i64;
            dispatch.call_p_i32_i32_i32_i32_i32_i64_ret_void(vm, c_map, 4usize, l86, l87, l88, l89, l90, l91, host)?;
            return Ok(());
        } else {
        }
    }
    l92 = l9;
    vm.deduct_1(host)?;
    l93 = 13i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l92, l93, host)?;
    'blk_14: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            l94 = l9;
            l95 = 14i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l94, l95, host)?;
        }
    }
    'blk_15: {
        if s_i32_0 != 0 {
            l96 = l0;
            l97 = 2576i32;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l96, l97, host)?;
            l98 = l0;
            l99 = 2673i32;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l98, l99, host)?;
            l100 = l0;
            l101 = l5;
            l102 = l3;
            l103 = l4;
            l104 = 0i32;
            l105 = 8589980641i64;
            dispatch.call_p_i32_i32_i32_i32_i32_i64_ret_void(vm, c_map, 4usize, l100, l101, l102, l103, l104, l105, host)?;
            return Ok(());
        } else {
        }
    }
    l106 = l9;
    l107 = 15i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l106, l107, host)?;
    'blk_16: {
        if s_i32_0 != 0 {
            l108 = l0;
            l109 = 203i32;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l108, l109, host)?;
            return Ok(());
        } else {
        }
    }
    l110 = l9;
    l111 = 16i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l110, l111, host)?;
    'blk_17: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            l112 = l9;
            l113 = 17i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l112, l113, host)?;
        }
    }
    'blk_18: {
        if s_i32_0 != 0 {
            l114 = l0;
            l115 = l9;
            l116 = 16i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l115, l116, host)?;
            'blk_19: {
                if s_i32_0 != 0 {
                    s_i32_0 = 2576i32;
                } else {
                    s_i32_0 = 2577i32;
                }
            }
            l117 = s_i32_0;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l114, l117, host)?;
            l118 = l0;
            l119 = l1;
            l120 = l2;
            l121 = l3;
            l122 = l4;
            l123 = l5;
            l124 = l6;
            l125 = l7;
            s_i32_0 = ops::i32_load(vm, 0, l8, 8u32)?;
            l126 = s_i32_0;
            l127 = 0i64;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l126, l127, host)?;
            l128 = s_i32_0;
            vm.enter_call()?;
            let __call_res = Self::f_e0834b204aaf(vm, dispatch, g_map, c_map, l118, l119, l120, l121, l122, l123, l124, l125, l128, host);
            vm.exit_call();
            __call_res?;
            return Ok(());
        } else {
        }
    }
    l129 = l9;
    l130 = 18i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l129, l130, host)?;
    'blk_20: {
        if s_i32_0 != 0 {
            l131 = l0;
            l132 = 2672i32;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l131, l132, host)?;
            l133 = l0;
            l134 = 310i32;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l133, l134, host)?;
            l135 = l0;
            l136 = 262i32;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l135, l136, host)?;
            l137 = l0;
            l138 = 275i32;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l137, l138, host)?;
            l139 = l0;
            l140 = 263i32;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l139, l140, host)?;
            s_i32_0 = ops::i32_load(vm, 0, l8, 8u32)?;
            l141 = s_i32_0;
            l142 = 0i64;
            'blk_21: {
                'blk_22: loop {
                    vm.deduct_1(host)?;
                    l143 = l142;
                    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 6usize, l141, host)?;
                    l144 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 7usize, l143, l144, host)?;
                    if ops::i32_eqz(s_i32_0) != 0 {
                        break 'blk_21;
                    }
                    l145 = l142;
                    l146 = 0i64;
                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 8usize, l145, l146, host)?;
                    'blk_23: {
                        if s_i32_0 != 0 {
                            l147 = l0;
                            l148 = 312i32;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l147, l148, host)?;
                        } else {
                        }
                    }
                    l149 = l0;
                    l150 = l1;
                    l151 = l2;
                    l152 = l3;
                    l153 = l4;
                    l154 = l5;
                    l155 = l6;
                    l156 = l7;
                    l157 = l141;
                    l158 = l142;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l157, l158, host)?;
                    l159 = s_i32_0;
                    vm.enter_call()?;
                    let __call_res = Self::f_e0834b204aaf(vm, dispatch, g_map, c_map, l149, l150, l151, l152, l153, l154, l155, l156, l159, host);
                    vm.exit_call();
                    __call_res?;
                    l160 = l142;
                    l161 = 1i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 9usize, l160, l161, host)?;
                    l142 = s_i64_0;
                    continue 'blk_22;
                    break 'blk_22;
                }
            }
            l162 = l0;
            l163 = 311i32;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l162, l163, host)?;
            return Ok(());
        } else {
        }
    }
    l164 = l9;
    l165 = 19i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l164, l165, host)?;
    'blk_24: {
        if s_i32_0 != 0 {
            l166 = l0;
            l167 = 2672i32;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l166, l167, host)?;
            l168 = l0;
            l169 = 310i32;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l168, l169, host)?;
            l170 = l0;
            l171 = 262i32;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l170, l171, host)?;
            l172 = l0;
            l173 = 275i32;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l172, l173, host)?;
            l174 = l0;
            l175 = 263i32;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l174, l175, host)?;
            l176 = l0;
            l177 = 1424i32;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l176, l177, host)?;
            l178 = l0;
            l179 = 312i32;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l178, l179, host)?;
            l180 = l0;
            l181 = l1;
            l182 = l2;
            l183 = l3;
            l184 = l4;
            l185 = l5;
            vm.deduct_1(host)?;
            l186 = l6;
            l187 = l7;
            s_i32_0 = ops::i32_load(vm, 0, l8, 8u32)?;
            l188 = s_i32_0;
            l189 = 0i64;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l188, l189, host)?;
            l190 = s_i32_0;
            vm.enter_call()?;
            let __call_res = Self::f_e0834b204aaf(vm, dispatch, g_map, c_map, l180, l181, l182, l183, l184, l185, l186, l187, l190, host);
            vm.exit_call();
            __call_res?;
            l191 = l0;
            l192 = 311i32;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l191, l192, host)?;
            return Ok(());
        } else {
        }
    }
    l193 = l9;
    l194 = 20i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l193, l194, host)?;
    'blk_25: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l8, 8u32)?;
            l195 = s_i32_0;
            l196 = 0i64;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l195, l196, host)?;
            l197 = s_i32_0;
            l198 = l0;
            l199 = 2672i32;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l198, l199, host)?;
            l200 = l0;
            l201 = 310i32;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l200, l201, host)?;
            l202 = l0;
            l203 = 262i32;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l202, l203, host)?;
            l204 = l0;
            l205 = 275i32;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l204, l205, host)?;
            l206 = l0;
            l207 = 263i32;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l206, l207, host)?;
            l208 = l0;
            l209 = 1424i32;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l208, l209, host)?;
            s_i32_0 = ops::i32_load8_u(vm, 0, l197, 0u32)?;
            vm.deduct_1(host)?;
            l210 = s_i32_0;
            l211 = 0i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l210, l211, host)?;
            'blk_26: {
                if s_i32_0 != 0 {
                    l212 = l0;
                    l213 = 312i32;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l212, l213, host)?;
                    l214 = l0;
                    l215 = l1;
                    l216 = l2;
                    l217 = l3;
                    l218 = l4;
                    l219 = l5;
                    l220 = l6;
                    l221 = l7;
                    l222 = l197;
                    vm.enter_call()?;
                    let __call_res = Self::f_e0834b204aaf(vm, dispatch, g_map, c_map, l214, l215, l216, l217, l218, l219, l220, l221, l222, host);
                    vm.exit_call();
                    __call_res?;
                } else {
                }
            }
            l223 = l0;
            l224 = 312i32;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l223, l224, host)?;
            l225 = l0;
            l226 = 203i32;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l225, l226, host)?;
            l227 = l0;
            l228 = 311i32;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l227, l228, host)?;
            return Ok(());
        } else {
        }
    }
    l229 = l9;
    l230 = 21i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l229, l230, host)?;
    'blk_27: {
        if s_i32_0 != 0 {
            l231 = l9;
            l232 = 24i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, l231, l232, host)?;
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_28: {
        if s_i32_0 != 0 {
            l233 = l0;
            l234 = 2673i32;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l233, l234, host)?;
            l235 = l0;
            l236 = l1;
            l237 = l2;
            l238 = l4;
            l239 = l6;
            l240 = l7;
            l241 = l9;
            l242 = 21i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, l241, l242, host)?;
            l243 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l8, 4u32)?;
            l244 = s_i32_0;
            vm.deduct_1(host)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 14usize, l235, l236, l237, l238, l239, l240, l243, l244, host)?;
            return Ok(());
        } else {
        }
    }
    return Err(WasmTrap::Unreachable);
    }

    #[inline(never)]
    pub fn f_f0416da1b6ea(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, p6: i32, p7: i32, p8: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = p3;
    let mut l4: i32 = p4;
    let mut l5: i32 = p5;
    let mut l6: i32 = p6;
    let mut l7: i32 = p7;
    let mut l8: i32 = p8;
    let mut l9: i32 = 0i32;
    let mut l10: i32 = 0i32;
    let mut l11: i32 = 0i32;
    let mut l12: i32 = 0i32;
    let mut l13: i32 = 0i32;
    let mut l14: i32 = 0i32;
    let mut l15: i32 = 0i32;
    let mut l16: i32 = 0i32;
    let mut l17: i32 = 0i32;
    let mut l18: i64 = 0i64;
    let mut l19: i32 = 0i32;
    let mut l20: i32 = 0i32;
    let mut l21: i32 = 0i32;
    let mut l22: i32 = 0i32;
    let mut l23: i64 = 0i64;
    let mut l24: i32 = 0i32;
    let mut l25: i32 = 0i32;
    let mut l26: i32 = 0i32;
    let mut l27: i32 = 0i32;
    let mut l28: i64 = 0i64;
    let mut l29: i32 = 0i32;
    let mut l30: i32 = 0i32;
    let mut l31: i32 = 0i32;
    let mut l32: i32 = 0i32;
    let mut l33: i64 = 0i64;
    let mut l34: i32 = 0i32;
    let mut l35: i32 = 0i32;
    let mut l36: i32 = 0i32;
    let mut l37: i32 = 0i32;
    let mut l38: i64 = 0i64;
    let mut l39: i32 = 0i32;
    let mut l40: i32 = 0i32;
    let mut l41: i32 = 0i32;
    let mut l42: i32 = 0i32;
    let mut l43: i32 = 0i32;
    let mut l44: i32 = 0i32;
    let mut l45: i32 = 0i32;
    let mut l46: i32 = 0i32;
    let mut l47: i32 = 0i32;
    let mut l48: i32 = 0i32;
    let mut l49: i32 = 0i32;
    let mut l50: i32 = 0i32;
    let mut l51: i32 = 0i32;
    let mut l52: i32 = 0i32;
    let mut l53: i32 = 0i32;
    let mut l54: i64 = 0i64;
    let mut l55: i32 = 0i32;
    let mut l56: i32 = 0i32;
    let mut l57: i32 = 0i32;
    let mut l58: i32 = 0i32;
    let mut l59: i32 = 0i32;
    let mut l60: i32 = 0i32;
    let mut l61: i32 = 0i32;
    let mut l62: i64 = 0i64;
    let mut l63: i32 = 0i32;
    let mut l64: i32 = 0i32;
    let mut l65: i64 = 0i64;
    let mut l66: i32 = 0i32;
    let mut l67: i32 = 0i32;
    let mut l68: i64 = 0i64;
    let mut l69: i32 = 0i32;
    let mut l70: i32 = 0i32;
    let mut l71: i32 = 0i32;
    let mut l72: i32 = 0i32;
    let mut l73: i32 = 0i32;
    let mut l74: i32 = 0i32;
    let mut l75: i32 = 0i32;
    let mut l76: i32 = 0i32;
    let mut l77: i32 = 0i32;
    let mut l78: i32 = 0i32;
    let mut l79: i32 = 0i32;
    let mut l80: i64 = 0i64;
    let mut l81: i32 = 0i32;
    let mut l82: i32 = 0i32;
    let mut l83: i32 = 0i32;
    let mut l84: i32 = 0i32;
    let mut l85: i32 = 0i32;
    let mut l86: i32 = 0i32;
    let mut l87: i32 = 0i32;
    let mut l88: i32 = 0i32;
    let mut l89: i32 = 0i32;
    let mut l90: i32 = 0i32;
    let mut l91: i32 = 0i32;
    let mut l92: i32 = 0i32;
    let mut l93: i32 = 0i32;
    let mut l94: i32 = 0i32;
    let mut l95: i32 = 0i32;
    let mut l96: i32 = 0i32;
    let mut l97: i32 = 0i32;
    let mut l98: i32 = 0i32;
    let mut l99: i32 = 0i32;
    let mut l100: i64 = 0i64;
    let mut l101: i32 = 0i32;
    let mut l102: i32 = 0i32;
    let mut l103: i32 = 0i32;
    let mut l104: i32 = 0i32;
    let mut l105: i32 = 0i32;
    let mut l106: i32 = 0i32;
    let mut l107: i32 = 0i32;
    let mut l108: i64 = 0i64;
    let mut l109: i32 = 0i32;
    let mut l110: i32 = 0i32;
    let mut l111: i32 = 0i32;
    let mut l112: i32 = 0i32;
    let mut l113: i32 = 0i32;
    let mut l114: i32 = 0i32;
    let mut l115: i32 = 0i32;
    let mut l116: i32 = 0i32;
    let mut l117: i32 = 0i32;
    let mut l118: i32 = 0i32;
    let mut l119: i32 = 0i32;
    let mut l120: i32 = 0i32;
    let mut l121: i32 = 0i32;
    let mut l122: i32 = 0i32;
    let mut l123: i32 = 0i32;
    let mut l124: i32 = 0i32;
    let mut l125: i32 = 0i32;
    let mut l126: i64 = 0i64;
    let mut l127: i32 = 0i32;
    let mut l128: i32 = 0i32;
    let mut l129: i32 = 0i32;
    let mut l130: i32 = 0i32;
    let mut l131: i32 = 0i32;
    let mut l132: i32 = 0i32;
    let mut l133: i32 = 0i32;
    let mut l134: i32 = 0i32;
    let mut l135: i64 = 0i64;
    let mut l136: i32 = 0i32;
    let mut l137: i32 = 0i32;
    let mut l138: i32 = 0i32;
    let mut l139: i32 = 0i32;
    let mut l140: i32 = 0i32;
    let mut l141: i32 = 0i32;
    let mut l142: i32 = 0i32;
    let mut l143: i32 = 0i32;
    let mut l144: i32 = 0i32;
    let mut l145: i32 = 0i32;
    let mut l146: i32 = 0i32;
    let mut l147: i32 = 0i32;
    let mut l148: i32 = 0i32;
    let mut l149: i32 = 0i32;
    let mut l150: i32 = 0i32;
    let mut l151: i32 = 0i32;
    let mut l152: i32 = 0i32;
    let mut l153: i32 = 0i32;
    let mut l154: i32 = 0i32;
    let mut l155: i64 = 0i64;
    let mut l156: i32 = 0i32;
    let mut l157: i32 = 0i32;
    let mut l158: i32 = 0i32;
    let mut l159: i32 = 0i32;
    let mut l160: i32 = 0i32;
    let mut l161: i32 = 0i32;
    let mut l162: i64 = 0i64;
    let mut l163: i32 = 0i32;
    let mut l164: i32 = 0i32;
    let mut l165: i32 = 0i32;
    let mut l166: i32 = 0i32;
    let mut l167: i32 = 0i32;
    let mut l168: i32 = 0i32;
    let mut l169: i32 = 0i32;
    let mut l170: i32 = 0i32;
    let mut l171: i32 = 0i32;
    let mut l172: i32 = 0i32;
    let mut l173: i32 = 0i32;
    let mut l174: i32 = 0i32;
    let mut l175: i32 = 0i32;
    let mut l176: i64 = 0i64;
    let mut l177: i32 = 0i32;
    let mut l178: i32 = 0i32;
    let mut l179: i32 = 0i32;
    let mut l180: i32 = 0i32;
    let mut l181: i32 = 0i32;
    let mut l182: i32 = 0i32;
    let mut l183: i32 = 0i32;
    let mut l184: i32 = 0i32;
    let mut l185: i32 = 0i32;
    let mut l186: i64 = 0i64;
    let mut l187: i64 = 0i64;
    let mut l188: i64 = 0i64;
    let mut l189: i64 = 0i64;
    let mut l190: i64 = 0i64;
    let mut l191: i64 = 0i64;
    let mut l192: i32 = 0i32;
    let mut l193: i32 = 0i32;
    let mut l194: i32 = 0i32;
    let mut l195: i32 = 0i32;
    let mut l196: i32 = 0i32;
    let mut l197: i32 = 0i32;
    let mut l198: i32 = 0i32;
    let mut l199: i32 = 0i32;
    let mut l200: i32 = 0i32;
    let mut l201: i32 = 0i32;
    let mut l202: i32 = 0i32;
    let mut l203: i64 = 0i64;
    let mut l204: i32 = 0i32;
    let mut l205: i64 = 0i64;
    let mut l206: i64 = 0i64;
    let mut l207: i32 = 0i32;
    let mut l208: i32 = 0i32;
    let mut l209: i32 = 0i32;
    let mut l210: i32 = 0i32;
    let mut l211: i32 = 0i32;
    let mut l212: i32 = 0i32;
    let mut l213: i32 = 0i32;
    let mut l214: i64 = 0i64;
    let mut l215: i32 = 0i32;
    let mut l216: i32 = 0i32;
    let mut l217: i32 = 0i32;
    let mut l218: i32 = 0i32;
    let mut l219: i32 = 0i32;
    let mut l220: i32 = 0i32;
    let mut l221: i32 = 0i32;
    let mut l222: i32 = 0i32;
    let mut l223: i32 = 0i32;
    let mut l224: i32 = 0i32;
    let mut l225: i32 = 0i32;
    let mut l226: i32 = 0i32;
    let mut l227: i32 = 0i32;
    let mut l228: i64 = 0i64;
    let mut l229: i32 = 0i32;
    let mut l230: i32 = 0i32;
    let mut l231: i32 = 0i32;
    let mut l232: i32 = 0i32;
    let mut l233: i32 = 0i32;
    let mut l234: i32 = 0i32;
    let mut l235: i64 = 0i64;
    let mut l236: i32 = 0i32;
    let mut l237: i32 = 0i32;
    let mut l238: i32 = 0i32;
    let mut l239: i32 = 0i32;
    let mut l240: i32 = 0i32;
    let mut l241: i32 = 0i32;
    let mut l242: i64 = 0i64;
    let mut l243: i32 = 0i32;
    let mut l244: i32 = 0i32;
    let mut l245: i32 = 0i32;
    let mut l246: i32 = 0i32;
    let mut l247: i32 = 0i32;
    let mut l248: i32 = 0i32;
    let mut l249: i64 = 0i64;
    let mut l250: i32 = 0i32;
    let mut l251: i64 = 0i64;
    let mut l252: i32 = 0i32;
    let mut l253: i32 = 0i32;
    let mut l254: i32 = 0i32;
    let mut l255: i32 = 0i32;
    let mut l256: i32 = 0i32;
    let mut l257: i32 = 0i32;
    let mut l258: i32 = 0i32;
    let mut l259: i32 = 0i32;
    let mut l260: i32 = 0i32;
    let mut l261: i32 = 0i32;
    let mut l262: i32 = 0i32;
    let mut l263: i32 = 0i32;
    let mut l264: i32 = 0i32;
    let mut l265: i32 = 0i32;
    let mut l266: i32 = 0i32;
    let mut l267: i32 = 0i32;
    let mut l268: i32 = 0i32;
    let mut l269: i64 = 0i64;
    let mut l270: i32 = 0i32;
    let mut l271: i32 = 0i32;
    let mut l272: i32 = 0i32;
    let mut l273: i32 = 0i32;
    let mut l274: i32 = 0i32;
    let mut l275: i64 = 0i64;
    let mut l276: i32 = 0i32;
    let mut l277: i32 = 0i32;
    let mut l278: i64 = 0i64;
    let mut l279: i64 = 0i64;
    let mut l280: i32 = 0i32;
    let mut l281: i32 = 0i32;
    let mut l282: i32 = 0i32;
    let mut l283: i32 = 0i32;
    let mut l284: i32 = 0i32;
    let mut l285: i32 = 0i32;
    let mut l286: i32 = 0i32;
    let mut l287: i32 = 0i32;
    let mut l288: i32 = 0i32;
    let mut l289: i32 = 0i32;
    let mut l290: i32 = 0i32;
    let mut l291: i32 = 0i32;
    let mut l292: i32 = 0i32;
    let mut l293: i32 = 0i32;
    let mut l294: i32 = 0i32;
    let mut l295: i32 = 0i32;
    let mut l296: i32 = 0i32;
    let mut l297: i32 = 0i32;
    let mut l298: i32 = 0i32;
    let mut l299: i32 = 0i32;
    let mut l300: i32 = 0i32;
    let mut l301: i32 = 0i32;
    let mut l302: i32 = 0i32;
    let mut l303: i32 = 0i32;
    let mut l304: i32 = 0i32;
    let mut l305: i32 = 0i32;
    let mut l306: i32 = 0i32;
    let mut l307: i32 = 0i32;
    let mut l308: i32 = 0i32;
    let mut l309: i64 = 0i64;
    let mut l310: i32 = 0i32;
    let mut l311: i32 = 0i32;
    let mut l312: i32 = 0i32;
    let mut l313: i32 = 0i32;
    let mut l314: i32 = 0i32;
    let mut l315: i32 = 0i32;
    let mut l316: i32 = 0i32;
    let mut l317: i32 = 0i32;
    let mut l318: i32 = 0i32;
    let mut l319: i32 = 0i32;
    let mut l320: i32 = 0i32;
    let mut l321: i32 = 0i32;
    let mut l322: i32 = 0i32;
    let mut l323: i32 = 0i32;
    let mut l324: i32 = 0i32;
    let mut l325: i32 = 0i32;
    let mut l326: i32 = 0i32;
    let mut l327: i32 = 0i32;
    let mut l328: i32 = 0i32;
    let mut l329: i32 = 0i32;
    let mut l330: i32 = 0i32;
    let mut l331: i32 = 0i32;
    let mut l332: i32 = 0i32;
    let mut l333: i32 = 0i32;
    let mut l334: i32 = 0i32;
    let mut l335: i32 = 0i32;
    let mut l336: i32 = 0i32;
    let mut l337: i32 = 0i32;
    let mut l338: i32 = 0i32;
    let mut l339: i32 = 0i32;
    let mut l340: i64 = 0i64;
    let mut l341: i32 = 0i32;
    let mut l342: i32 = 0i32;
    let mut l343: i32 = 0i32;
    let mut l344: i32 = 0i32;
    let mut l345: i32 = 0i32;
    let mut l346: i32 = 0i32;
    let mut l347: i32 = 0i32;
    let mut l348: i32 = 0i32;
    let mut l349: i32 = 0i32;
    let mut l350: i32 = 0i32;
    let mut l351: i32 = 0i32;
    let mut l352: i32 = 0i32;
    let mut l353: i32 = 0i32;
    let mut l354: i32 = 0i32;
    let mut l355: i32 = 0i32;
    let mut l356: i32 = 0i32;
    let mut l357: i32 = 0i32;
    let mut l358: i32 = 0i32;
    let mut l359: i32 = 0i32;
    let mut l360: i32 = 0i32;
    let mut l361: i32 = 0i32;
    let mut l362: i32 = 0i32;
    let mut l363: i32 = 0i32;
    let mut l364: i32 = 0i32;
    let mut l365: i32 = 0i32;
    let mut l366: i64 = 0i64;
    let mut l367: i32 = 0i32;
    let mut l368: i32 = 0i32;
    let mut l369: i32 = 0i32;
    let mut l370: i32 = 0i32;
    let mut l371: i32 = 0i32;
    let mut l372: i32 = 0i32;
    let mut l373: i32 = 0i32;
    let mut l374: i32 = 0i32;
    let mut l375: i32 = 0i32;
    let mut l376: i32 = 0i32;
    let mut l377: i32 = 0i32;
    let mut l378: i32 = 0i32;
    let mut l379: i32 = 0i32;
    let mut l380: i64 = 0i64;
    let mut l381: i32 = 0i32;
    let mut l382: i32 = 0i32;
    let mut l383: i32 = 0i32;
    let mut l384: i32 = 0i32;
    let mut l385: i32 = 0i32;
    let mut l386: i32 = 0i32;
    let mut l387: i32 = 0i32;
    let mut l388: i32 = 0i32;
    let mut l389: i32 = 0i32;
    let mut l390: i32 = 0i32;
    let mut l391: i32 = 0i32;
    let mut l392: i32 = 0i32;
    let mut l393: i32 = 0i32;
    let mut l394: i32 = 0i32;
    let mut l395: i32 = 0i32;
    let mut l396: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load8_u(vm, 0, l8, 0u32)?;
    l9 = s_i32_0;
    l10 = l9;
    l11 = 2i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l10, l11, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l12 = l0;
            l13 = 0i32;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l12, l13, host)?;
            return Ok(());
        } else {
        }
    }
    l14 = l9;
    l15 = 3i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l14, l15, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            l16 = l0;
            l17 = 203i32;
            l18 = 0i64;
            dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 3usize, l16, l17, l18, host)?;
            return Ok(());
        } else {
        }
    }
    l19 = l9;
    l20 = 4i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l19, l20, host)?;
    'blk_3: {
        if s_i32_0 != 0 {
            l21 = l0;
            l22 = 208i32;
            l23 = 0i64;
            dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 3usize, l21, l22, l23, host)?;
            return Ok(());
        } else {
        }
    }
    l24 = l9;
    l25 = 5i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l24, l25, host)?;
    'blk_4: {
        if s_i32_0 != 0 {
            l26 = l0;
            l27 = 207i32;
            l28 = 0i64;
            dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 3usize, l26, l27, l28, host)?;
            return Ok(());
        } else {
        }
    }
    l29 = l9;
    l30 = 6i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l29, l30, host)?;
    'blk_5: {
        if s_i32_0 != 0 {
            l31 = l0;
            l32 = 210i32;
            l33 = 0i64;
            dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 3usize, l31, l32, l33, host)?;
            return Ok(());
        } else {
        }
    }
    l34 = l9;
    l35 = 7i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l34, l35, host)?;
    'blk_6: {
        if s_i32_0 != 0 {
            l36 = l0;
            l37 = 209i32;
            l38 = 0i64;
            dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 3usize, l36, l37, l38, host)?;
            return Ok(());
        } else {
        }
    }
    l39 = l9;
    l40 = 8i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l39, l40, host)?;
    'blk_7: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            l41 = l9;
            l42 = 9i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l41, l42, host)?;
            'blk_8: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    l43 = l9;
                    l44 = 12i32;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l43, l44, host)?;
                }
            }
        }
    }
    'blk_9: {
        if s_i32_0 != 0 {
            l45 = l9;
            l46 = 8i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l45, l46, host)?;
            'blk_10: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    l47 = l9;
                    l48 = 9i32;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l47, l48, host)?;
                    'blk_11: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 2i32;
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                }
            }
            l49 = s_i32_0;
            l50 = l9;
            l51 = 8i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l50, l51, host)?;
            'blk_12: {
                if s_i32_0 != 0 {
                    s_i64_0 = 8589980642i64;
                } else {
                    l52 = l9;
                    l53 = 9i32;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l52, l53, host)?;
                    'blk_13: {
                        if s_i32_0 != 0 {
                            s_i64_0 = 8589980643i64;
                        } else {
                            s_i64_0 = 8589980641i64;
                        }
                    }
                }
            }
            l54 = s_i64_0;
            l55 = l0;
            l56 = 2219i32;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l55, l56, host)?;
            l57 = l0;
            l58 = l5;
            l59 = l3;
            l60 = l4;
            l61 = l49;
            l62 = l54;
            dispatch.call_p_i32_i32_i32_i32_i32_i64_ret_void(vm, c_map, 5usize, l57, l58, l59, l60, l61, l62, host)?;
            l63 = l0;
            l64 = 209i32;
            l65 = 0i64;
            dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 3usize, l63, l64, l65, host)?;
            l66 = l0;
            l67 = 209i32;
            l68 = 0i64;
            dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 3usize, l66, l67, l68, host)?;
            l69 = l0;
            l70 = 2220i32;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l69, l70, host)?;
            return Ok(());
        } else {
        }
    }
    l71 = l9;
    l72 = 10i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l71, l72, host)?;
    'blk_14: {
        if s_i32_0 != 0 {
            l73 = l0;
            l74 = 2219i32;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l73, l74, host)?;
            l75 = l0;
            l76 = l5;
            l77 = l3;
            l78 = l4;
            l79 = 3i32;
            l80 = 8589982082i64;
            vm.deduct_1(host)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i64_ret_void(vm, c_map, 5usize, l75, l76, l77, l78, l79, l80, host)?;
            l81 = l0;
            l82 = 0i32;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l81, l82, host)?;
            l83 = l0;
            l84 = 2578i32;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l83, l84, host)?;
            l85 = l0;
            l86 = 207i32;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l85, l86, host)?;
            l87 = l0;
            l88 = 2579i32;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l87, l88, host)?;
            l89 = l0;
            l90 = 2220i32;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l89, l90, host)?;
            return Ok(());
        } else {
        }
    }
    l91 = l9;
    l92 = 11i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l91, l92, host)?;
    'blk_15: {
        if s_i32_0 != 0 {
            l93 = l0;
            l94 = 2219i32;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l93, l94, host)?;
            l95 = l0;
            l96 = l5;
            vm.deduct_1(host)?;
            l97 = l3;
            l98 = l4;
            l99 = 4i32;
            l100 = 8589982083i64;
            dispatch.call_p_i32_i32_i32_i32_i32_i64_ret_void(vm, c_map, 5usize, l95, l96, l97, l98, l99, l100, host)?;
            l101 = l0;
            l102 = 2219i32;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l101, l102, host)?;
            l103 = l0;
            l104 = l5;
            l105 = l3;
            l106 = l4;
            l107 = 3i32;
            l108 = 8589982082i64;
            dispatch.call_p_i32_i32_i32_i32_i32_i64_ret_void(vm, c_map, 5usize, l103, l104, l105, l106, l107, l108, host)?;
            l109 = l0;
            l110 = 0i32;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l109, l110, host)?;
            l111 = l0;
            l112 = 2578i32;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l111, l112, host)?;
            l113 = l0;
            l114 = 207i32;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l113, l114, host)?;
            l115 = l0;
            l116 = 2579i32;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l115, l116, host)?;
            l117 = l0;
            l118 = 2220i32;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l117, l118, host)?;
            l119 = l0;
            l120 = 2219i32;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l119, l120, host)?;
            l121 = l0;
            l122 = l5;
            l123 = l3;
            l124 = l4;
            l125 = 3i32;
            l126 = 8589982082i64;
            dispatch.call_p_i32_i32_i32_i32_i32_i64_ret_void(vm, c_map, 5usize, l121, l122, l123, l124, l125, l126, host)?;
            l127 = l0;
            l128 = 0i32;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l127, l128, host)?;
            l129 = l0;
            l130 = 2578i32;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l129, l130, host)?;
            l131 = l0;
            l132 = 207i32;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l131, l132, host)?;
            l133 = l0;
            l134 = 207i32;
            l135 = 1i64;
            dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 3usize, l133, l134, l135, host)?;
            l136 = l0;
            l137 = 2579i32;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l136, l137, host)?;
            l138 = l0;
            l139 = 2220i32;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l138, l139, host)?;
            l140 = l0;
            l141 = 2220i32;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l140, l141, host)?;
            return Ok(());
        } else {
        }
    }
    l142 = l9;
    l143 = 13i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l142, l143, host)?;
    'blk_16: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            l144 = l9;
            vm.deduct_1(host)?;
            l145 = 14i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l144, l145, host)?;
        }
    }
    'blk_17: {
        if s_i32_0 != 0 {
            vm.deduct_1(host)?;
            l146 = l0;
            l147 = 2578i32;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l146, l147, host)?;
            l148 = l0;
            l149 = 2673i32;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l148, l149, host)?;
            l150 = l0;
            l151 = l5;
            l152 = l3;
            l153 = l4;
            l154 = 0i32;
            l155 = 8589980641i64;
            dispatch.call_p_i32_i32_i32_i32_i32_i64_ret_void(vm, c_map, 5usize, l150, l151, l152, l153, l154, l155, host)?;
            l156 = l0;
            l157 = 2579i32;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l156, l157, host)?;
            return Ok(());
        } else {
        }
    }
    vm.deduct_1(host)?;
    l158 = l9;
    l159 = 15i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l158, l159, host)?;
    'blk_18: {
        if s_i32_0 != 0 {
            l160 = l0;
            l161 = 203i32;
            l162 = 0i64;
            dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 3usize, l160, l161, l162, host)?;
            return Ok(());
        } else {
        }
    }
    l163 = l9;
    l164 = 16i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l163, l164, host)?;
    'blk_19: {
        if s_i32_0 != 0 {
            l165 = l0;
            l166 = 2578i32;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l165, l166, host)?;
            l167 = l0;
            l168 = l1;
            l169 = l2;
            l170 = l3;
            l171 = l4;
            l172 = l5;
            l173 = l6;
            l174 = l7;
            s_i32_0 = ops::i32_load(vm, 0, l8, 8u32)?;
            l175 = s_i32_0;
            l176 = 0i64;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l175, l176, host)?;
            l177 = s_i32_0;
            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 8usize, l167, l168, l169, l170, l171, l172, l173, l174, l177, host)?;
            l178 = l0;
            l179 = 2579i32;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l178, l179, host)?;
            return Ok(());
        } else {
        }
    }
    l180 = l9;
    l181 = 18i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l180, l181, host)?;
    'blk_20: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l8, 8u32)?;
            l182 = s_i32_0;
            l183 = l0;
            l184 = 2215i32;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l183, l184, host)?;
            l185 = l0;
            s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 9usize, l182, host)?;
            l186 = s_i64_0;
            dispatch.call_p_i32_i64_ret_void(vm, c_map, 10usize, l185, l186, host)?;
            l187 = 0i64;
            'blk_21: {
                'blk_22: loop {
                    vm.deduct_1(host)?;
                    l188 = l187;
                    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 9usize, l182, host)?;
                    l189 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 11usize, l188, l189, host)?;
                    if ops::i32_eqz(s_i32_0) != 0 {
                        break 'blk_21;
                    }
                    l190 = l187;
                    l191 = 0i64;
                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 12usize, l190, l191, host)?;
                    'blk_23: {
                        if s_i32_0 != 0 {
                            l192 = l0;
                            l193 = 312i32;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l192, l193, host)?;
                        } else {
                        }
                    }
                    l194 = l0;
                    l195 = l1;
                    l196 = l2;
                    l197 = l3;
                    l198 = l4;
                    l199 = l5;
                    l200 = l6;
                    l201 = l7;
                    l202 = l182;
                    l203 = l187;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l202, l203, host)?;
                    l204 = s_i32_0;
                    vm.enter_call()?;
                    let __call_res = Self::f_f0416da1b6ea(vm, dispatch, g_map, c_map, l194, l195, l196, l197, l198, l199, l200, l201, l204, host);
                    vm.exit_call();
                    __call_res?;
                    l205 = l187;
                    l206 = 1i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 13usize, l205, l206, host)?;
                    l187 = s_i64_0;
                    continue 'blk_22;
                    break 'blk_22;
                }
            }
            l207 = l0;
            l208 = 2216i32;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l207, l208, host)?;
            return Ok(());
        } else {
        }
    }
    l209 = l9;
    l210 = 19i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l209, l210, host)?;
    'blk_24: {
        if s_i32_0 != 0 {
            l211 = l0;
            l212 = 2215i32;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l211, l212, host)?;
            l213 = l0;
            l214 = 2i64;
            dispatch.call_p_i32_i64_ret_void(vm, c_map, 10usize, l213, l214, host)?;
            l215 = l0;
            l216 = 0i32;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l215, l216, host)?;
            l217 = l0;
            l218 = 312i32;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l217, l218, host)?;
            l219 = l0;
            l220 = l1;
            l221 = l2;
            l222 = l3;
            l223 = l4;
            l224 = l5;
            l225 = l6;
            l226 = l7;
            s_i32_0 = ops::i32_load(vm, 0, l8, 8u32)?;
            l227 = s_i32_0;
            l228 = 0i64;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l227, l228, host)?;
            l229 = s_i32_0;
            vm.enter_call()?;
            let __call_res = Self::f_f0416da1b6ea(vm, dispatch, g_map, c_map, l219, l220, l221, l222, l223, l224, l225, l226, l229, host);
            vm.exit_call();
            __call_res?;
            l230 = l0;
            l231 = 2216i32;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l230, l231, host)?;
            return Ok(());
        } else {
        }
    }
    l232 = l9;
    l233 = 20i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l232, l233, host)?;
    'blk_25: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l8, 8u32)?;
            l234 = s_i32_0;
            l235 = 0i64;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l234, l235, host)?;
            l236 = s_i32_0;
            l237 = l0;
            l238 = 2215i32;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l237, l238, host)?;
            s_i32_0 = ops::i32_load8_u(vm, 0, l236, 0u32)?;
            l239 = s_i32_0;
            l240 = 0i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l239, l240, host)?;
            'blk_26: {
                if s_i32_0 != 0 {
                    l241 = l0;
                    l242 = 2i64;
                    dispatch.call_p_i32_i64_ret_void(vm, c_map, 10usize, l241, l242, host)?;
                    l243 = l0;
                    l244 = 0i32;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l243, l244, host)?;
                    l245 = l0;
                    l246 = 312i32;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l245, l246, host)?;
                    l247 = l0;
                    l248 = 203i32;
                    l249 = 0i64;
                    dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 3usize, l247, l248, l249, host)?;
                } else {
                    l250 = l0;
                    l251 = 3i64;
                    dispatch.call_p_i32_i64_ret_void(vm, c_map, 10usize, l250, l251, host)?;
                    l252 = l0;
                    l253 = 0i32;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l252, l253, host)?;
                    l254 = l0;
                    l255 = 312i32;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l254, l255, host)?;
                    l256 = l0;
                    l257 = l1;
                    l258 = l2;
                    l259 = l3;
                    l260 = l4;
                    vm.deduct_1(host)?;
                    l261 = l5;
                    l262 = l6;
                    l263 = l7;
                    l264 = l236;
                    vm.enter_call()?;
                    let __call_res = Self::f_f0416da1b6ea(vm, dispatch, g_map, c_map, l256, l257, l258, l259, l260, l261, l262, l263, l264, host);
                    vm.exit_call();
                    __call_res?;
                    l265 = l0;
                    l266 = 312i32;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l265, l266, host)?;
                    l267 = l0;
                    l268 = 203i32;
                    l269 = 0i64;
                    dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 3usize, l267, l268, l269, host)?;
                }
            }
            vm.deduct_1(host)?;
            l270 = l0;
            l271 = 2216i32;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l270, l271, host)?;
            return Ok(());
        } else {
        }
    }
    l272 = l9;
    l273 = 21i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l272, l273, host)?;
    'blk_27: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l1, 12u32)?;
            l274 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l8, 4u32)?;
            s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 14usize, s_i32_0, host)?;
            l275 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l274, l275, host)?;
            l276 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l276, 16u32)?;
            l277 = s_i32_0;
            s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 9usize, l277, host)?;
            l278 = s_i64_0;
            l279 = 0i64;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 15usize, l278, l279, host)?;
            'blk_28: {
                if s_i32_0 != 0 {
                    return Err(WasmTrap::Unreachable);
                } else {
                }
            }
            l280 = l0;
            l281 = 2219i32;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l280, l281, host)?;
            l282 = l0;
            l283 = l1;
            l284 = l2;
            l285 = l4;
            l286 = l6;
            l287 = l7;
            l288 = 0i32;
            s_i32_0 = ops::i32_load(vm, 0, l8, 4u32)?;
            l289 = s_i32_0;
            vm.deduct_1(host)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 16usize, l282, l283, l284, l285, l286, l287, l288, l289, host)?;
            l290 = l277;
            s_i32_0 = ops::i32_load(vm, 0, l290, 0u32)?;
            l291 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l290, 4u32)?;
            l292 = s_i32_0;
            l293 = 0i32;
            'blk_29: {
                'blk_30: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l293, l292) != 0 {
                        break 'blk_29;
                    }
                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l291, ops::i32_mul(l293, 4i32)), 0u32)?;
                    l294 = s_i32_0;
                    'blk_31: {
                        l295 = l0;
                        l296 = l1;
                        l297 = l2;
                        l298 = l3;
                        l299 = l4;
                        l300 = l5;
                        l301 = l6;
                        l302 = l7;
                        l303 = l294;
                        vm.enter_call()?;
                        let __call_res = Self::f_f0416da1b6ea(vm, dispatch, g_map, c_map, l295, l296, l297, l298, l299, l300, l301, l302, l303, host);
                        vm.exit_call();
                        __call_res?;
                    }
                    l293 = ops::i32_add(l293, 1i32);
                    continue 'blk_30;
                    break 'blk_30;
                }
            }
            l304 = l0;
            l305 = 2220i32;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l304, l305, host)?;
            return Ok(());
        } else {
        }
    }
    l306 = l9;
    l307 = 22i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l306, l307, host)?;
    'blk_32: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l1, 16u32)?;
            l308 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l8, 4u32)?;
            s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 14usize, s_i32_0, host)?;
            l309 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l308, l309, host)?;
            l310 = s_i32_0;
            l311 = l0;
            l312 = 2219i32;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l311, l312, host)?;
            l313 = l0;
            l314 = l1;
            l315 = l2;
            l316 = l4;
            l317 = l6;
            l318 = l7;
            l319 = 1i32;
            s_i32_0 = ops::i32_load(vm, 0, l8, 4u32)?;
            l320 = s_i32_0;
            vm.deduct_1(host)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 16usize, l313, l314, l315, l316, l317, l318, l319, l320, host)?;
            s_i32_0 = ops::i32_load(vm, 0, l310, 16u32)?;
            l321 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l321, 0u32)?;
            l322 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l321, 4u32)?;
            l323 = s_i32_0;
            l324 = 0i32;
            'blk_33: {
                'blk_34: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l324, l323) != 0 {
                        break 'blk_33;
                    }
                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l322, ops::i32_mul(l324, 4i32)), 0u32)?;
                    l325 = s_i32_0;
                    'blk_35: {
                        l326 = l0;
                        l327 = l1;
                        l328 = l2;
                        l329 = l3;
                        l330 = l4;
                        l331 = l5;
                        l332 = l6;
                        l333 = l7;
                        s_i32_0 = ops::i32_load(vm, 0, l325, 4u32)?;
                        l334 = s_i32_0;
                        vm.enter_call()?;
                        let __call_res = Self::f_f0416da1b6ea(vm, dispatch, g_map, c_map, l326, l327, l328, l329, l330, l331, l332, l333, l334, host);
                        vm.exit_call();
                        __call_res?;
                    }
                    l324 = ops::i32_add(l324, 1i32);
                    continue 'blk_34;
                    break 'blk_34;
                }
            }
            l335 = l0;
            l336 = 2220i32;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l335, l336, host)?;
            return Ok(());
        } else {
        }
    }
    l337 = l9;
    l338 = 23i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l337, l338, host)?;
    'blk_36: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l1, 20u32)?;
            l339 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l8, 4u32)?;
            s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 14usize, s_i32_0, host)?;
            l340 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l339, l340, host)?;
            l341 = s_i32_0;
            l342 = l0;
            l343 = 2219i32;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l342, l343, host)?;
            l344 = l0;
            l345 = l1;
            l346 = l2;
            l347 = l4;
            l348 = l6;
            l349 = l7;
            l350 = 2i32;
            vm.deduct_1(host)?;
            s_i32_0 = ops::i32_load(vm, 0, l8, 4u32)?;
            l351 = s_i32_0;
            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 16usize, l344, l345, l346, l347, l348, l349, l350, l351, host)?;
            l352 = l0;
            l353 = l1;
            l354 = l2;
            l355 = l3;
            l356 = l4;
            l357 = l5;
            l358 = l6;
            l359 = l7;
            s_i32_0 = ops::i32_load(vm, 0, l341, 16u32)?;
            l360 = s_i32_0;
            vm.enter_call()?;
            let __call_res = Self::f_f0416da1b6ea(vm, dispatch, g_map, c_map, l352, l353, l354, l355, l356, l357, l358, l359, l360, host);
            vm.exit_call();
            __call_res?;
            l361 = l0;
            l362 = 2220i32;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l361, l362, host)?;
            return Ok(());
        } else {
        }
    }
    l363 = l9;
    l364 = 24i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l363, l364, host)?;
    'blk_37: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l1, 24u32)?;
            l365 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l8, 4u32)?;
            s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 14usize, s_i32_0, host)?;
            l366 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l365, l366, host)?;
            l367 = s_i32_0;
            l368 = l0;
            l369 = 2219i32;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l368, l369, host)?;
            l370 = l0;
            l371 = l1;
            l372 = l2;
            vm.deduct_1(host)?;
            l373 = l4;
            l374 = l6;
            l375 = l7;
            l376 = 3i32;
            s_i32_0 = ops::i32_load(vm, 0, l8, 4u32)?;
            l377 = s_i32_0;
            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 16usize, l370, l371, l372, l373, l374, l375, l376, l377, host)?;
            l378 = l0;
            l379 = 207i32;
            l380 = 0i64;
            dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 3usize, l378, l379, l380, host)?;
            s_i32_0 = ops::i32_load(vm, 0, l367, 20u32)?;
            l381 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l381, 0u32)?;
            l382 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l381, 4u32)?;
            l383 = s_i32_0;
            l384 = 0i32;
            'blk_38: {
                'blk_39: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l384, l383) != 0 {
                        break 'blk_38;
                    }
                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l382, ops::i32_mul(l384, 4i32)), 0u32)?;
                    l385 = s_i32_0;
                    'blk_40: {
                        l386 = l0;
                        l387 = l1;
                        l388 = l2;
                        l389 = l3;
                        l390 = l4;
                        l391 = l5;
                        l392 = l6;
                        l393 = l7;
                        l394 = l385;
                        vm.enter_call()?;
                        let __call_res = Self::f_f0416da1b6ea(vm, dispatch, g_map, c_map, l386, l387, l388, l389, l390, l391, l392, l393, l394, host);
                        vm.exit_call();
                        __call_res?;
                    }
                    l384 = ops::i32_add(l384, 1i32);
                    continue 'blk_39;
                    break 'blk_39;
                }
            }
            l395 = l0;
            l396 = 2220i32;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l395, l396, host)?;
            return Ok(());
        } else {
        }
    }
    return Err(WasmTrap::Unreachable);
    }

    #[inline(never)]
    pub fn f_fd90bfcb4b9a(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = p3;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i64 = 0i64;
    let mut l7: i32 = 0i32;
    let mut l8: i64 = 0i64;
    let mut l9: i64 = 0i64;
    let mut l10: i32 = 0i32;
    let mut l11: i64 = 0i64;
    let mut l12: i32 = 0i32;
    let mut l13: i32 = 0i32;
    let mut l14: i32 = 0i32;
    let mut l15: i32 = 0i32;
    let mut l16: i32 = 0i32;
    let mut l17: i32 = 0i32;
    let mut l18: i32 = 0i32;
    let mut l19: i32 = 0i32;
    let mut l20: i64 = 0i64;
    let mut l21: i64 = 0i64;
    let mut l22: i32 = 0i32;
    let mut l23: i64 = 0i64;
    let mut l24: i64 = 0i64;
    let mut l25: i32 = 0i32;
    let mut l26: i64 = 0i64;
    let mut l27: i32 = 0i32;
    let mut l28: i32 = 0i32;
    let mut l29: i32 = 0i32;
    let mut l30: i32 = 0i32;
    let mut l31: i32 = 0i32;
    let mut l32: i32 = 0i32;
    let mut l33: i32 = 0i32;
    let mut l34: i32 = 0i32;
    let mut l35: i64 = 0i64;
    let mut l36: i64 = 0i64;
    let mut l37: i32 = 0i32;
    let mut l38: i64 = 0i64;
    let mut l39: i64 = 0i64;
    let mut l40: i32 = 0i32;
    let mut l41: i64 = 0i64;
    let mut l42: i32 = 0i32;
    let mut l43: i32 = 0i32;
    let mut l44: i32 = 0i32;
    let mut l45: i32 = 0i32;
    let mut l46: i32 = 0i32;
    let mut l47: i32 = 0i32;
    let mut l48: i32 = 0i32;
    let mut l49: i32 = 0i32;
    let mut l50: i64 = 0i64;
    let mut l51: i64 = 0i64;
    let mut l52: i32 = 0i32;
    let mut l53: i64 = 0i64;
    let mut l54: i64 = 0i64;
    let mut l55: i32 = 0i32;
    let mut l56: i64 = 0i64;
    let mut l57: i32 = 0i32;
    let mut l58: i32 = 0i32;
    let mut l59: i32 = 0i32;
    let mut l60: i32 = 0i32;
    let mut l61: i32 = 0i32;
    let mut l62: i32 = 0i32;
    let mut l63: i32 = 0i32;
    let mut l64: i32 = 0i32;
    let mut l65: i64 = 0i64;
    let mut l66: i64 = 0i64;
    let mut l67: i32 = 0i32;
    let mut l68: i64 = 0i64;
    let mut l69: i32 = 0i32;
    let mut l70: i64 = 0i64;
    let mut l71: i64 = 0i64;
    let mut l72: i32 = 0i32;
    let mut l73: i64 = 0i64;
    let mut l74: i32 = 0i32;
    let mut l75: i32 = 0i32;
    let mut l76: i32 = 0i32;
    let mut l77: i32 = 0i32;
    let mut l78: i32 = 0i32;
    let mut l79: i32 = 0i32;
    let mut l80: i32 = 0i32;
    let mut l81: i32 = 0i32;
    let mut l82: i32 = 0i32;
    let mut l83: i64 = 0i64;
    let mut l84: i64 = 0i64;
    let mut l85: i32 = 0i32;
    let mut l86: i64 = 0i64;
    let mut l87: i64 = 0i64;
    let mut l88: i32 = 0i32;
    let mut l89: i64 = 0i64;
    let mut l90: i32 = 0i32;
    let mut l91: i32 = 0i32;
    let mut l92: i32 = 0i32;
    let mut l93: i32 = 0i32;
    let mut l94: i32 = 0i32;
    let mut l95: i32 = 0i32;
    let mut l96: i32 = 0i32;
    let mut l97: i32 = 0i32;
    let mut l98: i32 = 0i32;
    let mut l99: i64 = 0i64;
    let mut l100: i64 = 0i64;
    let mut l101: i32 = 0i32;
    let mut l102: i64 = 0i64;
    let mut l103: i64 = 0i64;
    let mut l104: i32 = 0i32;
    let mut l105: i64 = 0i64;
    let mut l106: i32 = 0i32;
    let mut l107: i32 = 0i32;
    let mut l108: i32 = 0i32;
    let mut l109: i32 = 0i32;
    let mut l110: i32 = 0i32;
    let mut l111: i32 = 0i32;
    let mut l112: i32 = 0i32;
    let mut l113: i32 = 0i32;
    let mut l114: i32 = 0i32;
    let mut l115: i64 = 0i64;
    let mut l116: i64 = 0i64;
    let mut l117: i32 = 0i32;
    let mut l118: i64 = 0i64;
    let mut l119: i64 = 0i64;
    let mut l120: i32 = 0i32;
    let mut l121: i64 = 0i64;
    let mut l122: i32 = 0i32;
    let mut l123: i32 = 0i32;
    let mut l124: i32 = 0i32;
    let mut l125: i32 = 0i32;
    let mut l126: i32 = 0i32;
    let mut l127: i32 = 0i32;
    let mut l128: i32 = 0i32;
    let mut l129: i32 = 0i32;
    let mut l130: i32 = 0i32;
    let mut l131: i64 = 0i64;
    let mut l132: i64 = 0i64;
    let mut l133: i32 = 0i32;
    let mut l134: i32 = 0i32;
    let mut l135: i32 = 0i32;
    let mut l136: i32 = 0i32;
    let mut l137: i32 = 0i32;
    let mut l138: i32 = 0i32;
    let mut l139: i32 = 0i32;
    let mut l140: i32 = 0i32;
    let mut l141: i32 = 0i32;
    let mut l142: i32 = 0i32;
    let mut l143: i32 = 0i32;
    let mut l144: i32 = 0i32;
    let mut l145: i32 = 0i32;
    let mut l146: i32 = 0i32;
    let mut l147: i32 = 0i32;
    let mut l148: i32 = 0i32;
    let mut l149: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l1, 0u32)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l3, 0u32)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l3, 4u32)?;
            l5 = s_i32_0;
            l6 = 0i64;
            s_i32_0 = ops::i32_load(vm, 0, l0, 12u32)?;
            l7 = s_i32_0;
            'blk_2: {
                'blk_3: loop {
                    vm.deduct_1(host)?;
                    l8 = l6;
                    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l7, host)?;
                    l9 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, l8, l9, host)?;
                    if ops::i32_eqz(s_i32_0) != 0 {
                        break 'blk_2;
                    }
                    l10 = l7;
                    l11 = l6;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l10, l11, host)?;
                    l12 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l12, 8u32)?;
                    l13 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l13, 0u32)?;
                    'blk_4: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l13, 4u32)?;
                            l14 = s_i32_0;
                            l15 = l5;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l14, l15, host)?;
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    'blk_5: {
                        if s_i32_0 != 0 {
                            l16 = 21i32;
                            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 5usize, l6, host)?;
                            l17 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 8i32, host)?;
                            l18 = s_i32_0;
                            ops::i32_store8(vm, 0, l18, 0u32, l16)?;
                            ops::i32_store(vm, 0, l18, 4u32, l17)?;
                            l19 = l18;
                            return Ok(l19);
                        } else {
                        }
                    }
                    l20 = l6;
                    l21 = 1i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 7usize, l20, l21, host)?;
                    l6 = s_i64_0;
                    continue 'blk_3;
                    break 'blk_3;
                }
            }
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l2, host)?;
            'blk_6: {
                if s_i32_0 != 0 {
                    return Err(WasmTrap::Unreachable);
                } else {
                }
            }
            l6 = 0i64;
            s_i32_0 = ops::i32_load(vm, 0, l0, 16u32)?;
            l22 = s_i32_0;
            'blk_7: {
                'blk_8: loop {
                    vm.deduct_1(host)?;
                    l23 = l6;
                    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l22, host)?;
                    l24 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, l23, l24, host)?;
                    if ops::i32_eqz(s_i32_0) != 0 {
                        break 'blk_7;
                    }
                    l25 = l22;
                    l26 = l6;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l25, l26, host)?;
                    l27 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l27, 8u32)?;
                    l28 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l28, 0u32)?;
                    'blk_9: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l28, 4u32)?;
                            l29 = s_i32_0;
                            l30 = l5;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l29, l30, host)?;
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    'blk_10: {
                        if s_i32_0 != 0 {
                            l31 = 22i32;
                            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 5usize, l6, host)?;
                            l32 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 8i32, host)?;
                            l33 = s_i32_0;
                            ops::i32_store8(vm, 0, l33, 0u32, l31)?;
                            ops::i32_store(vm, 0, l33, 4u32, l32)?;
                            l34 = l33;
                            return Ok(l34);
                        } else {
                        }
                    }
                    l35 = l6;
                    l36 = 1i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 7usize, l35, l36, host)?;
                    l6 = s_i64_0;
                    continue 'blk_8;
                    break 'blk_8;
                }
            }
            l6 = 0i64;
            s_i32_0 = ops::i32_load(vm, 0, l0, 20u32)?;
            l37 = s_i32_0;
            'blk_11: {
                'blk_12: loop {
                    vm.deduct_1(host)?;
                    l38 = l6;
                    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l37, host)?;
                    l39 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, l38, l39, host)?;
                    if ops::i32_eqz(s_i32_0) != 0 {
                        break 'blk_11;
                    }
                    l40 = l37;
                    l41 = l6;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l40, l41, host)?;
                    l42 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l42, 8u32)?;
                    l43 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l43, 0u32)?;
                    'blk_13: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l43, 4u32)?;
                            l44 = s_i32_0;
                            l45 = l5;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l44, l45, host)?;
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    'blk_14: {
                        if s_i32_0 != 0 {
                            l46 = 23i32;
                            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 5usize, l6, host)?;
                            l47 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 8i32, host)?;
                            l48 = s_i32_0;
                            ops::i32_store8(vm, 0, l48, 0u32, l46)?;
                            ops::i32_store(vm, 0, l48, 4u32, l47)?;
                            l49 = l48;
                            return Ok(l49);
                        } else {
                        }
                    }
                    l50 = l6;
                    l51 = 1i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 7usize, l50, l51, host)?;
                    l6 = s_i64_0;
                    continue 'blk_12;
                    break 'blk_12;
                }
            }
            l6 = 0i64;
            s_i32_0 = ops::i32_load(vm, 0, l0, 24u32)?;
            l52 = s_i32_0;
            'blk_15: {
                'blk_16: loop {
                    vm.deduct_1(host)?;
                    l53 = l6;
                    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l52, host)?;
                    l54 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, l53, l54, host)?;
                    if ops::i32_eqz(s_i32_0) != 0 {
                        break 'blk_15;
                    }
                    l55 = l52;
                    l56 = l6;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l55, l56, host)?;
                    l57 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l57, 8u32)?;
                    l58 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l58, 0u32)?;
                    'blk_17: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l58, 4u32)?;
                            l59 = s_i32_0;
                            l60 = l5;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l59, l60, host)?;
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    'blk_18: {
                        if s_i32_0 != 0 {
                            l61 = 24i32;
                            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 5usize, l6, host)?;
                            l62 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 8i32, host)?;
                            l63 = s_i32_0;
                            ops::i32_store8(vm, 0, l63, 0u32, l61)?;
                            ops::i32_store(vm, 0, l63, 4u32, l62)?;
                            l64 = l63;
                            return Ok(l64);
                        } else {
                        }
                    }
                    l65 = l6;
                    l66 = 1i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 7usize, l65, l66, host)?;
                    l6 = s_i64_0;
                    continue 'blk_16;
                    break 'blk_16;
                }
            }
            return Err(WasmTrap::Unreachable);
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l3, 8u32)?;
            l67 = s_i32_0;
            l68 = 0i64;
            s_i32_0 = ops::i32_load(vm, 0, l0, 12u32)?;
            l69 = s_i32_0;
            'blk_19: {
                'blk_20: loop {
                    vm.deduct_1(host)?;
                    l70 = l68;
                    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l69, host)?;
                    l71 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, l70, l71, host)?;
                    if ops::i32_eqz(s_i32_0) != 0 {
                        break 'blk_19;
                    }
                    l72 = l69;
                    l73 = l68;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l72, l73, host)?;
                    l74 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l74, 0u32)?;
                    l75 = s_i32_0;
                    l76 = l4;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l75, l76, host)?;
                    'blk_21: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l74, 12u32)?;
                            l77 = s_i32_0;
                            l78 = l67;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l77, l78, host)?;
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    'blk_22: {
                        if s_i32_0 != 0 {
                            l79 = 21i32;
                            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 5usize, l68, host)?;
                            l80 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 8i32, host)?;
                            l81 = s_i32_0;
                            ops::i32_store8(vm, 0, l81, 0u32, l79)?;
                            ops::i32_store(vm, 0, l81, 4u32, l80)?;
                            l82 = l81;
                            return Ok(l82);
                        } else {
                        }
                    }
                    l83 = l68;
                    l84 = 1i64;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 7usize, l83, l84, host)?;
                    l68 = s_i64_0;
                    continue 'blk_20;
                    break 'blk_20;
                }
            }
            'blk_23: {
                if l2 != 0 {
                    l68 = 0i64;
                    s_i32_0 = ops::i32_load(vm, 0, l0, 16u32)?;
                    l85 = s_i32_0;
                    'blk_24: {
                        'blk_25: loop {
                            vm.deduct_1(host)?;
                            l86 = l68;
                            s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l85, host)?;
                            l87 = s_i64_0;
                            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, l86, l87, host)?;
                            if ops::i32_eqz(s_i32_0) != 0 {
                                break 'blk_24;
                            }
                            l88 = l85;
                            l89 = l68;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l88, l89, host)?;
                            l90 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l90, 0u32)?;
                            l91 = s_i32_0;
                            l92 = l4;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l91, l92, host)?;
                            'blk_26: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l90, 12u32)?;
                                    l93 = s_i32_0;
                                    l94 = l67;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l93, l94, host)?;
                                } else {
                                    s_i32_0 = 0i32;
                                }
                            }
                            'blk_27: {
                                if s_i32_0 != 0 {
                                    l95 = 22i32;
                                    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 5usize, l68, host)?;
                                    l96 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 8i32, host)?;
                                    l97 = s_i32_0;
                                    ops::i32_store8(vm, 0, l97, 0u32, l95)?;
                                    ops::i32_store(vm, 0, l97, 4u32, l96)?;
                                    l98 = l97;
                                    return Ok(l98);
                                } else {
                                }
                            }
                            l99 = l68;
                            l100 = 1i64;
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 7usize, l99, l100, host)?;
                            l68 = s_i64_0;
                            continue 'blk_25;
                            break 'blk_25;
                        }
                    }
                    l68 = 0i64;
                    s_i32_0 = ops::i32_load(vm, 0, l0, 20u32)?;
                    l101 = s_i32_0;
                    'blk_28: {
                        'blk_29: loop {
                            vm.deduct_1(host)?;
                            l102 = l68;
                            s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l101, host)?;
                            l103 = s_i64_0;
                            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, l102, l103, host)?;
                            if ops::i32_eqz(s_i32_0) != 0 {
                                break 'blk_28;
                            }
                            l104 = l101;
                            l105 = l68;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l104, l105, host)?;
                            l106 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l106, 0u32)?;
                            l107 = s_i32_0;
                            l108 = l4;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l107, l108, host)?;
                            'blk_30: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l106, 12u32)?;
                                    l109 = s_i32_0;
                                    l110 = l67;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l109, l110, host)?;
                                } else {
                                    s_i32_0 = 0i32;
                                }
                            }
                            'blk_31: {
                                if s_i32_0 != 0 {
                                    l111 = 23i32;
                                    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 5usize, l68, host)?;
                                    l112 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 8i32, host)?;
                                    l113 = s_i32_0;
                                    ops::i32_store8(vm, 0, l113, 0u32, l111)?;
                                    ops::i32_store(vm, 0, l113, 4u32, l112)?;
                                    l114 = l113;
                                    return Ok(l114);
                                } else {
                                }
                            }
                            l115 = l68;
                            l116 = 1i64;
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 7usize, l115, l116, host)?;
                            l68 = s_i64_0;
                            continue 'blk_29;
                            break 'blk_29;
                        }
                    }
                    l68 = 0i64;
                    s_i32_0 = ops::i32_load(vm, 0, l0, 24u32)?;
                    l117 = s_i32_0;
                    'blk_32: {
                        'blk_33: loop {
                            vm.deduct_1(host)?;
                            l118 = l68;
                            s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l117, host)?;
                            l119 = s_i64_0;
                            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, l118, l119, host)?;
                            if ops::i32_eqz(s_i32_0) != 0 {
                                break 'blk_32;
                            }
                            l120 = l117;
                            l121 = l68;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l120, l121, host)?;
                            l122 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l122, 0u32)?;
                            l123 = s_i32_0;
                            l124 = l4;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l123, l124, host)?;
                            'blk_34: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l122, 12u32)?;
                                    l125 = s_i32_0;
                                    l126 = l67;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l125, l126, host)?;
                                } else {
                                    s_i32_0 = 0i32;
                                }
                            }
                            'blk_35: {
                                if s_i32_0 != 0 {
                                    l127 = 24i32;
                                    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 5usize, l68, host)?;
                                    l128 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 8i32, host)?;
                                    l129 = s_i32_0;
                                    ops::i32_store8(vm, 0, l129, 0u32, l127)?;
                                    ops::i32_store(vm, 0, l129, 4u32, l128)?;
                                    l130 = l129;
                                    return Ok(l130);
                                } else {
                                }
                            }
                            l131 = l68;
                            l132 = 1i64;
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 7usize, l131, l132, host)?;
                            l68 = s_i64_0;
                            continue 'blk_33;
                            break 'blk_33;
                        }
                    }
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
            l133 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l133, 0u32)?;
            l134 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l133, 4u32)?;
            l135 = s_i32_0;
            l136 = 0i32;
            'blk_36: {
                'blk_37: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l136, l135) != 0 {
                        break 'blk_36;
                    }
                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l134, ops::i32_mul(l136, 4i32)), 0u32)?;
                    l137 = s_i32_0;
                    'blk_38: {
                        s_i32_0 = ops::i32_load(vm, 0, l137, 0u32)?;
                        l138 = s_i32_0;
                        l139 = l67;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l138, l139, host)?;
                        'blk_39: {
                            if s_i32_0 != 0 {
                                s_i32_0 = ops::i32_load8_u(vm, 0, l137, 4u32)?;
                                l140 = s_i32_0;
                                l141 = 3i32;
                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l140, l141, host)?;
                            } else {
                                s_i32_0 = 0i32;
                            }
                        }
                        'blk_40: {
                            if s_i32_0 != 0 {
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l2, host)?;
                                'blk_41: {
                                    if s_i32_0 != 0 {
                                        s_i32_0 = ops::i32_load8_u(vm, 0, l137, 4u32)?;
                                        l142 = s_i32_0;
                                        l143 = 0i32;
                                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, l142, l143, host)?;
                                    } else {
                                        s_i32_0 = 0i32;
                                    }
                                }
                                'blk_42: {
                                    if s_i32_0 != 0 {
                                        return Err(WasmTrap::Unreachable);
                                    } else {
                                    }
                                }
                                l144 = 21i32;
                                s_i32_0 = ops::i32_load8_u(vm, 0, l137, 4u32)?;
                                l145 = s_i32_0;
                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, l144, l145, host)?;
                                l146 = s_i32_0;
                                s_i32_0 = ops::i32_load(vm, 0, l137, 8u32)?;
                                l147 = s_i32_0;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, 8i32, host)?;
                                l148 = s_i32_0;
                                ops::i32_store8(vm, 0, l148, 0u32, l146)?;
                                ops::i32_store(vm, 0, l148, 4u32, l147)?;
                                l149 = l148;
                                return Ok(l149);
                            } else {
                            }
                        }
                    }
                    l136 = ops::i32_add(l136, 1i32);
                    continue 'blk_37;
                    break 'blk_37;
                }
            }
            return Err(WasmTrap::Unreachable);
        }
    }
    return Err(WasmTrap::Unreachable);
    }

    #[inline(never)]
    pub fn f_ac518031f97b_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = p3;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut l10: i32 = 0i32;
    let mut l11: i32 = 0i32;
    let mut l12: i32 = 0i32;
    let mut l13: i32 = 0i32;
    let mut l14: i32 = 0i32;
    let mut l15: i32 = 0i32;
    let mut l16: i32 = 0i32;
    let mut l17: i32 = 0i32;
    let mut l18: i32 = 0i32;
    let mut l19: i32 = 0i32;
    let mut l20: i32 = 0i32;
    let mut l21: i32 = 0i32;
    let mut l22: i32 = 0i32;
    let mut l23: i32 = 0i32;
    let mut l24: i32 = 0i32;
    let mut l25: i32 = 0i32;
    let mut l26: i32 = 0i32;
    let mut l27: i32 = 0i32;
    let mut l28: i32 = 0i32;
    let mut l29: i32 = 0i32;
    let mut l30: i32 = 0i32;
    let mut l31: i32 = 0i32;
    let mut l32: i32 = 0i32;
    let mut l33: i32 = 0i32;
    let mut l34: i32 = 0i32;
    let mut l35: i32 = 0i32;
    let mut l36: i32 = 0i32;
    let mut l37: i32 = 0i32;
    let mut l38: i32 = 0i32;
    let mut l39: i32 = 0i32;
    let mut l40: i32 = 0i32;
    let mut l41: i32 = 0i32;
    let mut l42: i32 = 0i32;
    let mut l43: i32 = 0i32;
    let mut l44: i32 = 0i32;
    let mut l45: i32 = 0i32;
    let mut l46: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load8_u(vm, 0, l3, 0u32)?;
    l4 = s_i32_0;
    l5 = l4;
    l6 = 15i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l5, l6, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l7 = l4;
            let __t0 = l7;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 2usize, __t0);
        } else {
        }
    }
    l8 = l4;
    l9 = 16i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l8, l9, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            l10 = l4;
            l11 = 20i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l10, l11, host)?;
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_3: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l3, 8u32)?;
            l12 = s_i32_0;
            s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 4usize, l12, host)?;
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 5usize, s_i64_0, host)?;
            l13 = s_i32_0;
            l14 = l12;
            s_i32_0 = ops::i32_load(vm, 0, l14, 0u32)?;
            l15 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l14, 4u32)?;
            l16 = s_i32_0;
            l17 = 0i32;
            'blk_4: {
                'blk_5: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l17, l16) != 0 {
                        break 'blk_4;
                    }
                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l15, ops::i32_mul(l17, 4i32)), 0u32)?;
                    l18 = s_i32_0;
                    'blk_6: {
                        l19 = l13;
                        l20 = l0;
                        l21 = l1;
                        l22 = l2;
                        l23 = l18;
                        vm.enter_call()?;
                        let __call_res = Self::f_ac518031f97b(vm, dispatch, g_map, c_map, l20, l21, l22, l23, host);
                        vm.exit_call();
                        s_i32_0 = __call_res?;
                        l24 = s_i32_0;
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l19, l24, host)?;
                    }
                    l17 = ops::i32_add(l17, 1i32);
                    continue 'blk_5;
                    break 'blk_5;
                }
            }
            l25 = l4;
            l26 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l13, host)?;
            l27 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 12i32, host)?;
            l28 = s_i32_0;
            ops::i32_store8(vm, 0, l28, 0u32, l25)?;
            ops::i32_store(vm, 0, l28, 4u32, l26)?;
            ops::i32_store(vm, 0, l28, 8u32, l27)?;
            l29 = l28;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l29));
        } else {
        }
    }
    l30 = l4;
    l31 = 21i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l30, l31, host)?;
    'blk_7: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            l32 = l4;
            l33 = 22i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l32, l33, host)?;
        }
    }
    'blk_8: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l2, host)?;
            'blk_9: {
                if s_i32_0 != 0 {
                    l34 = l4;
                    l35 = 22i32;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l34, l35, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_10: {
                if s_i32_0 != 0 {
                    return Err(WasmTrap::Unreachable);
                } else {
                }
            }
            l36 = l0;
            l37 = l1;
            l38 = l2;
            s_i32_0 = ops::i32_load(vm, 0, l3, 4u32)?;
            l39 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 11usize, l36, l37, l38, l39, host)?;
            l40 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l40, 0u32)?;
            l41 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l40, 4u32)?;
            l42 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
            l43 = s_i32_0;
            ops::i32_store(vm, 0, l43, 0u32, ops::i32_add(l43, 16i32))?;
            ops::i32_store(vm, 0, l43, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l43, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l43, 12u32, 1i32)?;
            l44 = l43;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 12i32, host)?;
            l45 = s_i32_0;
            ops::i32_store8(vm, 0, l45, 0u32, l41)?;
            ops::i32_store(vm, 0, l45, 4u32, l42)?;
            ops::i32_store(vm, 0, l45, 8u32, l44)?;
            l46 = l45;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l46));
        } else {
        }
    }
    return Err(WasmTrap::Unreachable);
    }

    #[inline(never)]
    pub fn f_ac518031f97b(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_ac518031f97b_step(vm, dispatch, g_map, c_map, p0, p1, p2, p3, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_b6d4ada8fbbe(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    'self_tail: loop {
        vm.deduct_1(host)?;
        let mut l3: i32 = 0i32;
        let mut l4: i32 = 0i32;
        let mut l5: i32 = 0i32;
        let mut l6: i32 = 0i32;
        let mut l7: i32 = 0i32;
        let mut l8: i32 = 0i32;
        let mut l9: i32 = 0i32;
        let mut l10: i32 = 0i32;
        let mut l11: i32 = 0i32;
        let mut l12: i32 = 0i32;
        let mut l13: i32 = 0i32;
        let mut l14: i32 = 0i32;
        let mut l15: i32 = 0i32;
        let mut l16: i32 = 0i32;
        let mut l17: i32 = 0i32;
        let mut l18: i32 = 0i32;
        let mut l19: i32 = 0i32;
        let mut l20: i32 = 0i32;
        let mut l21: i32 = 0i32;
        let mut l22: i32 = 0i32;
        let mut l23: i32 = 0i32;
        let mut l24: i32 = 0i32;
        let mut l25: i32 = 0i32;
        let mut l26: i32 = 0i32;
        let mut l27: i32 = 0i32;
        let mut l28: i64 = 0i64;
        let mut l29: i64 = 0i64;
        let mut l30: i32 = 0i32;
        let mut l31: i32 = 0i32;
        let mut l32: i32 = 0i32;
        let mut l33: i32 = 0i32;
        let mut l34: i64 = 0i64;
        let mut l35: i32 = 0i32;
        let mut l36: i32 = 0i32;
        let mut l37: i32 = 0i32;
        let mut l38: i64 = 0i64;
        let mut l39: i32 = 0i32;
        let mut l40: i32 = 0i32;
        let mut l41: i64 = 0i64;
        let mut l42: i32 = 0i32;
        let mut l43: i32 = 0i32;
        let mut l44: i32 = 0i32;
        let mut l45: i32 = 0i32;
        let mut l46: i32 = 0i32;
        let mut l47: i32 = 0i32;
        let mut l48: i32 = 0i32;
        let mut l49: i32 = 0i32;
        let mut l50: i32 = 0i32;
        let mut l51: i32 = 0i32;
        let mut l52: i32 = 0i32;
        let mut l53: i32 = 0i32;
        let mut l54: i32 = 0i32;
        let mut l55: i32 = 0i32;
        let mut l56: i64 = 0i64;
        let mut l57: i32 = 0i32;
        let mut l58: i32 = 0i32;
        let mut l59: i32 = 0i32;
        let mut l60: i32 = 0i32;
        let mut l61: i64 = 0i64;
        let mut l62: i64 = 0i64;
        let mut l63: i32 = 0i32;
        let mut l64: i32 = 0i32;
        let mut l65: i32 = 0i32;
        let mut l66: i32 = 0i32;
        let mut l67: i64 = 0i64;
        let mut l68: i32 = 0i32;
        let mut l69: i32 = 0i32;
        let mut l70: i32 = 0i32;
        let mut l71: i32 = 0i32;
        let mut l72: i32 = 0i32;
        let mut l73: i64 = 0i64;
        let mut l74: i32 = 0i32;
        let mut l75: i32 = 0i32;
        let mut l76: i64 = 0i64;
        let mut l77: i64 = 0i64;
        let mut l78: i32 = 0i32;
        let mut l79: i32 = 0i32;
        let mut l80: i32 = 0i32;
        let mut l81: i32 = 0i32;
        let mut l82: i64 = 0i64;
        let mut l83: i32 = 0i32;
        let mut l84: i32 = 0i32;
        let mut l85: i32 = 0i32;
        let mut l86: i32 = 0i32;
        let mut l87: i64 = 0i64;
        let mut l88: i32 = 0i32;
        let mut l89: i32 = 0i32;
        let mut l90: i32 = 0i32;
        let mut l91: i32 = 0i32;
        let mut l92: i32 = 0i32;
        let mut l93: i64 = 0i64;
        let mut l94: i32 = 0i32;
        let mut l95: i32 = 0i32;
        let mut l96: i32 = 0i32;
        let mut l97: i32 = 0i32;
        let mut l98: i32 = 0i32;
        let mut l99: i32 = 0i32;
        let mut l100: i32 = 0i32;
        let mut l101: i32 = 0i32;
        let mut l102: i32 = 0i32;
        let mut l103: i32 = 0i32;
        let mut l104: i32 = 0i32;
        let mut l105: i32 = 0i32;
        let mut l106: i32 = 0i32;
        let mut l107: i32 = 0i32;
        let mut l108: i32 = 0i32;
        let mut l109: i32 = 0i32;
        let mut l110: i32 = 0i32;
        let mut l111: i64 = 0i64;
        let mut l112: i32 = 0i32;
        let mut l113: i32 = 0i32;
        let mut l114: i32 = 0i32;
        let mut l115: i32 = 0i32;
        let mut l116: i32 = 0i32;
        let mut l117: i32 = 0i32;
        let mut l118: i32 = 0i32;
        let mut l119: i32 = 0i32;
        let mut l120: i32 = 0i32;
        let mut l121: i32 = 0i32;
        let mut l122: i32 = 0i32;
        let mut l123: i32 = 0i32;
        let mut l124: i32 = 0i32;
        let mut l125: i64 = 0i64;
        let mut l126: i32 = 0i32;
        let mut l127: i32 = 0i32;
        let mut l128: i32 = 0i32;
        let mut l129: i32 = 0i32;
        let mut l130: i32 = 0i32;
        let mut l131: i32 = 0i32;
        let mut l132: i32 = 0i32;
        let mut l133: i32 = 0i32;
        let mut l134: i32 = 0i32;
        let mut l135: i64 = 0i64;
        let mut l136: i64 = 0i64;
        let mut l137: i32 = 0i32;
        let mut l138: i64 = 0i64;
        let mut l139: i64 = 0i64;
        let mut l140: i64 = 0i64;
        let mut l141: i32 = 0i32;
        let mut l142: i32 = 0i32;
        let mut l143: i64 = 0i64;
        let mut l144: i32 = 0i32;
        let mut l145: i32 = 0i32;
        let mut l146: i64 = 0i64;
        let mut l147: i32 = 0i32;
        let mut l148: i32 = 0i32;
        let mut l149: i64 = 0i64;
        let mut l150: i64 = 0i64;
        let mut l151: i32 = 0i32;
        dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
        s_i32_0 = ops::i32_load8_u(vm, 0, l1, 0u32)?;
        l3 = s_i32_0;
        s_i32_0 = ops::i32_load8_u(vm, 0, l2, 0u32)?;
        l4 = s_i32_0;
        l5 = l3;
        l6 = 13i32;
        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l5, l6, host)?;
        'blk_1: {
            if s_i32_0 != 0 {
                s_i32_0 = 1i32;
            } else {
                l7 = l3;
                l8 = 14i32;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l7, l8, host)?;
            }
        }
        'blk_2: {
            if s_i32_0 != 0 {
                l9 = l4;
                l10 = 13i32;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l9, l10, host)?;
                'blk_3: {
                    if s_i32_0 != 0 {
                        s_i32_0 = 1i32;
                    } else {
                        l11 = l4;
                        l12 = 14i32;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l11, l12, host)?;
                    }
                }
            } else {
                s_i32_0 = 0i32;
            }
        }
        'blk_4: {
            if s_i32_0 != 0 {
                l13 = 1i32;
                return Ok(l13);
            } else {
            }
        }
        l14 = l3;
        l15 = 3i32;
        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l14, l15, host)?;
        'blk_5: {
            if s_i32_0 != 0 {
                s_i32_0 = 1i32;
            } else {
                l16 = l3;
                l17 = 15i32;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l16, l17, host)?;
            }
        }
        'blk_6: {
            if s_i32_0 != 0 {
                l18 = l4;
                l19 = 3i32;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l18, l19, host)?;
                'blk_7: {
                    if s_i32_0 != 0 {
                        s_i32_0 = 1i32;
                    } else {
                        l20 = l4;
                        l21 = 15i32;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l20, l21, host)?;
                    }
                }
            } else {
                s_i32_0 = 0i32;
            }
        }
        'blk_8: {
            if s_i32_0 != 0 {
                l22 = 1i32;
                return Ok(l22);
            } else {
            }
        }
        l23 = l3;
        l24 = 19i32;
        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l23, l24, host)?;
        'blk_9: {
            if s_i32_0 != 0 {
                l25 = l4;
                l26 = 18i32;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l25, l26, host)?;
            } else {
                s_i32_0 = 0i32;
            }
        }
        'blk_10: {
            if s_i32_0 != 0 {
                s_i32_0 = ops::i32_load(vm, 0, l2, 8u32)?;
                l27 = s_i32_0;
                s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 2usize, l27, host)?;
                l28 = s_i64_0;
                l29 = 2i64;
                s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 3usize, l28, l29, host)?;
                'blk_11: {
                    if s_i32_0 != 0 {
                        l30 = l0;
                        l31 = 2i32;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l31, host)?;
                        l32 = s_i32_0;
                        l33 = l27;
                        l34 = 0i64;
                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l33, l34, host)?;
                        l35 = s_i32_0;
                        vm.enter_call()?;
                        let __call_res = Self::f_b6d4ada8fbbe(vm, dispatch, g_map, c_map, l30, l32, l35, host);
                        vm.exit_call();
                        s_i32_0 = __call_res?;
                        'blk_12: {
                            if s_i32_0 != 0 {
                                l36 = l0;
                                s_i32_0 = ops::i32_load(vm, 0, l1, 8u32)?;
                                l37 = s_i32_0;
                                l38 = 0i64;
                                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l37, l38, host)?;
                                l39 = s_i32_0;
                                l40 = l27;
                                l41 = 1i64;
                                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l40, l41, host)?;
                                l42 = s_i32_0;
                                vm.enter_call()?;
                                let __call_res = Self::f_b6d4ada8fbbe(vm, dispatch, g_map, c_map, l36, l39, l42, host);
                                vm.exit_call();
                                s_i32_0 = __call_res?;
                            } else {
                                s_i32_0 = 0i32;
                            }
                        }
                    } else {
                        s_i32_0 = 0i32;
                    }
                }
                l43 = s_i32_0;
                return Ok(l43);
            } else {
            }
        }
        l44 = l3;
        l45 = 18i32;
        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l44, l45, host)?;
        'blk_13: {
            if s_i32_0 != 0 {
                l46 = l4;
                l47 = 19i32;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l46, l47, host)?;
            } else {
                s_i32_0 = 0i32;
            }
        }
        'blk_14: {
            if s_i32_0 != 0 {
                l48 = l0;
                l49 = l2;
                l50 = l1;
                let __t0 = l48;
                let __t1 = l49;
                let __t2 = l50;
                l0 = __t0;
                l1 = __t1;
                l2 = __t2;
                continue 'self_tail;
            } else {
            }
        }
        l51 = l3;
        l52 = 20i32;
        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l51, l52, host)?;
        'blk_15: {
            if s_i32_0 != 0 {
                l53 = l4;
                l54 = 18i32;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l53, l54, host)?;
            } else {
                s_i32_0 = 0i32;
            }
        }
        'blk_16: {
            if s_i32_0 != 0 {
                s_i32_0 = ops::i32_load(vm, 0, l1, 8u32)?;
                l55 = s_i32_0;
                l56 = 0i64;
                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l55, l56, host)?;
                l57 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l2, 8u32)?;
                l58 = s_i32_0;
                s_i32_0 = ops::i32_load8_u(vm, 0, l57, 0u32)?;
                l59 = s_i32_0;
                l60 = 0i32;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l59, l60, host)?;
                'blk_17: {
                    if s_i32_0 != 0 {
                        s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 2usize, l58, host)?;
                        l61 = s_i64_0;
                        l62 = 2i64;
                        s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 3usize, l61, l62, host)?;
                        'blk_18: {
                            if s_i32_0 != 0 {
                                l63 = l0;
                                l64 = 2i32;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l64, host)?;
                                l65 = s_i32_0;
                                l66 = l58;
                                l67 = 0i64;
                                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l66, l67, host)?;
                                l68 = s_i32_0;
                                vm.enter_call()?;
                                let __call_res = Self::f_b6d4ada8fbbe(vm, dispatch, g_map, c_map, l63, l65, l68, host);
                                vm.exit_call();
                                s_i32_0 = __call_res?;
                                'blk_19: {
                                    if s_i32_0 != 0 {
                                        l69 = l0;
                                        l70 = 3i32;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l70, host)?;
                                        l71 = s_i32_0;
                                        l72 = l58;
                                        l73 = 1i64;
                                        vm.deduct_1(host)?;
                                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l72, l73, host)?;
                                        l74 = s_i32_0;
                                        vm.enter_call()?;
                                        let __call_res = Self::f_b6d4ada8fbbe(vm, dispatch, g_map, c_map, l69, l71, l74, host);
                                        vm.exit_call();
                                        s_i32_0 = __call_res?;
                                    } else {
                                        s_i32_0 = 0i32;
                                    }
                                }
                            } else {
                                s_i32_0 = 0i32;
                            }
                        }
                        l75 = s_i32_0;
                        return Ok(l75);
                    } else {
                        s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 2usize, l58, host)?;
                        l76 = s_i64_0;
                        l77 = 3i64;
                        s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 3usize, l76, l77, host)?;
                        'blk_20: {
                            if s_i32_0 != 0 {
                                l78 = l0;
                                l79 = 2i32;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l79, host)?;
                                l80 = s_i32_0;
                                l81 = l58;
                                l82 = 0i64;
                                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l81, l82, host)?;
                                l83 = s_i32_0;
                                vm.enter_call()?;
                                let __call_res = Self::f_b6d4ada8fbbe(vm, dispatch, g_map, c_map, l78, l80, l83, host);
                                vm.exit_call();
                                s_i32_0 = __call_res?;
                                'blk_21: {
                                    if s_i32_0 != 0 {
                                        l84 = l0;
                                        l85 = l57;
                                        l86 = l58;
                                        l87 = 1i64;
                                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l86, l87, host)?;
                                        vm.deduct_1(host)?;
                                        l88 = s_i32_0;
                                        vm.enter_call()?;
                                        let __call_res = Self::f_b6d4ada8fbbe(vm, dispatch, g_map, c_map, l84, l85, l88, host);
                                        vm.exit_call();
                                        s_i32_0 = __call_res?;
                                        'blk_22: {
                                            if s_i32_0 != 0 {
                                                l89 = l0;
                                                l90 = 3i32;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l90, host)?;
                                                l91 = s_i32_0;
                                                l92 = l58;
                                                l93 = 2i64;
                                                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l92, l93, host)?;
                                                l94 = s_i32_0;
                                                vm.enter_call()?;
                                                let __call_res = Self::f_b6d4ada8fbbe(vm, dispatch, g_map, c_map, l89, l91, l94, host);
                                                vm.exit_call();
                                                s_i32_0 = __call_res?;
                                            } else {
                                                s_i32_0 = 0i32;
                                            }
                                        }
                                    } else {
                                        s_i32_0 = 0i32;
                                    }
                                }
                            } else {
                                s_i32_0 = 0i32;
                            }
                        }
                        l95 = s_i32_0;
                        return Ok(l95);
                    }
                }
                return Err(WasmTrap::Unreachable);
            } else {
            }
        }
        l96 = l3;
        l97 = 18i32;
        vm.deduct_1(host)?;
        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l96, l97, host)?;
        'blk_23: {
            if s_i32_0 != 0 {
                l98 = l4;
                l99 = 20i32;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l98, l99, host)?;
            } else {
                s_i32_0 = 0i32;
            }
        }
        'blk_24: {
            if s_i32_0 != 0 {
                l100 = l0;
                l101 = l2;
                l102 = l1;
                let __t3 = l100;
                let __t4 = l101;
                let __t5 = l102;
                l0 = __t3;
                l1 = __t4;
                l2 = __t5;
                continue 'self_tail;
            } else {
            }
        }
        l103 = l3;
        l104 = 16i32;
        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l103, l104, host)?;
        'blk_25: {
            if s_i32_0 != 0 {
                l105 = l4;
                l106 = 13i32;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l105, l106, host)?;
                'blk_26: {
                    if s_i32_0 != 0 {
                        s_i32_0 = 1i32;
                    } else {
                        l107 = l4;
                        l108 = 14i32;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l107, l108, host)?;
                    }
                }
                'blk_27: {
                    if s_i32_0 != 0 {
                        l109 = l0;
                        s_i32_0 = ops::i32_load(vm, 0, l1, 8u32)?;
                        l110 = s_i32_0;
                        l111 = 0i64;
                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l110, l111, host)?;
                        l112 = s_i32_0;
                        l113 = 12i32;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l113, host)?;
                        l114 = s_i32_0;
                        let __t6 = l109;
                        let __t7 = l112;
                        let __t8 = l114;
                        l0 = __t6;
                        l1 = __t7;
                        l2 = __t8;
                        continue 'self_tail;
                    } else {
                    }
                }
            } else {
            }
        }
        l115 = l4;
        l116 = 16i32;
        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l115, l116, host)?;
        'blk_28: {
            if s_i32_0 != 0 {
                l117 = l3;
                l118 = 13i32;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l117, l118, host)?;
                'blk_29: {
                    if s_i32_0 != 0 {
                        s_i32_0 = 1i32;
                    } else {
                        l119 = l3;
                        l120 = 14i32;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l119, l120, host)?;
                    }
                }
                'blk_30: {
                    if s_i32_0 != 0 {
                        l121 = l0;
                        l122 = 12i32;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l122, host)?;
                        l123 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l2, 8u32)?;
                        l124 = s_i32_0;
                        l125 = 0i64;
                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l124, l125, host)?;
                        l126 = s_i32_0;
                        let __t9 = l121;
                        let __t10 = l123;
                        let __t11 = l126;
                        l0 = __t9;
                        l1 = __t10;
                        l2 = __t11;
                        continue 'self_tail;
                    } else {
                    }
                }
            } else {
            }
        }
        l127 = l3;
        l128 = l4;
        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l127, l128, host)?;
        'blk_31: {
            if s_i32_0 != 0 {
                l129 = 0i32;
                return Ok(l129);
            } else {
            }
        }
        s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
        l130 = s_i32_0;
        s_i32_0 = ops::i32_load(vm, 0, l2, 4u32)?;
        l131 = s_i32_0;
        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l130, l131, host)?;
        'blk_32: {
            if s_i32_0 != 0 {
                l132 = 0i32;
                return Ok(l132);
            } else {
            }
        }
        s_i32_0 = ops::i32_load(vm, 0, l1, 8u32)?;
        l133 = s_i32_0;
        s_i32_0 = ops::i32_load(vm, 0, l2, 8u32)?;
        l134 = s_i32_0;
        s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 2usize, l133, host)?;
        l135 = s_i64_0;
        s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 2usize, l134, host)?;
        l136 = s_i64_0;
        s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 8usize, l135, l136, host)?;
        'blk_33: {
            if s_i32_0 != 0 {
                l137 = 0i32;
                return Ok(l137);
            } else {
            }
        }
        l138 = 0i64;
        'blk_34: {
            'blk_35: loop {
                vm.deduct_1(host)?;
                l139 = l138;
                s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 2usize, l133, host)?;
                l140 = s_i64_0;
                s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 9usize, l139, l140, host)?;
                if ops::i32_eqz(s_i32_0) != 0 {
                    break 'blk_34;
                }
                l141 = l0;
                l142 = l133;
                l143 = l138;
                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l142, l143, host)?;
                l144 = s_i32_0;
                l145 = l134;
                l146 = l138;
                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l145, l146, host)?;
                l147 = s_i32_0;
                vm.enter_call()?;
                let __call_res = Self::f_b6d4ada8fbbe(vm, dispatch, g_map, c_map, l141, l144, l147, host);
                vm.exit_call();
                s_i32_0 = __call_res?;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, s_i32_0, host)?;
                'blk_36: {
                    if s_i32_0 != 0 {
                        l148 = 0i32;
                        return Ok(l148);
                    } else {
                    }
                }
                l149 = l138;
                l150 = 1i64;
                s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 11usize, l149, l150, host)?;
                l138 = s_i64_0;
                continue 'blk_35;
                break 'blk_35;
            }
        }
        l151 = 1i32;
        return Ok(l151);
    }
    }

    #[inline(never)]
    pub fn f_1c77fda7c66b(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i64 = 0i64;
    let mut l4: i64 = 0i64;
    let mut l5: i32 = 0i32;
    let mut l6: i64 = 0i64;
    let mut l7: i64 = 0i64;
    let mut l8: i64 = 0i64;
    let mut l9: i32 = 0i32;
    let mut l10: i32 = 0i32;
    let mut l11: i64 = 0i64;
    let mut l12: i32 = 0i32;
    let mut l13: i32 = 0i32;
    let mut l14: i64 = 0i64;
    let mut l15: i32 = 0i32;
    let mut l16: i32 = 0i32;
    let mut l17: i64 = 0i64;
    let mut l18: i64 = 0i64;
    let mut l19: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l1, host)?;
    l3 = s_i64_0;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l2, host)?;
    l4 = s_i64_0;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 2usize, l3, l4, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l5 = 0i32;
            return Ok(l5);
        } else {
        }
    }
    l6 = 0i64;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            l7 = l6;
            s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 1usize, l1, host)?;
            l8 = s_i64_0;
            s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 3usize, l7, l8, host)?;
            if ops::i32_eqz(s_i32_0) != 0 {
                break 'blk_2;
            }
            l9 = l0;
            l10 = l1;
            l11 = l6;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l10, l11, host)?;
            l12 = s_i32_0;
            l13 = l2;
            l14 = l6;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l13, l14, host)?;
            l15 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 5usize, l9, l12, l15, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, s_i32_0, host)?;
            'blk_4: {
                if s_i32_0 != 0 {
                    l16 = 0i32;
                    return Ok(l16);
                } else {
                }
            }
            l17 = l6;
            l18 = 1i64;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 7usize, l17, l18, host)?;
            l6 = s_i64_0;
            continue 'blk_3;
            break 'blk_3;
        }
    }
    l19 = 1i32;
    return Ok(l19);
    }

    #[inline(never)]
    pub fn f_e33a42c42d92(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut l10: i32 = 0i32;
    let mut l11: i32 = 0i32;
    let mut l12: i32 = 0i32;
    let mut l13: i32 = 0i32;
    let mut l14: i32 = 0i32;
    let mut l15: i32 = 0i32;
    let mut l16: i32 = 0i32;
    let mut l17: i32 = 0i32;
    let mut l18: i32 = 0i32;
    let mut l19: i32 = 0i32;
    let mut l20: i32 = 0i32;
    let mut l21: i32 = 0i32;
    let mut l22: i64 = 0i64;
    let mut l23: i32 = 0i32;
    let mut l24: i64 = 0i64;
    let mut l25: i64 = 0i64;
    let mut l26: i64 = 0i64;
    let mut l27: i32 = 0i32;
    let mut l28: i64 = 0i64;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load8_u(vm, 0, l0, 0u32)?;
    l2 = s_i32_0;
    l3 = l2;
    l4 = 18i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l3, l4, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            l5 = l2;
            l6 = 19i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l5, l6, host)?;
            'blk_2: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    l7 = l2;
                    l8 = 20i32;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l7, l8, host)?;
                }
            }
        }
    }
    'blk_3: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l0, 8u32)?;
            l9 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l9, 0u32)?;
            l10 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l9, 4u32)?;
            l11 = s_i32_0;
            l12 = 0i32;
            'blk_4: {
                'blk_5: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l12, l11) != 0 {
                        break 'blk_4;
                    }
                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l10, ops::i32_mul(l12, 4i32)), 0u32)?;
                    l13 = s_i32_0;
                    'blk_6: {
                        l14 = l13;
                        l15 = l1;
                        vm.enter_call()?;
                        let __call_res = Self::f_e33a42c42d92(vm, dispatch, g_map, c_map, l14, l15, host);
                        vm.exit_call();
                        __call_res?;
                    }
                    l12 = ops::i32_add(l12, 1i32);
                    continue 'blk_5;
                    break 'blk_5;
                }
            }
            return Ok(());
        } else {
        }
    }
    l16 = l2;
    l17 = 21i32;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l16, l17, host)?;
    'blk_7: {
        if s_i32_0 != 0 {
            l18 = l2;
            l19 = 24i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l18, l19, host)?;
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_8: {
        if s_i32_0 != 0 {
            l20 = l2;
            l21 = 21i32;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l20, l21, host)?;
            s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 5usize, s_i32_0, host)?;
            l22 = s_i64_0;
            l23 = 32i32;
            s_i64_0 = dispatch.call_p_i64_i32_ret_i64(vm, c_map, 6usize, l22, l23, host)?;
            l24 = s_i64_0;
            s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
            s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 7usize, s_i32_0, host)?;
            l25 = s_i64_0;
            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 8usize, l24, l25, host)?;
            l26 = s_i64_0;
            l27 = l1;
            l28 = l26;
            dispatch.call_p_i32_i64_ret_void(vm, c_map, 9usize, l27, l28, host)?;
        } else {
        }
    }
    return Ok(());
    }

    #[inline(never)]
    pub fn f_3dea3a5e3b79(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i64 = 0i64;
    let mut l7: i64 = 0i64;
    let mut l8: i64 = 0i64;
    let mut l9: i32 = 0i32;
    let mut l10: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l2 = l0;
    s_i32_0 = ops::i32_load(vm, 0, l2, 0u32)?;
    l3 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l2, 4u32)?;
    l4 = s_i32_0;
    l5 = 0i32;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l5, l4) != 0 {
                break 'blk_1;
            }
            s_i64_0 = ops::i64_load(vm, 0, ops::i32_add(l3, ops::i32_mul(l5, 8i32)), 0u32)?;
            l6 = s_i64_0;
            'blk_3: {
                l7 = l6;
                l8 = l1;
                s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 1usize, l7, l8, host)?;
                'blk_4: {
                    if s_i32_0 != 0 {
                        l9 = 1i32;
                        return Ok(l9);
                    } else {
                    }
                }
            }
            l5 = ops::i32_add(l5, 1i32);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l10 = 0i32;
    return Ok(l10);
    }

}
