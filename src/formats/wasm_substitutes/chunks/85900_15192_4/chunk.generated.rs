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

//! Generated native Rust WebAssembly substitute chunk `85900_15192_4`.
//! Do not edit by hand; regenerate via `./scripts/generate-wasm-substitutes`.

use ctb_wasm_substitute_rt::{
    SubstituteVm, WasmSubstituteHost, WasmTrap, ops,
};

/// Signature-normalized deduplicated WebAssembly functions first defined in this `.ctbnodes` chunk.
pub struct ChunkFns;

impl ChunkFns {
    #[inline(never)]
    pub fn f_38bd094053a4_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i64 = p2;
    let mut l3: i32 = 0i32;
    let mut l4: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_3: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, l2, host)?;
    l3 = s_i32_0;
    s_i64_0 = ops::i64_load(vm, 0, l3, 8u32)?;
    l4 = s_i64_0;
    'blk_1: {
        if ops::i64_eq(l4, l2) != 0 {
            'blk_2: {
                'blk_3: loop {
                    vm.deduct_1(host)?;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l4, host)?;
                    l5 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l5, 0u32)?;
                    'blk_4: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l5, 4u32)?;
                            l6 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l6, host)?;
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    if ops::i32_eqz(s_i32_0) != 0 {
                        break 'blk_2;
                    }
                    l4 = ops::i64_add(l4, 1i64);
                    continue 'blk_3;
                    break 'blk_3;
                }
            }
        } else {
        }
    }
    'blk_5: {
        if ops::i64_eq(l4, l2) != 0 {
            l7 = 7i32;
            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 4i32, host)?;
            l8 = s_i32_3;
            ops::i32_store(vm, 0, l8, 0u32, l7)?;
            let __t0 = l0;
            let __t1 = l1;
            let __t2 = l2;
            let __t3 = l8;
            return dispatch.tail_step_p_i32_i32_i64_i32_ret_i32(c_map, 5usize, __t0, __t1, __t2, __t3);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 6usize, l0, l2, l4, host)?;
    l9 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l9, 0u32)?;
    'blk_6: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l10 = 7i32;
            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 4i32, host)?;
            l11 = s_i32_3;
            ops::i32_store(vm, 0, l11, 0u32, l10)?;
            let __t4 = l0;
            let __t5 = l1;
            let __t6 = l4;
            let __t7 = l11;
            return dispatch.tail_step_p_i32_i32_i64_i32_ret_i32(c_map, 5usize, __t4, __t5, __t6, __t7);
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l9, 4u32)?;
            l12 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l12, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, s_i32_0, host)?;
            l13 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l13, 0u32)?;
            'blk_7: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    s_i32_0 = ops::i32_load8_u(vm, 0, l13, 8u32)?;
                    l14 = s_i32_0;
                    l15 = 7i32;
                    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 4i32, host)?;
                    l16 = s_i32_3;
                    ops::i32_store(vm, 0, l16, 0u32, l15)?;
                    let __t8 = l0;
                    let __t9 = l1;
                    let __t10 = l4;
                    let __t11 = l16;
                    return dispatch.tail_step_p_i32_i32_i64_i32_ret_i32(c_map, 5usize, __t8, __t9, __t10, __t11);
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l13, 4u32)?;
                    l17 = s_i32_0;
                    l18 = 19i32;
                    l19 = 0i32;
                    l20 = 0i32;
                    l21 = 0i32;
                    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l22 = s_i32_3;
                    ops::i32_store(vm, 0, l22, 0u32, ops::i32_add(l22, 16i32))?;
                    ops::i32_store(vm, 0, l22, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l22, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l22, 12u32, 1i32)?;
                    l23 = l22;
                    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 8i32, host)?;
                    l24 = s_i32_3;
                    ops::i32_store8(vm, 0, l24, 0u32, l19)?;
                    ops::i32_store8(vm, 0, l24, 1u32, l20)?;
                    ops::i32_store8(vm, 0, l24, 2u32, l21)?;
                    ops::i32_store(vm, 0, l24, 4u32, l23)?;
                    l25 = l24;
                    l26 = 0i32;
                    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 4i32, host)?;
                    l27 = s_i32_3;
                    ops::i32_store(vm, 0, l27, 0u32, l26)?;
                    l28 = l27;
                    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l29 = s_i32_3;
                    ops::i32_store(vm, 0, l29, 0u32, ops::i32_add(l29, 16i32))?;
                    ops::i32_store(vm, 0, l29, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l29, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l29, 12u32, 1i32)?;
                    l30 = l29;
                    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l31 = s_i32_3;
                    ops::i32_store(vm, 0, l31, 0u32, ops::i32_add(l31, 16i32))?;
                    ops::i32_store(vm, 0, l31, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l31, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l31, 12u32, 1i32)?;
                    l32 = l31;
                    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l33 = s_i32_3;
                    ops::i32_store(vm, 0, l33, 0u32, ops::i32_add(l33, 16i32))?;
                    ops::i32_store(vm, 0, l33, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l33, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l33, 12u32, 1i32)?;
                    l34 = l33;
                    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l35 = s_i32_3;
                    ops::i32_store(vm, 0, l35, 0u32, ops::i32_add(l35, 16i32))?;
                    ops::i32_store(vm, 0, l35, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l35, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l35, 12u32, 1i32)?;
                    l36 = l35;
                    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l37 = s_i32_3;
                    ops::i32_store(vm, 0, l37, 0u32, ops::i32_add(l37, 16i32))?;
                    ops::i32_store(vm, 0, l37, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l37, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l37, 12u32, 1i32)?;
                    l38 = l37;
                    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l39 = s_i32_3;
                    ops::i32_store(vm, 0, l39, 0u32, ops::i32_add(l39, 16i32))?;
                    ops::i32_store(vm, 0, l39, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l39, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l39, 12u32, 1i32)?;
                    l40 = l39;
                    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l41 = s_i32_3;
                    ops::i32_store(vm, 0, l41, 0u32, ops::i32_add(l41, 16i32))?;
                    ops::i32_store(vm, 0, l41, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l41, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l41, 12u32, 1i32)?;
                    l42 = l41;
                    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l43 = s_i32_3;
                    ops::i32_store(vm, 0, l43, 0u32, ops::i32_add(l43, 16i32))?;
                    ops::i32_store(vm, 0, l43, 4u32, 0i32)?;
                    vm.deduct_1(host)?;
                    ops::i32_store(vm, 0, l43, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l43, 12u32, 1i32)?;
                    l44 = l43;
                    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l45 = s_i32_3;
                    ops::i32_store(vm, 0, l45, 0u32, ops::i32_add(l45, 16i32))?;
                    ops::i32_store(vm, 0, l45, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l45, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l45, 12u32, 1i32)?;
                    l46 = l45;
                    l47 = 0i32;
                    l48 = 0i32;
                    l49 = 0i32;
                    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l50 = s_i32_3;
                    ops::i32_store(vm, 0, l50, 0u32, ops::i32_add(l50, 16i32))?;
                    ops::i32_store(vm, 0, l50, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l50, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l50, 12u32, 1i32)?;
                    l51 = l50;
                    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 8i32, host)?;
                    l52 = s_i32_3;
                    ops::i32_store8(vm, 0, l52, 0u32, l49)?;
                    ops::i32_store(vm, 0, l52, 4u32, l51)?;
                    l53 = l52;
                    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
                    l54 = s_i32_3;
                    ops::i32_store(vm, 0, l54, 0u32, l47)?;
                    ops::i32_store8(vm, 0, l54, 4u32, l48)?;
                    ops::i32_store(vm, 0, l54, 8u32, l53)?;
                    l55 = l54;
                    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l56 = s_i32_3;
                    ops::i32_store(vm, 0, l56, 0u32, ops::i32_add(l56, 16i32))?;
                    ops::i32_store(vm, 0, l56, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l56, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l56, 12u32, 1i32)?;
                    l57 = l56;
                    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l58 = s_i32_3;
                    ops::i32_store(vm, 0, l58, 0u32, ops::i32_add(l58, 16i32))?;
                    ops::i32_store(vm, 0, l58, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l58, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l58, 12u32, 1i32)?;
                    l59 = l58;
                    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l60 = s_i32_3;
                    ops::i32_store(vm, 0, l60, 0u32, ops::i32_add(l60, 16i32))?;
                    ops::i32_store(vm, 0, l60, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l60, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l60, 12u32, 1i32)?;
                    l61 = l60;
                    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l62 = s_i32_3;
                    ops::i32_store(vm, 0, l62, 0u32, ops::i32_add(l62, 16i32))?;
                    ops::i32_store(vm, 0, l62, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l62, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l62, 12u32, 1i32)?;
                    l63 = l62;
                    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l64 = s_i32_3;
                    ops::i32_store(vm, 0, l64, 0u32, ops::i32_add(l64, 16i32))?;
                    ops::i32_store(vm, 0, l64, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l64, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l64, 12u32, 1i32)?;
                    l65 = l64;
                    l66 = l17;
                    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l67 = s_i32_3;
                    ops::i32_store(vm, 0, l67, 0u32, ops::i32_add(l67, 16i32))?;
                    ops::i32_store(vm, 0, l67, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l67, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l67, 12u32, 1i32)?;
                    l68 = l67;
                    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l69 = s_i32_3;
                    ops::i32_store(vm, 0, l69, 0u32, ops::i32_add(l69, 16i32))?;
                    ops::i32_store(vm, 0, l69, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l69, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l69, 12u32, 1i32)?;
                    l70 = l69;
                    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 84i32, host)?;
                    l71 = s_i32_3;
                    ops::i32_store(vm, 0, l71, 0u32, l18)?;
                    ops::i32_store(vm, 0, l71, 4u32, l25)?;
                    ops::i32_store(vm, 0, l71, 8u32, l28)?;
                    ops::i32_store(vm, 0, l71, 12u32, l30)?;
                    ops::i32_store(vm, 0, l71, 16u32, l32)?;
                    ops::i32_store(vm, 0, l71, 20u32, l34)?;
                    ops::i32_store(vm, 0, l71, 24u32, l36)?;
                    ops::i32_store(vm, 0, l71, 28u32, l38)?;
                    ops::i32_store(vm, 0, l71, 32u32, l40)?;
                    ops::i32_store(vm, 0, l71, 36u32, l42)?;
                    ops::i32_store(vm, 0, l71, 40u32, l44)?;
                    ops::i32_store(vm, 0, l71, 44u32, l46)?;
                    ops::i32_store(vm, 0, l71, 48u32, l55)?;
                    ops::i32_store(vm, 0, l71, 52u32, l57)?;
                    vm.deduct_1(host)?;
                    ops::i32_store(vm, 0, l71, 56u32, l59)?;
                    ops::i32_store(vm, 0, l71, 60u32, l61)?;
                    ops::i32_store(vm, 0, l71, 64u32, l63)?;
                    ops::i32_store(vm, 0, l71, 68u32, l65)?;
                    ops::i32_store(vm, 0, l71, 72u32, l66)?;
                    ops::i32_store(vm, 0, l71, 76u32, l68)?;
                    ops::i32_store(vm, 0, l71, 80u32, l70)?;
                    let __t12 = l0;
                    let __t13 = l1;
                    let __t14 = l4;
                    let __t15 = l71;
                    return dispatch.tail_step_p_i32_i32_i64_i32_ret_i32(c_map, 9usize, __t12, __t13, __t14, __t15);
                }
            }
            return Err(WasmTrap::Unreachable);
        }
    }
    return Err(WasmTrap::Unreachable);
    }

    #[inline(never)]
    pub fn f_38bd094053a4(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_38bd094053a4_step(vm, dispatch, g_map, c_map, p0, p1, p2, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_4af9588fdd3a_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i64 = 0i64;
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
    let mut l55: i64 = 0i64;
    let mut l56: i32 = 0i32;
    let mut l57: i32 = 0i32;
    let mut l58: i32 = 0i32;
    let mut l59: i32 = 0i32;
    let mut l60: i32 = 0i32;
    let mut l61: i32 = 0i32;
    let mut l62: i32 = 0i32;
    let mut l63: i32 = 0i32;
    let mut l64: i64 = 0i64;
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
    let mut l76: i32 = 0i32;
    let mut l77: i64 = 0i64;
    let mut l78: i32 = 0i32;
    let mut l79: i32 = 0i32;
    let mut l80: i32 = 0i32;
    let mut l81: i64 = 0i64;
    let mut l82: i64 = 0i64;
    let mut l83: i32 = 0i32;
    let mut l84: i32 = 0i32;
    let mut l85: i64 = 0i64;
    let mut l86: i64 = 0i64;
    let mut l87: i32 = 0i32;
    let mut l88: i64 = 0i64;
    let mut l89: i64 = 0i64;
    let mut l90: i32 = 0i32;
    let mut l91: i32 = 0i32;
    let mut l92: i64 = 0i64;
    let mut l93: i64 = 0i64;
    let mut l94: i32 = 0i32;
    let mut l95: i64 = 0i64;
    let mut l96: i64 = 0i64;
    let mut l97: i32 = 0i32;
    let mut l98: i64 = 0i64;
    let mut l99: i64 = 0i64;
    let mut l100: i32 = 0i32;
    let mut l101: i32 = 0i32;
    let mut l102: i32 = 0i32;
    let mut l103: i32 = 0i32;
    let mut l104: i64 = 0i64;
    let mut l105: i64 = 0i64;
    let mut l106: i32 = 0i32;
    let mut l107: i64 = 0i64;
    let mut l108: i32 = 0i32;
    let mut l109: i64 = 0i64;
    let mut l110: i64 = 0i64;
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
    let mut l155: i32 = 0i32;
    let mut l156: i32 = 0i32;
    let mut l157: i32 = 0i32;
    let mut l158: i32 = 0i32;
    let mut l159: i32 = 0i32;
    let mut l160: i32 = 0i32;
    let mut l161: i64 = 0i64;
    let mut l162: i64 = 0i64;
    let mut l163: i32 = 0i32;
    let mut l164: i32 = 0i32;
    let mut l165: i32 = 0i32;
    let mut l166: i32 = 0i32;
    let mut l167: i32 = 0i32;
    let mut l168: i32 = 0i32;
    let mut l169: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = ops::i64_load(vm, 0, l1, 0u32)?;
    l2 = s_i64_0;
    s_i32_0 = dispatch.call_p_i32_i32_i64_ret_i32(vm, c_map, 1usize, l0, l1, l2, host)?;
    l3 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l3, 0u32)?;
    'blk_1: {
        if ops::i32_eq(s_i32_0, 1i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l3, 8u32)?;
            l4 = s_i32_0;
            l5 = 1i32;
            l6 = 0i32;
            l7 = 0i32;
            l8 = 0i32;
            l9 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l10 = s_i32_0;
            ops::i32_store(vm, 0, l10, 0u32, ops::i32_add(l10, 16i32))?;
            ops::i32_store(vm, 0, l10, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l10, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l10, 12u32, 1i32)?;
            l11 = l10;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l12 = s_i32_0;
            ops::i32_store8(vm, 0, l12, 0u32, l7)?;
            ops::i32_store8(vm, 0, l12, 1u32, l8)?;
            ops::i32_store8(vm, 0, l12, 2u32, l9)?;
            ops::i32_store(vm, 0, l12, 4u32, l11)?;
            l13 = l12;
            l14 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
            l15 = s_i32_0;
            ops::i32_store(vm, 0, l15, 0u32, l14)?;
            l16 = l15;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l17 = s_i32_0;
            ops::i32_store(vm, 0, l17, 0u32, ops::i32_add(l17, 16i32))?;
            ops::i32_store(vm, 0, l17, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l17, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l17, 12u32, 1i32)?;
            l18 = l17;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l19 = s_i32_0;
            ops::i32_store(vm, 0, l19, 0u32, ops::i32_add(l19, 16i32))?;
            ops::i32_store(vm, 0, l19, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l19, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l19, 12u32, 1i32)?;
            l20 = l19;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l21 = s_i32_0;
            ops::i32_store(vm, 0, l21, 0u32, ops::i32_add(l21, 16i32))?;
            ops::i32_store(vm, 0, l21, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l21, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l21, 12u32, 1i32)?;
            l22 = l21;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l23 = s_i32_0;
            ops::i32_store(vm, 0, l23, 0u32, ops::i32_add(l23, 16i32))?;
            ops::i32_store(vm, 0, l23, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l23, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l23, 12u32, 1i32)?;
            l24 = l23;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l25 = s_i32_0;
            ops::i32_store(vm, 0, l25, 0u32, ops::i32_add(l25, 16i32))?;
            ops::i32_store(vm, 0, l25, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l25, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l25, 12u32, 1i32)?;
            l26 = l25;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l27 = s_i32_0;
            ops::i32_store(vm, 0, l27, 0u32, ops::i32_add(l27, 16i32))?;
            ops::i32_store(vm, 0, l27, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l27, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l27, 12u32, 1i32)?;
            l28 = l27;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l29 = s_i32_0;
            ops::i32_store(vm, 0, l29, 0u32, ops::i32_add(l29, 16i32))?;
            ops::i32_store(vm, 0, l29, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l29, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l29, 12u32, 1i32)?;
            l30 = l29;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l31 = s_i32_0;
            ops::i32_store(vm, 0, l31, 0u32, ops::i32_add(l31, 16i32))?;
            ops::i32_store(vm, 0, l31, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l31, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l31, 12u32, 1i32)?;
            l32 = l31;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l33 = s_i32_0;
            ops::i32_store(vm, 0, l33, 0u32, ops::i32_add(l33, 16i32))?;
            ops::i32_store(vm, 0, l33, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l33, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l33, 12u32, 1i32)?;
            l34 = l33;
            l35 = 0i32;
            l36 = 0i32;
            l37 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l38 = s_i32_0;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l38, 0u32, ops::i32_add(l38, 16i32))?;
            ops::i32_store(vm, 0, l38, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l38, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l38, 12u32, 1i32)?;
            l39 = l38;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l40 = s_i32_0;
            ops::i32_store8(vm, 0, l40, 0u32, l37)?;
            ops::i32_store(vm, 0, l40, 4u32, l39)?;
            l41 = l40;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l42 = s_i32_0;
            ops::i32_store(vm, 0, l42, 0u32, l35)?;
            ops::i32_store8(vm, 0, l42, 4u32, l36)?;
            ops::i32_store(vm, 0, l42, 8u32, l41)?;
            l43 = l42;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l44 = s_i32_0;
            ops::i32_store(vm, 0, l44, 0u32, ops::i32_add(l44, 16i32))?;
            ops::i32_store(vm, 0, l44, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l44, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l44, 12u32, 1i32)?;
            l45 = l44;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l46 = s_i32_0;
            ops::i32_store(vm, 0, l46, 0u32, ops::i32_add(l46, 16i32))?;
            ops::i32_store(vm, 0, l46, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l46, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l46, 12u32, 1i32)?;
            l47 = l46;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l48 = s_i32_0;
            ops::i32_store(vm, 0, l48, 0u32, ops::i32_add(l48, 16i32))?;
            ops::i32_store(vm, 0, l48, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l48, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l48, 12u32, 1i32)?;
            l49 = l48;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l50 = s_i32_0;
            ops::i32_store(vm, 0, l50, 0u32, ops::i32_add(l50, 16i32))?;
            ops::i32_store(vm, 0, l50, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l50, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l50, 12u32, 1i32)?;
            l51 = l50;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l52 = s_i32_0;
            ops::i32_store(vm, 0, l52, 0u32, ops::i32_add(l52, 16i32))?;
            ops::i32_store(vm, 0, l52, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l52, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l52, 12u32, 1i32)?;
            l53 = l52;
            l54 = 0i64;
            l55 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l56 = s_i32_0;
            ops::i64_store(vm, 0, l56, 0u32, l54)?;
            ops::i64_store(vm, 0, l56, 8u32, l55)?;
            l57 = l56;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l58 = s_i32_0;
            ops::i32_store(vm, 0, l58, 0u32, ops::i32_add(l58, 16i32))?;
            ops::i32_store(vm, 0, l58, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l58, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l58, 12u32, 1i32)?;
            l59 = l58;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l60 = s_i32_0;
            ops::i32_store(vm, 0, l60, 0u32, ops::i32_add(l60, 16i32))?;
            ops::i32_store(vm, 0, l60, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l60, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l60, 12u32, 1i32)?;
            l61 = l60;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 84i32, host)?;
            l62 = s_i32_0;
            ops::i32_store(vm, 0, l62, 0u32, l6)?;
            ops::i32_store(vm, 0, l62, 4u32, l13)?;
            ops::i32_store(vm, 0, l62, 8u32, l16)?;
            ops::i32_store(vm, 0, l62, 12u32, l18)?;
            ops::i32_store(vm, 0, l62, 16u32, l20)?;
            ops::i32_store(vm, 0, l62, 20u32, l22)?;
            ops::i32_store(vm, 0, l62, 24u32, l24)?;
            ops::i32_store(vm, 0, l62, 28u32, l26)?;
            ops::i32_store(vm, 0, l62, 32u32, l28)?;
            ops::i32_store(vm, 0, l62, 36u32, l30)?;
            ops::i32_store(vm, 0, l62, 40u32, l32)?;
            ops::i32_store(vm, 0, l62, 44u32, l34)?;
            ops::i32_store(vm, 0, l62, 48u32, l43)?;
            ops::i32_store(vm, 0, l62, 52u32, l45)?;
            ops::i32_store(vm, 0, l62, 56u32, l47)?;
            ops::i32_store(vm, 0, l62, 60u32, l49)?;
            ops::i32_store(vm, 0, l62, 64u32, l51)?;
            ops::i32_store(vm, 0, l62, 68u32, l53)?;
            ops::i32_store(vm, 0, l62, 72u32, l57)?;
            ops::i32_store(vm, 0, l62, 76u32, l59)?;
            ops::i32_store(vm, 0, l62, 80u32, l61)?;
            l63 = l62;
            l64 = 0i64;
            vm.deduct_1(host)?;
            l65 = 0i32;
            l66 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l67 = s_i32_0;
            ops::i64_store(vm, 0, l67, 0u32, l64)?;
            ops::i32_store(vm, 0, l67, 8u32, l65)?;
            ops::i32_store(vm, 0, l67, 12u32, l66)?;
            l68 = l67;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l69 = s_i32_0;
            ops::i32_store(vm, 0, l69, 0u32, l63)?;
            ops::i32_store(vm, 0, l69, 4u32, l68)?;
            l70 = l69;
            l71 = l4;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l72 = s_i32_0;
            ops::i32_store(vm, 0, l72, 0u32, l5)?;
            ops::i32_store(vm, 0, l72, 4u32, l70)?;
            ops::i32_store(vm, 0, l72, 8u32, l71)?;
            l73 = l72;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l73));
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l3, 4u32)?;
            l74 = s_i32_0;
            s_i32_0 = l74;
        }
    }
    l75 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l75, 0u32)?;
    l76 = s_i32_0;
    s_i64_0 = ops::i64_load(vm, 0, l75, 8u32)?;
    l77 = s_i64_0;
    s_i32_1 = ops::i32_load(vm, 0, l76, 4u32)?;
    l78 = ops::i64_eq(ops::i64_sub(l77, l2), ops::i64_extend_i32_u(s_i32_1));
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, l77, host)?;
    l79 = s_i32_0;
    'blk_2: {
        if l78 != 0 {
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 17i32, host)?;
            l80 = s_i32_1;
            ops::i32_store(vm, 0, l80, 0u32, ops::i32_add(l80, 16i32))?;
            ops::i32_store(vm, 0, l80, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l80, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l80, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l80, 16u32, 98i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l76, l80, host)?;
            'blk_3: {
                if s_i32_0 != 0 {
                    l81 = 34i64;
                    l82 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l83 = s_i32_1;
                    ops::i64_store(vm, 0, l83, 0u32, l81)?;
                    ops::i64_store(vm, 0, l83, 8u32, l82)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l79, l83, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_4: {
        if s_i32_0 != 0 {
            let __t0 = l0;
            let __t1 = l1;
            let __t2 = l77;
            return dispatch.tail_step_p_i32_i32_i64_ret_i32(c_map, 6usize, __t0, __t1, __t2);
        } else {
        }
    }
    'blk_5: {
        if l78 != 0 {
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 19i32, host)?;
            l84 = s_i32_1;
            ops::i32_store(vm, 0, l84, 0u32, ops::i32_add(l84, 16i32))?;
            ops::i32_store(vm, 0, l84, 4u32, 3i32)?;
            ops::i32_store(vm, 0, l84, 8u32, 3i32)?;
            ops::i32_store(vm, 0, l84, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l84, 16u32, 100i32)?;
            ops::i32_store8(vm, 0, l84, 17u32, 99i32)?;
            ops::i32_store8(vm, 0, l84, 18u32, 115i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l76, l84, host)?;
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_6: {
        if s_i32_0 != 0 {
            l85 = 34i64;
            l86 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l87 = s_i32_1;
            ops::i64_store(vm, 0, l87, 0u32, l85)?;
            ops::i64_store(vm, 0, l87, 8u32, l86)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l79, l87, host)?;
            'blk_7: {
                if s_i32_0 != 0 {
                    let __t3 = l0;
                    let __t4 = l1;
                    let __t5 = l77;
                    let __t6 = 1i32;
                    return dispatch.tail_step_p_i32_i32_i64_i32_ret_i32(c_map, 7usize, __t3, __t4, __t5, __t6);
                } else {
                    l88 = 39i64;
                    l89 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l90 = s_i32_1;
                    ops::i64_store(vm, 0, l90, 0u32, l88)?;
                    ops::i64_store(vm, 0, l90, 8u32, l89)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l79, l90, host)?;
                    'blk_8: {
                        if s_i32_0 != 0 {
                            let __t7 = l0;
                            let __t8 = l1;
                            let __t9 = l77;
                            let __t10 = 1i32;
                            return dispatch.tail_step_p_i32_i32_i64_i32_ret_i32(c_map, 8usize, __t7, __t8, __t9, __t10);
                        } else {
                        }
                    }
                }
            }
        } else {
        }
    }
    'blk_9: {
        if l78 != 0 {
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 18i32, host)?;
            l91 = s_i32_1;
            ops::i32_store(vm, 0, l91, 0u32, ops::i32_add(l91, 16i32))?;
            ops::i32_store(vm, 0, l91, 4u32, 2i32)?;
            ops::i32_store(vm, 0, l91, 8u32, 2i32)?;
            ops::i32_store(vm, 0, l91, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l91, 16u32, 100i32)?;
            ops::i32_store8(vm, 0, l91, 17u32, 99i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l76, l91, host)?;
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_10: {
        if s_i32_0 != 0 {
            l92 = 34i64;
            l93 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l94 = s_i32_1;
            ops::i64_store(vm, 0, l94, 0u32, l92)?;
            ops::i64_store(vm, 0, l94, 8u32, l93)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l79, l94, host)?;
            'blk_11: {
                if s_i32_0 != 0 {
                    let __t11 = l0;
                    let __t12 = l1;
                    let __t13 = l77;
                    let __t14 = 1i32;
                    return dispatch.tail_step_p_i32_i32_i64_i32_ret_i32(c_map, 9usize, __t11, __t12, __t13, __t14);
                } else {
                    l95 = 39i64;
                    l96 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l97 = s_i32_1;
                    ops::i64_store(vm, 0, l97, 0u32, l95)?;
                    ops::i64_store(vm, 0, l97, 8u32, l96)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l79, l97, host)?;
                    'blk_12: {
                        if s_i32_0 != 0 {
                            let __t15 = l0;
                            let __t16 = l1;
                            let __t17 = l77;
                            let __t18 = 0i32;
                            return dispatch.tail_step_p_i32_i32_i64_i32_ret_i32(c_map, 9usize, __t15, __t16, __t17, __t18);
                        } else {
                            l98 = 58i64;
                            l99 = 0i64;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l100 = s_i32_1;
                            vm.deduct_1(host)?;
                            ops::i64_store(vm, 0, l100, 0u32, l98)?;
                            ops::i64_store(vm, 0, l100, 8u32, l99)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l79, l100, host)?;
                            'blk_13: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 10usize, l0, ops::i64_add(l77, 1i64), host)?;
                                    l101 = s_i32_0;
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l101, 0u32)?;
                                    'blk_14: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = ops::i32_load(vm, 0, l101, 4u32)?;
                                            l102 = s_i32_0;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l102, host)?;
                                            'blk_15: {
                                                if s_i32_0 != 0 {
                                                    s_i32_0 = 1i32;
                                                } else {
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, l102, host)?;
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
                            'blk_16: {
                                if s_i32_0 != 0 {
                                    let __t19 = l0;
                                    let __t20 = l1;
                                    let __t21 = ops::i64_add(l77, 1i64);
                                    return dispatch.tail_step_p_i32_i32_i64_ret_i32(c_map, 13usize, __t19, __t20, __t21);
                                } else {
                                }
                            }
                        }
                    }
                }
            }
        } else {
        }
    }
    'blk_17: {
        if l78 != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, l76, host)?;
        } else {
            s_i32_0 = 0i32;
        }
    }
    vm.deduct_1(host)?;
    l103 = s_i32_0;
    'blk_18: {
        if ops::i32_ne(l103, 0i32) != 0 {
            l104 = 58i64;
            l105 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l106 = s_i32_1;
            ops::i64_store(vm, 0, l106, 0u32, l104)?;
            ops::i64_store(vm, 0, l106, 8u32, l105)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l79, l106, host)?;
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_19: {
        if s_i32_0 != 0 {
            l107 = ops::i64_add(l77, 1i64);
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, l107, host)?;
            l108 = s_i32_0;
            l109 = 45i64;
            l110 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l111 = s_i32_1;
            ops::i64_store(vm, 0, l111, 0u32, l109)?;
            ops::i64_store(vm, 0, l111, 8u32, l110)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l108, l111, host)?;
            'blk_20: {
                if s_i32_0 != 0 {
                    let __t22 = l0;
                    let __t23 = l1;
                    let __t24 = ops::i64_add(l107, 1i64);
                    let __t25 = 1i32;
                    let __t26 = l103;
                    return dispatch.tail_step_p_i32_i32_i64_i32_i32_ret_i32(c_map, 15usize, __t22, __t23, __t24, __t25, __t26);
                } else {
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 10usize, l0, l107, host)?;
                    l112 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l112, 0u32)?;
                    'blk_21: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l112, 4u32)?;
                            l113 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, l113, host)?;
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    'blk_22: {
                        if s_i32_0 != 0 {
                            let __t27 = l0;
                            let __t28 = l1;
                            let __t29 = l107;
                            let __t30 = 0i32;
                            let __t31 = l103;
                            return dispatch.tail_step_p_i32_i32_i64_i32_i32_ret_i32(c_map, 15usize, __t27, __t28, __t29, __t30, __t31);
                        } else {
                        }
                    }
                }
            }
        } else {
        }
    }
    l114 = 4i32;
    l115 = 0i32;
    l116 = 0i32;
    l117 = 0i32;
    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l118 = s_i32_3;
    ops::i32_store(vm, 0, l118, 0u32, ops::i32_add(l118, 16i32))?;
    ops::i32_store(vm, 0, l118, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l118, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l118, 12u32, 1i32)?;
    l119 = l118;
    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
    l120 = s_i32_3;
    ops::i32_store8(vm, 0, l120, 0u32, l115)?;
    ops::i32_store8(vm, 0, l120, 1u32, l116)?;
    ops::i32_store8(vm, 0, l120, 2u32, l117)?;
    ops::i32_store(vm, 0, l120, 4u32, l119)?;
    l121 = l120;
    l122 = 0i32;
    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
    l123 = s_i32_3;
    ops::i32_store(vm, 0, l123, 0u32, l122)?;
    l124 = l123;
    l125 = l76;
    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l126 = s_i32_3;
    ops::i32_store(vm, 0, l126, 0u32, ops::i32_add(l126, 16i32))?;
    ops::i32_store(vm, 0, l126, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l126, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l126, 12u32, 1i32)?;
    l127 = l126;
    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l128 = s_i32_3;
    ops::i32_store(vm, 0, l128, 0u32, ops::i32_add(l128, 16i32))?;
    ops::i32_store(vm, 0, l128, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l128, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l128, 12u32, 1i32)?;
    l129 = l128;
    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l130 = s_i32_3;
    ops::i32_store(vm, 0, l130, 0u32, ops::i32_add(l130, 16i32))?;
    ops::i32_store(vm, 0, l130, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l130, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l130, 12u32, 1i32)?;
    l131 = l130;
    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l132 = s_i32_3;
    ops::i32_store(vm, 0, l132, 0u32, ops::i32_add(l132, 16i32))?;
    ops::i32_store(vm, 0, l132, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l132, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l132, 12u32, 1i32)?;
    l133 = l132;
    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l134 = s_i32_3;
    ops::i32_store(vm, 0, l134, 0u32, ops::i32_add(l134, 16i32))?;
    ops::i32_store(vm, 0, l134, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l134, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l134, 12u32, 1i32)?;
    l135 = l134;
    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l136 = s_i32_3;
    ops::i32_store(vm, 0, l136, 0u32, ops::i32_add(l136, 16i32))?;
    ops::i32_store(vm, 0, l136, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l136, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l136, 12u32, 1i32)?;
    l137 = l136;
    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l138 = s_i32_3;
    ops::i32_store(vm, 0, l138, 0u32, ops::i32_add(l138, 16i32))?;
    ops::i32_store(vm, 0, l138, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l138, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l138, 12u32, 1i32)?;
    vm.deduct_1(host)?;
    l139 = l138;
    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l140 = s_i32_3;
    ops::i32_store(vm, 0, l140, 0u32, ops::i32_add(l140, 16i32))?;
    ops::i32_store(vm, 0, l140, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l140, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l140, 12u32, 1i32)?;
    l141 = l140;
    l142 = 0i32;
    l143 = 0i32;
    l144 = 0i32;
    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l145 = s_i32_3;
    ops::i32_store(vm, 0, l145, 0u32, ops::i32_add(l145, 16i32))?;
    ops::i32_store(vm, 0, l145, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l145, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l145, 12u32, 1i32)?;
    l146 = l145;
    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
    l147 = s_i32_3;
    ops::i32_store8(vm, 0, l147, 0u32, l144)?;
    ops::i32_store(vm, 0, l147, 4u32, l146)?;
    l148 = l147;
    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
    l149 = s_i32_3;
    ops::i32_store(vm, 0, l149, 0u32, l142)?;
    ops::i32_store8(vm, 0, l149, 4u32, l143)?;
    ops::i32_store(vm, 0, l149, 8u32, l148)?;
    l150 = l149;
    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l151 = s_i32_3;
    ops::i32_store(vm, 0, l151, 0u32, ops::i32_add(l151, 16i32))?;
    ops::i32_store(vm, 0, l151, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l151, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l151, 12u32, 1i32)?;
    l152 = l151;
    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l153 = s_i32_3;
    ops::i32_store(vm, 0, l153, 0u32, ops::i32_add(l153, 16i32))?;
    ops::i32_store(vm, 0, l153, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l153, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l153, 12u32, 1i32)?;
    l154 = l153;
    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l155 = s_i32_3;
    ops::i32_store(vm, 0, l155, 0u32, ops::i32_add(l155, 16i32))?;
    ops::i32_store(vm, 0, l155, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l155, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l155, 12u32, 1i32)?;
    l156 = l155;
    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l157 = s_i32_3;
    ops::i32_store(vm, 0, l157, 0u32, ops::i32_add(l157, 16i32))?;
    ops::i32_store(vm, 0, l157, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l157, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l157, 12u32, 1i32)?;
    l158 = l157;
    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l159 = s_i32_3;
    ops::i32_store(vm, 0, l159, 0u32, ops::i32_add(l159, 16i32))?;
    ops::i32_store(vm, 0, l159, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l159, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l159, 12u32, 1i32)?;
    l160 = l159;
    l161 = 0i64;
    l162 = 0i64;
    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l163 = s_i32_3;
    ops::i64_store(vm, 0, l163, 0u32, l161)?;
    ops::i64_store(vm, 0, l163, 8u32, l162)?;
    l164 = l163;
    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l165 = s_i32_3;
    ops::i32_store(vm, 0, l165, 0u32, ops::i32_add(l165, 16i32))?;
    ops::i32_store(vm, 0, l165, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l165, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l165, 12u32, 1i32)?;
    l166 = l165;
    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l167 = s_i32_3;
    ops::i32_store(vm, 0, l167, 0u32, ops::i32_add(l167, 16i32))?;
    ops::i32_store(vm, 0, l167, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l167, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l167, 12u32, 1i32)?;
    l168 = l167;
    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 84i32, host)?;
    l169 = s_i32_3;
    ops::i32_store(vm, 0, l169, 0u32, l114)?;
    ops::i32_store(vm, 0, l169, 4u32, l121)?;
    ops::i32_store(vm, 0, l169, 8u32, l124)?;
    ops::i32_store(vm, 0, l169, 12u32, l125)?;
    ops::i32_store(vm, 0, l169, 16u32, l127)?;
    ops::i32_store(vm, 0, l169, 20u32, l129)?;
    ops::i32_store(vm, 0, l169, 24u32, l131)?;
    ops::i32_store(vm, 0, l169, 28u32, l133)?;
    ops::i32_store(vm, 0, l169, 32u32, l135)?;
    ops::i32_store(vm, 0, l169, 36u32, l137)?;
    ops::i32_store(vm, 0, l169, 40u32, l139)?;
    vm.deduct_1(host)?;
    ops::i32_store(vm, 0, l169, 44u32, l141)?;
    ops::i32_store(vm, 0, l169, 48u32, l150)?;
    ops::i32_store(vm, 0, l169, 52u32, l152)?;
    ops::i32_store(vm, 0, l169, 56u32, l154)?;
    ops::i32_store(vm, 0, l169, 60u32, l156)?;
    ops::i32_store(vm, 0, l169, 64u32, l158)?;
    ops::i32_store(vm, 0, l169, 68u32, l160)?;
    ops::i32_store(vm, 0, l169, 72u32, l164)?;
    ops::i32_store(vm, 0, l169, 76u32, l166)?;
    ops::i32_store(vm, 0, l169, 80u32, l168)?;
    let __t32 = l0;
    let __t33 = l1;
    let __t34 = l77;
    let __t35 = l169;
    return dispatch.tail_step_p_i32_i32_i64_i32_ret_i32(c_map, 16usize, __t32, __t33, __t34, __t35);
    }

    #[inline(never)]
    pub fn f_4af9588fdd3a(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_4af9588fdd3a_step(vm, dispatch, g_map, c_map, p0, p1, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_ea7e14734ac0_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = p3;
    let mut l4: i32 = p4;
    let mut l5: i64 = 0i64;
    let mut l6: i64 = 0i64;
    let mut l7: i64 = 0i64;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut l10: i64 = 0i64;
    let mut l11: i64 = 0i64;
    let mut l12: i32 = 0i32;
    let mut l13: i64 = 0i64;
    let mut l14: i64 = 0i64;
    let mut l15: i32 = 0i32;
    let mut l16: i32 = 0i32;
    let mut l17: i32 = 0i32;
    let mut l18: i32 = 0i32;
    let mut l19: i32 = 0i32;
    let mut l20: i32 = 0i32;
    let mut l21: i64 = 0i64;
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
    let mut l32: i32 = 0i32;
    let mut l33: i64 = 0i64;
    let mut l34: i64 = 0i64;
    let mut l35: i32 = 0i32;
    let mut l36: i32 = 0i32;
    let mut l37: i32 = 0i32;
    let mut l38: i32 = 0i32;
    let mut l39: i32 = 0i32;
    let mut l40: i32 = 0i32;
    let mut l41: i64 = 0i64;
    let mut l42: i64 = 0i64;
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
    let mut l53: i64 = 0i64;
    let mut l54: i64 = 0i64;
    let mut l55: i32 = 0i32;
    let mut l56: i64 = 0i64;
    let mut l57: i64 = 0i64;
    let mut l58: i32 = 0i32;
    let mut l59: i32 = 0i32;
    let mut l60: i32 = 0i32;
    let mut l61: i64 = 0i64;
    let mut l62: i64 = 0i64;
    let mut l63: i32 = 0i32;
    let mut l64: i64 = 0i64;
    let mut l65: i64 = 0i64;
    let mut l66: i32 = 0i32;
    let mut l67: i64 = 0i64;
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
    let mut l123: i64 = 0i64;
    let mut l124: i64 = 0i64;
    let mut l125: i32 = 0i32;
    let mut l126: i32 = 0i32;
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
    let mut l189: i32 = 0i32;
    let mut l190: i32 = 0i32;
    let mut l191: i32 = 0i32;
    let mut l192: i64 = 0i64;
    let mut l193: i64 = 0i64;
    let mut l194: i32 = 0i32;
    let mut l195: i32 = 0i32;
    let mut l196: i32 = 0i32;
    let mut l197: i32 = 0i32;
    let mut l198: i32 = 0i32;
    let mut l199: i32 = 0i32;
    let mut l200: i32 = 0i32;
    let mut l201: i64 = 0i64;
    let mut l202: i64 = 0i64;
    let mut l203: i32 = 0i32;
    let mut l204: i64 = 0i64;
    let mut l205: i64 = 0i64;
    let mut l206: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_2: i64 = 0i64;
    let mut s_i32_3: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = ops::i64_load(vm, 0, l1, 0u32)?;
    l5 = s_i64_0;
    l6 = ops::i64_add(l5, 1i64);
    l7 = ops::i64_add(l5, 2i64);
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, l5, host)?;
    l8 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, l6, host)?;
    l9 = s_i32_0;
    l10 = 47i64;
    l11 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l12 = s_i32_1;
    ops::i64_store(vm, 0, l12, 0u32, l10)?;
    ops::i64_store(vm, 0, l12, 8u32, l11)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l8, l12, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            let __t0 = l0;
            let __t1 = l1;
            let __t2 = l2;
            let __t3 = l3;
            let __t4 = l4;
            return dispatch.tail_step_p_i32_i32_i32_i32_i32_ret_i32(c_map, 4usize, __t0, __t1, __t2, __t3, __t4);
        } else {
        }
    }
    l13 = 35i64;
    l14 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l15 = s_i32_1;
    ops::i64_store(vm, 0, l15, 0u32, l13)?;
    ops::i64_store(vm, 0, l15, 8u32, l14)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l8, l15, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            l16 = 0i32;
            s_i32_0 = dispatch.call_p_i32_i32_i64_i32_i32_ret_i32(vm, c_map, 5usize, l0, l1, l6, ops::i32_eqz(l3), 0i32, host)?;
            l17 = s_i32_0;
            l18 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
            l19 = s_i32_0;
            ops::i32_store(vm, 0, l19, 0u32, l18)?;
            l20 = l19;
            l21 = 0i64;
            l22 = 0i64;
            l23 = 0i32;
            l24 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
            l25 = s_i32_0;
            ops::i64_store(vm, 0, l25, 0u32, l21)?;
            ops::i64_store(vm, 0, l25, 8u32, l22)?;
            ops::i32_store(vm, 0, l25, 16u32, l23)?;
            ops::i32_store(vm, 0, l25, 20u32, l24)?;
            l26 = l25;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l27 = s_i32_0;
            ops::i32_store(vm, 0, l27, 0u32, ops::i32_add(l27, 16i32))?;
            ops::i32_store(vm, 0, l27, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l27, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l27, 12u32, 1i32)?;
            l28 = l27;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l29 = s_i32_0;
            ops::i32_store(vm, 0, l29, 0u32, l20)?;
            ops::i32_store(vm, 0, l29, 4u32, l26)?;
            ops::i32_store(vm, 0, l29, 8u32, l28)?;
            l30 = l29;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l31 = s_i32_0;
            ops::i32_store(vm, 0, l31, 0u32, l16)?;
            ops::i32_store(vm, 0, l31, 4u32, l17)?;
            ops::i32_store(vm, 0, l31, 8u32, l30)?;
            l32 = l31;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l32));
        } else {
        }
    }
    l33 = 58i64;
    l34 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l35 = s_i32_1;
    ops::i64_store(vm, 0, l35, 0u32, l33)?;
    ops::i64_store(vm, 0, l35, 8u32, l34)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l8, l35, host)?;
    'blk_3: {
        if s_i32_0 != 0 {
            'blk_4: {
                if l3 != 0 {
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l0, l6, host)?;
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
            l36 = 0i32;
            s_i32_0 = dispatch.call_p_i32_i32_i64_i32_i32_ret_i32(vm, c_map, 5usize, l0, l1, l6, 0i32, 0i32, host)?;
            l37 = s_i32_0;
            l38 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
            l39 = s_i32_0;
            ops::i32_store(vm, 0, l39, 0u32, l38)?;
            l40 = l39;
            l41 = 0i64;
            l42 = 0i64;
            l43 = 0i32;
            l44 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
            l45 = s_i32_0;
            ops::i64_store(vm, 0, l45, 0u32, l41)?;
            ops::i64_store(vm, 0, l45, 8u32, l42)?;
            ops::i32_store(vm, 0, l45, 16u32, l43)?;
            ops::i32_store(vm, 0, l45, 20u32, l44)?;
            l46 = l45;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l47 = s_i32_0;
            ops::i32_store(vm, 0, l47, 0u32, ops::i32_add(l47, 16i32))?;
            ops::i32_store(vm, 0, l47, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l47, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l47, 12u32, 1i32)?;
            l48 = l47;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l49 = s_i32_0;
            ops::i32_store(vm, 0, l49, 0u32, l40)?;
            ops::i32_store(vm, 0, l49, 4u32, l46)?;
            ops::i32_store(vm, 0, l49, 8u32, l48)?;
            l50 = l49;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            vm.deduct_1(host)?;
            l51 = s_i32_0;
            ops::i32_store(vm, 0, l51, 0u32, l36)?;
            ops::i32_store(vm, 0, l51, 4u32, l37)?;
            ops::i32_store(vm, 0, l51, 8u32, l50)?;
            l52 = l51;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l52));
        } else {
        }
    }
    l53 = 64i64;
    l54 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l55 = s_i32_1;
    ops::i64_store(vm, 0, l55, 0u32, l53)?;
    ops::i64_store(vm, 0, l55, 8u32, l54)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l8, l55, host)?;
    'blk_6: {
        if s_i32_0 != 0 {
            l56 = 62i64;
            l57 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l58 = s_i32_1;
            ops::i64_store(vm, 0, l58, 0u32, l56)?;
            ops::i64_store(vm, 0, l58, 8u32, l57)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l9, l58, host)?;
            'blk_7: {
                if s_i32_0 != 0 {
                    let __t5 = l0;
                    let __t6 = l1;
                    let __t7 = l7;
                    let __t8 = 1i32;
                    return dispatch.tail_step_p_i32_i32_i64_i32_ret_i32(c_map, 7usize, __t5, __t6, __t7, __t8);
                } else {
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 8usize, l0, l6, host)?;
                    l59 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l59, 0u32)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 25i32, host)?;
                    l60 = s_i32_1;
                    ops::i32_store(vm, 0, l60, 0u32, ops::i32_add(l60, 16i32))?;
                    ops::i32_store(vm, 0, l60, 4u32, 9i32)?;
                    ops::i32_store(vm, 0, l60, 8u32, 9i32)?;
                    ops::i32_store(vm, 0, l60, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l60, 16u32, 7022359186343415109i64)?;
                    ops::i32_store8(vm, 0, l60, 24u32, 120i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, s_i32_0, l60, host)?;
                    'blk_8: {
                        if s_i32_0 != 0 {
                            let __t9 = l0;
                            let __t10 = l1;
                            return dispatch.tail_step_p_i32_i32_ret_i32(c_map, 10usize, __t9, __t10);
                        } else {
                            let __t11 = l0;
                            let __t12 = l1;
                            return dispatch.tail_step_p_i32_i32_ret_i32(c_map, 11usize, __t11, __t12);
                        }
                    }
                    return Err(WasmTrap::Unreachable);
                }
            }
            return Err(WasmTrap::Unreachable);
        } else {
        }
    }
    l61 = 63i64;
    l62 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l63 = s_i32_1;
    vm.deduct_1(host)?;
    ops::i64_store(vm, 0, l63, 0u32, l61)?;
    ops::i64_store(vm, 0, l63, 8u32, l62)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l8, l63, host)?;
    'blk_9: {
        if s_i32_0 != 0 {
            l64 = 62i64;
            l65 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l66 = s_i32_1;
            ops::i64_store(vm, 0, l66, 0u32, l64)?;
            ops::i64_store(vm, 0, l66, 8u32, l65)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l9, l66, host)?;
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_10: {
        if s_i32_0 != 0 {
            let __t13 = l0;
            let __t14 = l1;
            let __t15 = l7;
            let __t16 = 0i32;
            return dispatch.tail_step_p_i32_i32_i64_i32_ret_i32(c_map, 7usize, __t13, __t14, __t15, __t16);
        } else {
        }
    }
    l67 = 36i64;
    l68 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l69 = s_i32_1;
    ops::i64_store(vm, 0, l69, 0u32, l67)?;
    ops::i64_store(vm, 0, l69, 8u32, l68)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l8, l69, host)?;
    'blk_11: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 12usize, l0, l6, host)?;
            'blk_12: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l70 = 12i32;
                    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                    l71 = s_i32_3;
                    ops::i32_store(vm, 0, l71, 0u32, l70)?;
                    let __t17 = l0;
                    let __t18 = l1;
                    let __t19 = l6;
                    let __t20 = l71;
                    return dispatch.tail_step_p_i32_i32_i64_i32_ret_i32(c_map, 13usize, __t17, __t18, __t19, __t20);
                } else {
                    s_i32_0 = dispatch.call_p_i32_i32_i64_ret_i32(vm, c_map, 14usize, l0, l1, l6, host)?;
                    l72 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l72, 0u32)?;
                    'blk_13: {
                        if ops::i32_eq(s_i32_0, 1i32) != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l72, 8u32)?;
                            l73 = s_i32_0;
                            l74 = 1i32;
                            l75 = 0i32;
                            l76 = 0i32;
                            l77 = 0i32;
                            l78 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l79 = s_i32_0;
                            ops::i32_store(vm, 0, l79, 0u32, ops::i32_add(l79, 16i32))?;
                            ops::i32_store(vm, 0, l79, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l79, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l79, 12u32, 1i32)?;
                            l80 = l79;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                            l81 = s_i32_0;
                            ops::i32_store8(vm, 0, l81, 0u32, l76)?;
                            ops::i32_store8(vm, 0, l81, 1u32, l77)?;
                            ops::i32_store8(vm, 0, l81, 2u32, l78)?;
                            ops::i32_store(vm, 0, l81, 4u32, l80)?;
                            l82 = l81;
                            l83 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                            l84 = s_i32_0;
                            ops::i32_store(vm, 0, l84, 0u32, l83)?;
                            l85 = l84;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l86 = s_i32_0;
                            ops::i32_store(vm, 0, l86, 0u32, ops::i32_add(l86, 16i32))?;
                            ops::i32_store(vm, 0, l86, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l86, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l86, 12u32, 1i32)?;
                            l87 = l86;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l88 = s_i32_0;
                            ops::i32_store(vm, 0, l88, 0u32, ops::i32_add(l88, 16i32))?;
                            ops::i32_store(vm, 0, l88, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l88, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l88, 12u32, 1i32)?;
                            l89 = l88;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l90 = s_i32_0;
                            ops::i32_store(vm, 0, l90, 0u32, ops::i32_add(l90, 16i32))?;
                            ops::i32_store(vm, 0, l90, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l90, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l90, 12u32, 1i32)?;
                            l91 = l90;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l92 = s_i32_0;
                            ops::i32_store(vm, 0, l92, 0u32, ops::i32_add(l92, 16i32))?;
                            ops::i32_store(vm, 0, l92, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l92, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l92, 12u32, 1i32)?;
                            l93 = l92;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l94 = s_i32_0;
                            ops::i32_store(vm, 0, l94, 0u32, ops::i32_add(l94, 16i32))?;
                            ops::i32_store(vm, 0, l94, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l94, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l94, 12u32, 1i32)?;
                            l95 = l94;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l96 = s_i32_0;
                            ops::i32_store(vm, 0, l96, 0u32, ops::i32_add(l96, 16i32))?;
                            ops::i32_store(vm, 0, l96, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l96, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l96, 12u32, 1i32)?;
                            l97 = l96;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l98 = s_i32_0;
                            ops::i32_store(vm, 0, l98, 0u32, ops::i32_add(l98, 16i32))?;
                            ops::i32_store(vm, 0, l98, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l98, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l98, 12u32, 1i32)?;
                            l99 = l98;
                            vm.deduct_1(host)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l100 = s_i32_0;
                            ops::i32_store(vm, 0, l100, 0u32, ops::i32_add(l100, 16i32))?;
                            ops::i32_store(vm, 0, l100, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l100, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l100, 12u32, 1i32)?;
                            l101 = l100;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l102 = s_i32_0;
                            ops::i32_store(vm, 0, l102, 0u32, ops::i32_add(l102, 16i32))?;
                            ops::i32_store(vm, 0, l102, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l102, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l102, 12u32, 1i32)?;
                            l103 = l102;
                            l104 = 0i32;
                            l105 = 0i32;
                            l106 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l107 = s_i32_0;
                            ops::i32_store(vm, 0, l107, 0u32, ops::i32_add(l107, 16i32))?;
                            ops::i32_store(vm, 0, l107, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l107, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l107, 12u32, 1i32)?;
                            l108 = l107;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                            l109 = s_i32_0;
                            ops::i32_store8(vm, 0, l109, 0u32, l106)?;
                            ops::i32_store(vm, 0, l109, 4u32, l108)?;
                            l110 = l109;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                            l111 = s_i32_0;
                            ops::i32_store(vm, 0, l111, 0u32, l104)?;
                            ops::i32_store8(vm, 0, l111, 4u32, l105)?;
                            ops::i32_store(vm, 0, l111, 8u32, l110)?;
                            l112 = l111;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l113 = s_i32_0;
                            ops::i32_store(vm, 0, l113, 0u32, ops::i32_add(l113, 16i32))?;
                            ops::i32_store(vm, 0, l113, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l113, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l113, 12u32, 1i32)?;
                            l114 = l113;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l115 = s_i32_0;
                            ops::i32_store(vm, 0, l115, 0u32, ops::i32_add(l115, 16i32))?;
                            ops::i32_store(vm, 0, l115, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l115, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l115, 12u32, 1i32)?;
                            l116 = l115;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l117 = s_i32_0;
                            ops::i32_store(vm, 0, l117, 0u32, ops::i32_add(l117, 16i32))?;
                            ops::i32_store(vm, 0, l117, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l117, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l117, 12u32, 1i32)?;
                            l118 = l117;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l119 = s_i32_0;
                            ops::i32_store(vm, 0, l119, 0u32, ops::i32_add(l119, 16i32))?;
                            ops::i32_store(vm, 0, l119, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l119, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l119, 12u32, 1i32)?;
                            l120 = l119;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l121 = s_i32_0;
                            ops::i32_store(vm, 0, l121, 0u32, ops::i32_add(l121, 16i32))?;
                            ops::i32_store(vm, 0, l121, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l121, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l121, 12u32, 1i32)?;
                            l122 = l121;
                            l123 = 0i64;
                            l124 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l125 = s_i32_0;
                            ops::i64_store(vm, 0, l125, 0u32, l123)?;
                            ops::i64_store(vm, 0, l125, 8u32, l124)?;
                            l126 = l125;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l127 = s_i32_0;
                            ops::i32_store(vm, 0, l127, 0u32, ops::i32_add(l127, 16i32))?;
                            ops::i32_store(vm, 0, l127, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l127, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l127, 12u32, 1i32)?;
                            l128 = l127;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l129 = s_i32_0;
                            ops::i32_store(vm, 0, l129, 0u32, ops::i32_add(l129, 16i32))?;
                            ops::i32_store(vm, 0, l129, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l129, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l129, 12u32, 1i32)?;
                            l130 = l129;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 84i32, host)?;
                            l131 = s_i32_0;
                            ops::i32_store(vm, 0, l131, 0u32, l75)?;
                            ops::i32_store(vm, 0, l131, 4u32, l82)?;
                            ops::i32_store(vm, 0, l131, 8u32, l85)?;
                            ops::i32_store(vm, 0, l131, 12u32, l87)?;
                            ops::i32_store(vm, 0, l131, 16u32, l89)?;
                            ops::i32_store(vm, 0, l131, 20u32, l91)?;
                            vm.deduct_1(host)?;
                            ops::i32_store(vm, 0, l131, 24u32, l93)?;
                            ops::i32_store(vm, 0, l131, 28u32, l95)?;
                            ops::i32_store(vm, 0, l131, 32u32, l97)?;
                            ops::i32_store(vm, 0, l131, 36u32, l99)?;
                            ops::i32_store(vm, 0, l131, 40u32, l101)?;
                            ops::i32_store(vm, 0, l131, 44u32, l103)?;
                            ops::i32_store(vm, 0, l131, 48u32, l112)?;
                            ops::i32_store(vm, 0, l131, 52u32, l114)?;
                            ops::i32_store(vm, 0, l131, 56u32, l116)?;
                            ops::i32_store(vm, 0, l131, 60u32, l118)?;
                            ops::i32_store(vm, 0, l131, 64u32, l120)?;
                            ops::i32_store(vm, 0, l131, 68u32, l122)?;
                            ops::i32_store(vm, 0, l131, 72u32, l126)?;
                            ops::i32_store(vm, 0, l131, 76u32, l128)?;
                            ops::i32_store(vm, 0, l131, 80u32, l130)?;
                            l132 = l131;
                            l133 = 0i64;
                            l134 = 0i32;
                            l135 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l136 = s_i32_0;
                            ops::i64_store(vm, 0, l136, 0u32, l133)?;
                            ops::i32_store(vm, 0, l136, 8u32, l134)?;
                            ops::i32_store(vm, 0, l136, 12u32, l135)?;
                            l137 = l136;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                            l138 = s_i32_0;
                            ops::i32_store(vm, 0, l138, 0u32, l132)?;
                            ops::i32_store(vm, 0, l138, 4u32, l137)?;
                            l139 = l138;
                            l140 = l73;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                            l141 = s_i32_0;
                            ops::i32_store(vm, 0, l141, 0u32, l74)?;
                            ops::i32_store(vm, 0, l141, 4u32, l139)?;
                            ops::i32_store(vm, 0, l141, 8u32, l140)?;
                            l142 = l141;
                            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l142));
                        } else {
                            s_i32_0 = ops::i32_load(vm, 0, l72, 4u32)?;
                            l143 = s_i32_0;
                            s_i32_0 = l143;
                        }
                    }
                    l144 = s_i32_0;
                    s_i64_2 = ops::i64_load(vm, 0, l144, 8u32)?;
                    l145 = 5i32;
                    l146 = 0i32;
                    l147 = 0i32;
                    l148 = 0i32;
                    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l149 = s_i32_3;
                    ops::i32_store(vm, 0, l149, 0u32, ops::i32_add(l149, 16i32))?;
                    ops::i32_store(vm, 0, l149, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l149, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l149, 12u32, 1i32)?;
                    l150 = l149;
                    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                    l151 = s_i32_3;
                    ops::i32_store8(vm, 0, l151, 0u32, l146)?;
                    ops::i32_store8(vm, 0, l151, 1u32, l147)?;
                    ops::i32_store8(vm, 0, l151, 2u32, l148)?;
                    ops::i32_store(vm, 0, l151, 4u32, l150)?;
                    l152 = l151;
                    l153 = 0i32;
                    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                    l154 = s_i32_3;
                    ops::i32_store(vm, 0, l154, 0u32, l153)?;
                    l155 = l154;
                    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l156 = s_i32_3;
                    ops::i32_store(vm, 0, l156, 0u32, ops::i32_add(l156, 16i32))?;
                    ops::i32_store(vm, 0, l156, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l156, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l156, 12u32, 1i32)?;
                    l157 = l156;
                    s_i32_3 = ops::i32_load(vm, 0, l144, 0u32)?;
                    l158 = s_i32_3;
                    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l159 = s_i32_3;
                    ops::i32_store(vm, 0, l159, 0u32, ops::i32_add(l159, 16i32))?;
                    ops::i32_store(vm, 0, l159, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l159, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l159, 12u32, 1i32)?;
                    l160 = l159;
                    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l161 = s_i32_3;
                    ops::i32_store(vm, 0, l161, 0u32, ops::i32_add(l161, 16i32))?;
                    ops::i32_store(vm, 0, l161, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l161, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l161, 12u32, 1i32)?;
                    l162 = l161;
                    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l163 = s_i32_3;
                    ops::i32_store(vm, 0, l163, 0u32, ops::i32_add(l163, 16i32))?;
                    ops::i32_store(vm, 0, l163, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l163, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l163, 12u32, 1i32)?;
                    l164 = l163;
                    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l165 = s_i32_3;
                    ops::i32_store(vm, 0, l165, 0u32, ops::i32_add(l165, 16i32))?;
                    ops::i32_store(vm, 0, l165, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l165, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l165, 12u32, 1i32)?;
                    l166 = l165;
                    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l167 = s_i32_3;
                    vm.deduct_1(host)?;
                    ops::i32_store(vm, 0, l167, 0u32, ops::i32_add(l167, 16i32))?;
                    ops::i32_store(vm, 0, l167, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l167, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l167, 12u32, 1i32)?;
                    l168 = l167;
                    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l169 = s_i32_3;
                    ops::i32_store(vm, 0, l169, 0u32, ops::i32_add(l169, 16i32))?;
                    ops::i32_store(vm, 0, l169, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l169, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l169, 12u32, 1i32)?;
                    l170 = l169;
                    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l171 = s_i32_3;
                    ops::i32_store(vm, 0, l171, 0u32, ops::i32_add(l171, 16i32))?;
                    ops::i32_store(vm, 0, l171, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l171, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l171, 12u32, 1i32)?;
                    l172 = l171;
                    l173 = 0i32;
                    l174 = 0i32;
                    l175 = 0i32;
                    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l176 = s_i32_3;
                    ops::i32_store(vm, 0, l176, 0u32, ops::i32_add(l176, 16i32))?;
                    ops::i32_store(vm, 0, l176, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l176, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l176, 12u32, 1i32)?;
                    l177 = l176;
                    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                    l178 = s_i32_3;
                    ops::i32_store8(vm, 0, l178, 0u32, l175)?;
                    ops::i32_store(vm, 0, l178, 4u32, l177)?;
                    l179 = l178;
                    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                    l180 = s_i32_3;
                    ops::i32_store(vm, 0, l180, 0u32, l173)?;
                    ops::i32_store8(vm, 0, l180, 4u32, l174)?;
                    ops::i32_store(vm, 0, l180, 8u32, l179)?;
                    l181 = l180;
                    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l182 = s_i32_3;
                    ops::i32_store(vm, 0, l182, 0u32, ops::i32_add(l182, 16i32))?;
                    ops::i32_store(vm, 0, l182, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l182, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l182, 12u32, 1i32)?;
                    l183 = l182;
                    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l184 = s_i32_3;
                    ops::i32_store(vm, 0, l184, 0u32, ops::i32_add(l184, 16i32))?;
                    ops::i32_store(vm, 0, l184, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l184, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l184, 12u32, 1i32)?;
                    l185 = l184;
                    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l186 = s_i32_3;
                    ops::i32_store(vm, 0, l186, 0u32, ops::i32_add(l186, 16i32))?;
                    ops::i32_store(vm, 0, l186, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l186, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l186, 12u32, 1i32)?;
                    l187 = l186;
                    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l188 = s_i32_3;
                    ops::i32_store(vm, 0, l188, 0u32, ops::i32_add(l188, 16i32))?;
                    ops::i32_store(vm, 0, l188, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l188, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l188, 12u32, 1i32)?;
                    l189 = l188;
                    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l190 = s_i32_3;
                    ops::i32_store(vm, 0, l190, 0u32, ops::i32_add(l190, 16i32))?;
                    ops::i32_store(vm, 0, l190, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l190, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l190, 12u32, 1i32)?;
                    l191 = l190;
                    l192 = 0i64;
                    l193 = 0i64;
                    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l194 = s_i32_3;
                    ops::i64_store(vm, 0, l194, 0u32, l192)?;
                    ops::i64_store(vm, 0, l194, 8u32, l193)?;
                    l195 = l194;
                    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l196 = s_i32_3;
                    ops::i32_store(vm, 0, l196, 0u32, ops::i32_add(l196, 16i32))?;
                    ops::i32_store(vm, 0, l196, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l196, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l196, 12u32, 1i32)?;
                    l197 = l196;
                    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l198 = s_i32_3;
                    ops::i32_store(vm, 0, l198, 0u32, ops::i32_add(l198, 16i32))?;
                    ops::i32_store(vm, 0, l198, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l198, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l198, 12u32, 1i32)?;
                    l199 = l198;
                    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 84i32, host)?;
                    l200 = s_i32_3;
                    vm.deduct_1(host)?;
                    ops::i32_store(vm, 0, l200, 0u32, l145)?;
                    ops::i32_store(vm, 0, l200, 4u32, l152)?;
                    ops::i32_store(vm, 0, l200, 8u32, l155)?;
                    ops::i32_store(vm, 0, l200, 12u32, l157)?;
                    ops::i32_store(vm, 0, l200, 16u32, l158)?;
                    ops::i32_store(vm, 0, l200, 20u32, l160)?;
                    ops::i32_store(vm, 0, l200, 24u32, l162)?;
                    ops::i32_store(vm, 0, l200, 28u32, l164)?;
                    ops::i32_store(vm, 0, l200, 32u32, l166)?;
                    ops::i32_store(vm, 0, l200, 36u32, l168)?;
                    ops::i32_store(vm, 0, l200, 40u32, l170)?;
                    ops::i32_store(vm, 0, l200, 44u32, l172)?;
                    ops::i32_store(vm, 0, l200, 48u32, l181)?;
                    ops::i32_store(vm, 0, l200, 52u32, l183)?;
                    ops::i32_store(vm, 0, l200, 56u32, l185)?;
                    ops::i32_store(vm, 0, l200, 60u32, l187)?;
                    ops::i32_store(vm, 0, l200, 64u32, l189)?;
                    ops::i32_store(vm, 0, l200, 68u32, l191)?;
                    ops::i32_store(vm, 0, l200, 72u32, l195)?;
                    ops::i32_store(vm, 0, l200, 76u32, l197)?;
                    ops::i32_store(vm, 0, l200, 80u32, l199)?;
                    let __t21 = l0;
                    let __t22 = l1;
                    let __t23 = s_i64_2;
                    let __t24 = l200;
                    return dispatch.tail_step_p_i32_i32_i64_i32_ret_i32(c_map, 15usize, __t21, __t22, __t23, __t24);
                }
            }
            return Err(WasmTrap::Unreachable);
        } else {
        }
    }
    l201 = 38i64;
    l202 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l203 = s_i32_1;
    ops::i64_store(vm, 0, l203, 0u32, l201)?;
    ops::i64_store(vm, 0, l203, 8u32, l202)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l8, l203, host)?;
    'blk_14: {
        if s_i32_0 != 0 {
            let __t25 = l0;
            let __t26 = l1;
            let __t27 = l4;
            return dispatch.tail_step_p_i32_i32_i32_ret_i32(c_map, 16usize, __t25, __t26, __t27);
        } else {
        }
    }
    l204 = 46i64;
    l205 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l206 = s_i32_1;
    ops::i64_store(vm, 0, l206, 0u32, l204)?;
    ops::i64_store(vm, 0, l206, 8u32, l205)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l8, l206, host)?;
    'blk_15: {
        if s_i32_0 != 0 {
            let __t28 = l0;
            let __t29 = l1;
            let __t30 = l2;
            return dispatch.tail_step_p_i32_i32_i32_ret_i32(c_map, 17usize, __t28, __t29, __t30);
        } else {
        }
    }
    let __t31 = l0;
    let __t32 = l1;
    let __t33 = l2;
    return dispatch.tail_step_p_i32_i32_i32_ret_i32(c_map, 18usize, __t31, __t32, __t33);
    }

    #[inline(never)]
    pub fn f_ea7e14734ac0(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_ea7e14734ac0_step(vm, dispatch, g_map, c_map, p0, p1, p2, p3, p4, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_6c3081352a61(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l3 = l0;
    s_i32_0 = ops::i32_load(vm, 0, l3, 0u32)?;
    'blk_1: {
        if ops::i32_eq(s_i32_0, 2i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l3, 4u32)?;
            l4 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l4, 2u32)?;
            'blk_2: {
                if s_i32_0 != 0 {
                    'blk_3: {
                        if ops::i32_eqz(l1) != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_0 = l2;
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
    l5 = s_i32_0;
    return Ok(l5);
    }

    #[inline(never)]
    pub fn f_eac5b39a1c36(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    'blk_1: {
        if l1 != 0 {
            s_i32_0 = 0i32;
        } else {
            l2 = l0;
            s_i32_0 = ops::i32_load(vm, 0, l2, 0u32)?;
            'blk_2: {
                if ops::i32_eq(s_i32_0, 4i32) != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l2, 12u32)?;
                    l3 = s_i32_0;
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l2, 0u32)?;
                    'blk_3: {
                        if ops::i32_eq(s_i32_0, 23i32) != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_0 = ops::i32_load(vm, 0, l2, 0u32)?;
                            'blk_4: {
                                if ops::i32_eq(s_i32_0, 25i32) != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    s_i32_0 = ops::i32_load(vm, 0, l2, 0u32)?;
                                    'blk_5: {
                                        if ops::i32_eq(s_i32_0, 47i32) != 0 {
                                            s_i32_0 = 1i32;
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
    l4 = s_i32_0;
    return Ok(l4);
    }

    #[inline(never)]
    pub fn f_953392e5efbd_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = p3;
    let mut l4: i32 = p4;
    let mut l5: i32 = p5;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_2: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l2, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            let __t0 = l0;
            let __t1 = l1;
            return dispatch.tail_step_p_i32_i32_ret_i32(c_map, 2usize, __t0, __t1);
        } else {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l2, host)?;
            'blk_2: {
                if s_i32_0 != 0 {
                    s_i64_2 = ops::i64_load(vm, 0, l1, 0u32)?;
                    let __t2 = l0;
                    let __t3 = l1;
                    let __t4 = s_i64_2;
                    let __t5 = 0i32;
                    let __t6 = 0i32;
                    return dispatch.tail_step_p_i32_i32_i64_i32_i32_ret_i32(c_map, 4usize, __t2, __t3, __t4, __t5, __t6);
                } else {
                    let __t7 = l0;
                    let __t8 = l1;
                    let __t9 = l3;
                    let __t10 = l4;
                    let __t11 = l5;
                    return dispatch.tail_step_p_i32_i32_i32_i32_i32_ret_i32(c_map, 5usize, __t7, __t8, __t9, __t10, __t11);
                }
            }
            return Err(WasmTrap::Unreachable);
        }
    }
    return Err(WasmTrap::Unreachable);
    }

    #[inline(never)]
    pub fn f_953392e5efbd(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_953392e5efbd_step(vm, dispatch, g_map, c_map, p0, p1, p2, p3, p4, p5, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_4150f418d139(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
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
    l1 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l2 = s_i32_0;
    ops::i32_store(vm, 0, l2, 0u32, ops::i32_add(l2, 16i32))?;
    ops::i32_store(vm, 0, l2, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l2, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l2, 12u32, 1i32)?;
    l3 = l2;
    l4 = 2i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 4i32, host)?;
    l5 = s_i32_0;
    ops::i32_store(vm, 0, l5, 0u32, l4)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l5, l0, host)?;
    l6 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
    l7 = s_i32_0;
    ops::i32_store(vm, 0, l7, 0u32, l1)?;
    ops::i32_store(vm, 0, l7, 4u32, l3)?;
    ops::i32_store(vm, 0, l7, 8u32, l6)?;
    l8 = l7;
    return Ok(l8);
    }

    #[inline(never)]
    pub fn f_fc2ade333ebf_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = 0i64;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i64 = 0i64;
    let mut l10: i32 = 0i32;
    let mut l11: i32 = 0i32;
    let mut l12: i32 = 0i32;
    let mut l13: i32 = 0i32;
    let mut l14: i64 = 0i64;
    let mut l15: i32 = 0i32;
    let mut l16: i64 = 0i64;
    let mut l17: i64 = 0i64;
    let mut l18: i32 = 0i32;
    let mut l19: i64 = 0i64;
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
    let mut l62: i32 = 0i32;
    let mut l63: i32 = 0i32;
    let mut l64: i32 = 0i32;
    let mut l65: i32 = 0i32;
    let mut l66: i32 = 0i32;
    let mut l67: i32 = 0i32;
    let mut l68: i32 = 0i32;
    let mut l69: i32 = 0i32;
    let mut l70: i64 = 0i64;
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
    let mut l125: i32 = 0i32;
    let mut l126: i32 = 0i32;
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
    let mut l137: i32 = 0i32;
    let mut l138: i32 = 0i32;
    let mut l139: i32 = 0i32;
    let mut l140: i32 = 0i32;
    let mut l141: i32 = 0i32;
    let mut l142: i32 = 0i32;
    let mut l143: i64 = 0i64;
    let mut l144: i64 = 0i64;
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
    let mut l155: i32 = 0i32;
    let mut l156: i32 = 0i32;
    let mut l157: i64 = 0i64;
    let mut l158: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l1 = ops::i64_extend_i32_u(s_i32_0);
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, 64i64, host)?;
    l2 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l0, host)?;
    l3 = s_i32_0;
    l4 = 1i32;
    l5 = 0i32;
    l6 = 0i32;
    l7 = 0i32;
    l8 = 1i32;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            'blk_3: {
                if l8 != 0 {
                    s_i64_0 = ops::i64_load(vm, 0, l3, 0u32)?;
                    s_i32_0 = ops::i64_lt_u(s_i64_0, l1);
                } else {
                    s_i32_0 = 0i32;
                }
            }
            if ops::i32_eqz(s_i32_0) != 0 {
                break 'blk_1;
            }
            s_i64_0 = ops::i64_load(vm, 0, l3, 0u32)?;
            l9 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l0, l3, host)?;
            l3 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l3, 0u32)?;
            'blk_4: {
                if ops::i64_gt_u(s_i64_0, l9) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = l4;
                }
            }
            l10 = s_i32_0;
            s_i64_1 = ops::i64_load(vm, 0, l3, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l0, s_i64_1, host)?;
            l11 = s_i32_0;
            l12 = l11;
            s_i32_0 = ops::i32_load8_u(vm, 0, l12, 0u32)?;
            'blk_5: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l8 = 0i32;
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l12, 4u32)?;
                    l13 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l13, host)?;
                    'blk_6: {
                        if s_i32_0 != 0 {
                            s_i64_0 = ops::i64_load(vm, 0, l3, 0u32)?;
                            l14 = s_i64_0;
                            l15 = l3;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l13, host)?;
                            l16 = 13i64;
                            l17 = 0i64;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                            l18 = s_i32_1;
                            ops::i64_store(vm, 0, l18, 0u32, l16)?;
                            ops::i64_store(vm, 0, l18, 8u32, l17)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, s_i32_0, l18, host)?;
                            'blk_7: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l0, ops::i64_add(l14, 1i64), host)?;
                                    l19 = 10i64;
                                    l20 = 0i64;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                                    l21 = s_i32_1;
                                    ops::i64_store(vm, 0, l21, 0u32, l19)?;
                                    ops::i64_store(vm, 0, l21, 8u32, l20)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, s_i32_0, l21, host)?;
                                } else {
                                    s_i32_0 = 0i32;
                                }
                            }
                            'blk_8: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = dispatch.call_p_i32_i32_i64_ret_i32(vm, c_map, 10usize, l0, l3, ops::i64_add(l14, 2i64), host)?;
                                    l3 = s_i32_0;
                                } else {
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l3, l13, host)?;
                                    l3 = s_i32_0;
                                }
                            }
                            l22 = 1i32;
                            l23 = 0i32;
                            l24 = 0i32;
                            l25 = 0i32;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                            l26 = s_i32_1;
                            ops::i32_store(vm, 0, l26, 0u32, ops::i32_add(l26, 16i32))?;
                            ops::i32_store(vm, 0, l26, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l26, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l26, 12u32, 1i32)?;
                            l27 = l26;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 8i32, host)?;
                            l28 = s_i32_1;
                            ops::i32_store8(vm, 0, l28, 0u32, l23)?;
                            ops::i32_store8(vm, 0, l28, 1u32, l24)?;
                            ops::i32_store8(vm, 0, l28, 2u32, l25)?;
                            ops::i32_store(vm, 0, l28, 4u32, l27)?;
                            l29 = l28;
                            l30 = 0i32;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 4i32, host)?;
                            l31 = s_i32_1;
                            ops::i32_store(vm, 0, l31, 0u32, l30)?;
                            l32 = l31;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                            l33 = s_i32_1;
                            ops::i32_store(vm, 0, l33, 0u32, ops::i32_add(l33, 16i32))?;
                            ops::i32_store(vm, 0, l33, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l33, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l33, 12u32, 1i32)?;
                            l34 = l33;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                            l35 = s_i32_1;
                            ops::i32_store(vm, 0, l35, 0u32, ops::i32_add(l35, 16i32))?;
                            ops::i32_store(vm, 0, l35, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l35, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l35, 12u32, 1i32)?;
                            l36 = l35;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                            l37 = s_i32_1;
                            ops::i32_store(vm, 0, l37, 0u32, ops::i32_add(l37, 16i32))?;
                            ops::i32_store(vm, 0, l37, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l37, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l37, 12u32, 1i32)?;
                            l38 = l37;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                            l39 = s_i32_1;
                            ops::i32_store(vm, 0, l39, 0u32, ops::i32_add(l39, 16i32))?;
                            ops::i32_store(vm, 0, l39, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l39, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l39, 12u32, 1i32)?;
                            l40 = l39;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                            l41 = s_i32_1;
                            ops::i32_store(vm, 0, l41, 0u32, ops::i32_add(l41, 16i32))?;
                            ops::i32_store(vm, 0, l41, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l41, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l41, 12u32, 1i32)?;
                            l42 = l41;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                            l43 = s_i32_1;
                            ops::i32_store(vm, 0, l43, 0u32, ops::i32_add(l43, 16i32))?;
                            ops::i32_store(vm, 0, l43, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l43, 8u32, 0i32)?;
                            vm.deduct_1(host)?;
                            ops::i32_store(vm, 0, l43, 12u32, 1i32)?;
                            l44 = l43;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                            l45 = s_i32_1;
                            ops::i32_store(vm, 0, l45, 0u32, ops::i32_add(l45, 16i32))?;
                            ops::i32_store(vm, 0, l45, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l45, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l45, 12u32, 1i32)?;
                            l46 = l45;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                            l47 = s_i32_1;
                            ops::i32_store(vm, 0, l47, 0u32, ops::i32_add(l47, 16i32))?;
                            ops::i32_store(vm, 0, l47, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l47, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l47, 12u32, 1i32)?;
                            l48 = l47;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                            l49 = s_i32_1;
                            ops::i32_store(vm, 0, l49, 0u32, ops::i32_add(l49, 16i32))?;
                            ops::i32_store(vm, 0, l49, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l49, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l49, 12u32, 1i32)?;
                            l50 = l49;
                            l51 = 0i32;
                            l52 = 0i32;
                            l53 = 0i32;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                            l54 = s_i32_1;
                            ops::i32_store(vm, 0, l54, 0u32, ops::i32_add(l54, 16i32))?;
                            ops::i32_store(vm, 0, l54, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l54, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l54, 12u32, 1i32)?;
                            l55 = l54;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 8i32, host)?;
                            l56 = s_i32_1;
                            ops::i32_store8(vm, 0, l56, 0u32, l53)?;
                            ops::i32_store(vm, 0, l56, 4u32, l55)?;
                            l57 = l56;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 12i32, host)?;
                            l58 = s_i32_1;
                            ops::i32_store(vm, 0, l58, 0u32, l51)?;
                            ops::i32_store8(vm, 0, l58, 4u32, l52)?;
                            ops::i32_store(vm, 0, l58, 8u32, l57)?;
                            l59 = l58;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                            l60 = s_i32_1;
                            ops::i32_store(vm, 0, l60, 0u32, ops::i32_add(l60, 16i32))?;
                            ops::i32_store(vm, 0, l60, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l60, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l60, 12u32, 1i32)?;
                            l61 = l60;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                            l62 = s_i32_1;
                            ops::i32_store(vm, 0, l62, 0u32, ops::i32_add(l62, 16i32))?;
                            ops::i32_store(vm, 0, l62, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l62, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l62, 12u32, 1i32)?;
                            l63 = l62;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                            l64 = s_i32_1;
                            ops::i32_store(vm, 0, l64, 0u32, ops::i32_add(l64, 16i32))?;
                            ops::i32_store(vm, 0, l64, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l64, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l64, 12u32, 1i32)?;
                            l65 = l64;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                            l66 = s_i32_1;
                            ops::i32_store(vm, 0, l66, 0u32, ops::i32_add(l66, 16i32))?;
                            ops::i32_store(vm, 0, l66, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l66, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l66, 12u32, 1i32)?;
                            l67 = l66;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                            l68 = s_i32_1;
                            ops::i32_store(vm, 0, l68, 0u32, ops::i32_add(l68, 16i32))?;
                            ops::i32_store(vm, 0, l68, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l68, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l68, 12u32, 1i32)?;
                            l69 = l68;
                            l70 = 0i64;
                            l71 = 0i64;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                            l72 = s_i32_1;
                            ops::i64_store(vm, 0, l72, 0u32, l70)?;
                            ops::i64_store(vm, 0, l72, 8u32, l71)?;
                            l73 = l72;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                            l74 = s_i32_1;
                            ops::i32_store(vm, 0, l74, 0u32, ops::i32_add(l74, 16i32))?;
                            ops::i32_store(vm, 0, l74, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l74, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l74, 12u32, 1i32)?;
                            l75 = l74;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                            l76 = s_i32_1;
                            ops::i32_store(vm, 0, l76, 0u32, ops::i32_add(l76, 16i32))?;
                            ops::i32_store(vm, 0, l76, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l76, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l76, 12u32, 1i32)?;
                            vm.deduct_1(host)?;
                            l77 = l76;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 84i32, host)?;
                            l78 = s_i32_1;
                            ops::i32_store(vm, 0, l78, 0u32, l22)?;
                            ops::i32_store(vm, 0, l78, 4u32, l29)?;
                            ops::i32_store(vm, 0, l78, 8u32, l32)?;
                            ops::i32_store(vm, 0, l78, 12u32, l34)?;
                            ops::i32_store(vm, 0, l78, 16u32, l36)?;
                            ops::i32_store(vm, 0, l78, 20u32, l38)?;
                            ops::i32_store(vm, 0, l78, 24u32, l40)?;
                            ops::i32_store(vm, 0, l78, 28u32, l42)?;
                            ops::i32_store(vm, 0, l78, 32u32, l44)?;
                            ops::i32_store(vm, 0, l78, 36u32, l46)?;
                            ops::i32_store(vm, 0, l78, 40u32, l48)?;
                            ops::i32_store(vm, 0, l78, 44u32, l50)?;
                            ops::i32_store(vm, 0, l78, 48u32, l59)?;
                            ops::i32_store(vm, 0, l78, 52u32, l61)?;
                            ops::i32_store(vm, 0, l78, 56u32, l63)?;
                            ops::i32_store(vm, 0, l78, 60u32, l65)?;
                            ops::i32_store(vm, 0, l78, 64u32, l67)?;
                            ops::i32_store(vm, 0, l78, 68u32, l69)?;
                            ops::i32_store(vm, 0, l78, 72u32, l73)?;
                            ops::i32_store(vm, 0, l78, 76u32, l75)?;
                            ops::i32_store(vm, 0, l78, 80u32, l77)?;
                            s_i32_2 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, l15, l3, host)?;
                            s_i32_1 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 13usize, l78, s_i32_2, l10, 1i32, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 14usize, l2, s_i32_1, host)?;
                            l4 = 1i32;
                            l5 = 0i32;
                        } else {
                            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 15usize, l0, l3, l13, l10, l4, l5, host)?;
                            l79 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l79, 0u32)?;
                            'blk_9: {
                                if ops::i32_eq(s_i32_0, 1i32) != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l79, 8u32)?;
                                    l80 = s_i32_0;
                                    l81 = 1i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                                    l82 = s_i32_0;
                                    ops::i32_store(vm, 0, l82, 0u32, ops::i32_add(l82, 16i32))?;
                                    ops::i32_store(vm, 0, l82, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l82, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l82, 12u32, 1i32)?;
                                    l83 = l82;
                                    l84 = l80;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 12i32, host)?;
                                    l85 = s_i32_0;
                                    ops::i32_store(vm, 0, l85, 0u32, l81)?;
                                    ops::i32_store(vm, 0, l85, 4u32, l83)?;
                                    ops::i32_store(vm, 0, l85, 8u32, l84)?;
                                    l86 = l85;
                                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l86));
                                } else {
                                    s_i32_0 = ops::i32_load(vm, 0, l79, 4u32)?;
                                    l87 = s_i32_0;
                                    s_i32_0 = ops::i32_load(vm, 0, l87, 0u32)?;
                                    l88 = s_i32_0;
                                    s_i32_0 = ops::i32_load(vm, 0, l87, 4u32)?;
                                    l89 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, l3, l89, host)?;
                                    l90 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 16usize, l88, l6, l7, host)?;
                                    'blk_10: {
                                        if s_i32_0 != 0 {
                                            let __t0 = l90;
                                            return dispatch.tail_step_p_i32_ret_i32(c_map, 17usize, __t0);
                                        } else {
                                        }
                                    }
                                    l91 = l88;
                                    s_i32_0 = ops::i32_load(vm, 0, l91, 0u32)?;
                                    'blk_11: {
                                        if ops::i32_eq(s_i32_0, 3i32) != 0 {
                                            s_i32_0 = ops::i32_load(vm, 0, l91, 8u32)?;
                                            l92 = s_i32_0;
                                            l6 = 1i32;
                                        } else {
                                            s_i32_0 = ops::i32_load(vm, 0, l91, 0u32)?;
                                            'blk_12: {
                                                if ops::i32_eq(s_i32_0, 2i32) != 0 {
                                                    s_i32_0 = ops::i32_load(vm, 0, l91, 4u32)?;
                                                    l93 = s_i32_0;
                                                } else {
                                                    l7 = 1i32;
                                                }
                                            }
                                        }
                                    }
                                    s_i64_1 = ops::i64_load(vm, 0, l89, 0u32)?;
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 18usize, l0, s_i64_1, host)?;
                                    l94 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 19usize, l88, l94, host)?;
                                    l5 = s_i32_0;
                                    s_i32_1 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 13usize, l88, l90, l10, l94, host)?;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 14usize, l2, s_i32_1, host)?;
                                    l3 = l89;
                                    l4 = 0i32;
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
    l95 = 0i32;
    l96 = 0i32;
    l97 = 0i32;
    l98 = 0i32;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
    l99 = s_i32_1;
    ops::i32_store(vm, 0, l99, 0u32, ops::i32_add(l99, 16i32))?;
    ops::i32_store(vm, 0, l99, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l99, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l99, 12u32, 1i32)?;
    l100 = l99;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 8i32, host)?;
    l101 = s_i32_1;
    ops::i32_store8(vm, 0, l101, 0u32, l96)?;
    ops::i32_store8(vm, 0, l101, 1u32, l97)?;
    ops::i32_store8(vm, 0, l101, 2u32, l98)?;
    ops::i32_store(vm, 0, l101, 4u32, l100)?;
    l102 = l101;
    l103 = 0i32;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 4i32, host)?;
    l104 = s_i32_1;
    ops::i32_store(vm, 0, l104, 0u32, l103)?;
    l105 = l104;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
    l106 = s_i32_1;
    ops::i32_store(vm, 0, l106, 0u32, ops::i32_add(l106, 16i32))?;
    ops::i32_store(vm, 0, l106, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l106, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l106, 12u32, 1i32)?;
    l107 = l106;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
    l108 = s_i32_1;
    ops::i32_store(vm, 0, l108, 0u32, ops::i32_add(l108, 16i32))?;
    ops::i32_store(vm, 0, l108, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l108, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l108, 12u32, 1i32)?;
    l109 = l108;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
    l110 = s_i32_1;
    ops::i32_store(vm, 0, l110, 0u32, ops::i32_add(l110, 16i32))?;
    ops::i32_store(vm, 0, l110, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l110, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l110, 12u32, 1i32)?;
    l111 = l110;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
    l112 = s_i32_1;
    ops::i32_store(vm, 0, l112, 0u32, ops::i32_add(l112, 16i32))?;
    ops::i32_store(vm, 0, l112, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l112, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l112, 12u32, 1i32)?;
    l113 = l112;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
    l114 = s_i32_1;
    ops::i32_store(vm, 0, l114, 0u32, ops::i32_add(l114, 16i32))?;
    ops::i32_store(vm, 0, l114, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l114, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l114, 12u32, 1i32)?;
    l115 = l114;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
    l116 = s_i32_1;
    ops::i32_store(vm, 0, l116, 0u32, ops::i32_add(l116, 16i32))?;
    ops::i32_store(vm, 0, l116, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l116, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l116, 12u32, 1i32)?;
    l117 = l116;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
    l118 = s_i32_1;
    ops::i32_store(vm, 0, l118, 0u32, ops::i32_add(l118, 16i32))?;
    ops::i32_store(vm, 0, l118, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l118, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l118, 12u32, 1i32)?;
    l119 = l118;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
    l120 = s_i32_1;
    ops::i32_store(vm, 0, l120, 0u32, ops::i32_add(l120, 16i32))?;
    ops::i32_store(vm, 0, l120, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l120, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l120, 12u32, 1i32)?;
    l121 = l120;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
    l122 = s_i32_1;
    ops::i32_store(vm, 0, l122, 0u32, ops::i32_add(l122, 16i32))?;
    ops::i32_store(vm, 0, l122, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l122, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l122, 12u32, 1i32)?;
    l123 = l122;
    l124 = 0i32;
    l125 = 0i32;
    l126 = 0i32;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
    vm.deduct_1(host)?;
    l127 = s_i32_1;
    ops::i32_store(vm, 0, l127, 0u32, ops::i32_add(l127, 16i32))?;
    ops::i32_store(vm, 0, l127, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l127, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l127, 12u32, 1i32)?;
    l128 = l127;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 8i32, host)?;
    l129 = s_i32_1;
    ops::i32_store8(vm, 0, l129, 0u32, l126)?;
    ops::i32_store(vm, 0, l129, 4u32, l128)?;
    l130 = l129;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 12i32, host)?;
    l131 = s_i32_1;
    ops::i32_store(vm, 0, l131, 0u32, l124)?;
    ops::i32_store8(vm, 0, l131, 4u32, l125)?;
    ops::i32_store(vm, 0, l131, 8u32, l130)?;
    l132 = l131;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
    l133 = s_i32_1;
    ops::i32_store(vm, 0, l133, 0u32, ops::i32_add(l133, 16i32))?;
    ops::i32_store(vm, 0, l133, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l133, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l133, 12u32, 1i32)?;
    l134 = l133;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
    l135 = s_i32_1;
    ops::i32_store(vm, 0, l135, 0u32, ops::i32_add(l135, 16i32))?;
    ops::i32_store(vm, 0, l135, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l135, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l135, 12u32, 1i32)?;
    l136 = l135;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
    l137 = s_i32_1;
    ops::i32_store(vm, 0, l137, 0u32, ops::i32_add(l137, 16i32))?;
    ops::i32_store(vm, 0, l137, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l137, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l137, 12u32, 1i32)?;
    l138 = l137;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
    l139 = s_i32_1;
    ops::i32_store(vm, 0, l139, 0u32, ops::i32_add(l139, 16i32))?;
    ops::i32_store(vm, 0, l139, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l139, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l139, 12u32, 1i32)?;
    l140 = l139;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
    l141 = s_i32_1;
    ops::i32_store(vm, 0, l141, 0u32, ops::i32_add(l141, 16i32))?;
    ops::i32_store(vm, 0, l141, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l141, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l141, 12u32, 1i32)?;
    l142 = l141;
    l143 = 0i64;
    l144 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
    l145 = s_i32_1;
    ops::i64_store(vm, 0, l145, 0u32, l143)?;
    ops::i64_store(vm, 0, l145, 8u32, l144)?;
    l146 = l145;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
    l147 = s_i32_1;
    ops::i32_store(vm, 0, l147, 0u32, ops::i32_add(l147, 16i32))?;
    ops::i32_store(vm, 0, l147, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l147, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l147, 12u32, 1i32)?;
    l148 = l147;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
    l149 = s_i32_1;
    ops::i32_store(vm, 0, l149, 0u32, ops::i32_add(l149, 16i32))?;
    ops::i32_store(vm, 0, l149, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l149, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l149, 12u32, 1i32)?;
    l150 = l149;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 84i32, host)?;
    l151 = s_i32_1;
    ops::i32_store(vm, 0, l151, 0u32, l95)?;
    ops::i32_store(vm, 0, l151, 4u32, l102)?;
    ops::i32_store(vm, 0, l151, 8u32, l105)?;
    ops::i32_store(vm, 0, l151, 12u32, l107)?;
    ops::i32_store(vm, 0, l151, 16u32, l109)?;
    ops::i32_store(vm, 0, l151, 20u32, l111)?;
    ops::i32_store(vm, 0, l151, 24u32, l113)?;
    ops::i32_store(vm, 0, l151, 28u32, l115)?;
    ops::i32_store(vm, 0, l151, 32u32, l117)?;
    ops::i32_store(vm, 0, l151, 36u32, l119)?;
    ops::i32_store(vm, 0, l151, 40u32, l121)?;
    ops::i32_store(vm, 0, l151, 44u32, l123)?;
    ops::i32_store(vm, 0, l151, 48u32, l132)?;
    ops::i32_store(vm, 0, l151, 52u32, l134)?;
    ops::i32_store(vm, 0, l151, 56u32, l136)?;
    ops::i32_store(vm, 0, l151, 60u32, l138)?;
    ops::i32_store(vm, 0, l151, 64u32, l140)?;
    ops::i32_store(vm, 0, l151, 68u32, l142)?;
    ops::i32_store(vm, 0, l151, 72u32, l146)?;
    ops::i32_store(vm, 0, l151, 76u32, l148)?;
    ops::i32_store(vm, 0, l151, 80u32, l150)?;
    vm.deduct_1(host)?;
    s_i32_2 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, l3, l3, host)?;
    s_i32_1 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 13usize, l151, s_i32_2, 1i32, 1i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 14usize, l2, s_i32_1, host)?;
    l152 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 20usize, l2, host)?;
    l153 = s_i32_0;
    l154 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 4i32, host)?;
    l155 = s_i32_0;
    ops::i32_store(vm, 0, l155, 0u32, l154)?;
    l156 = l155;
    l157 = 0i64;
    l158 = 0i64;
    l159 = 0i32;
    l160 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 24i32, host)?;
    l161 = s_i32_0;
    ops::i64_store(vm, 0, l161, 0u32, l157)?;
    ops::i64_store(vm, 0, l161, 8u32, l158)?;
    ops::i32_store(vm, 0, l161, 16u32, l159)?;
    ops::i32_store(vm, 0, l161, 20u32, l160)?;
    l162 = l161;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
    l163 = s_i32_0;
    ops::i32_store(vm, 0, l163, 0u32, ops::i32_add(l163, 16i32))?;
    ops::i32_store(vm, 0, l163, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l163, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l163, 12u32, 1i32)?;
    l164 = l163;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 12i32, host)?;
    l165 = s_i32_0;
    ops::i32_store(vm, 0, l165, 0u32, l156)?;
    ops::i32_store(vm, 0, l165, 4u32, l162)?;
    ops::i32_store(vm, 0, l165, 8u32, l164)?;
    l166 = l165;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 12i32, host)?;
    l167 = s_i32_0;
    ops::i32_store(vm, 0, l167, 0u32, l152)?;
    ops::i32_store(vm, 0, l167, 4u32, l153)?;
    ops::i32_store(vm, 0, l167, 8u32, l166)?;
    l168 = l167;
    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l168));
    }

    #[inline(never)]
    pub fn f_fc2ade333ebf(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_fc2ade333ebf_step(vm, dispatch, g_map, c_map, p0, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_f0159559c3c4(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i64 = 0i64;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l0, host)?;
    l1 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l1, 0u32)?;
    'blk_1: {
        if ops::i32_eq(s_i32_0, 1i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l1, 8u32)?;
            l2 = s_i32_0;
            s_i64_0 = 0i64;
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
            l3 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l3, 4u32)?;
            s_i64_0 = ops::i64_sub(ops::i64_extend_i32_u(s_i32_0), 1i64);
        }
    }
    l4 = s_i64_0;
    return Ok(l4);
    }

    #[inline(never)]
    pub fn f_a22abfd36507(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l88: i32 = 0i32;
    let mut l89: i32 = 0i32;
    let mut l90: i32 = 0i32;
    let mut l91: i32 = 0i32;
    let mut l92: i64 = 0i64;
    let mut l93: i64 = 0i64;
    let mut l94: i32 = 0i32;
    let mut l95: i32 = 0i32;
    let mut l96: i32 = 0i32;
    let mut l97: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 19i32, host)?;
    l1 = s_i32_1;
    ops::i32_store(vm, 0, l1, 0u32, ops::i32_add(l1, 16i32))?;
    ops::i32_store(vm, 0, l1, 4u32, 3i32)?;
    ops::i32_store(vm, 0, l1, 8u32, 3i32)?;
    ops::i32_store(vm, 0, l1, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l1, 16u32, 110i32)?;
    ops::i32_store8(vm, 0, l1, 17u32, 101i32)?;
    ops::i32_store8(vm, 0, l1, 18u32, 103i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l1, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l2 = 1i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
            l3 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
            l4 = s_i32_0;
            ops::i32_store8(vm, 0, l4, 0u32, l2)?;
            ops::i32_store(vm, 0, l4, 4u32, l3)?;
            l5 = l4;
            return Ok(l5);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 22i32, host)?;
    l6 = s_i32_1;
    ops::i32_store(vm, 0, l6, 0u32, ops::i32_add(l6, 16i32))?;
    ops::i32_store(vm, 0, l6, 4u32, 6i32)?;
    ops::i32_store(vm, 0, l6, 8u32, 6i32)?;
    ops::i32_store(vm, 0, l6, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l6, 16u32, 98i32)?;
    ops::i32_store8(vm, 0, l6, 17u32, 105i32)?;
    ops::i32_store8(vm, 0, l6, 18u32, 116i32)?;
    ops::i32_store8(vm, 0, l6, 19u32, 78i32)?;
    ops::i32_store8(vm, 0, l6, 20u32, 111i32)?;
    ops::i32_store8(vm, 0, l6, 21u32, 116i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l6, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            l7 = 1i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
            l8 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
            l9 = s_i32_0;
            ops::i32_store8(vm, 0, l9, 0u32, l7)?;
            ops::i32_store(vm, 0, l9, 4u32, l8)?;
            l10 = l9;
            return Ok(l10);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 19i32, host)?;
    l11 = s_i32_1;
    ops::i32_store(vm, 0, l11, 0u32, ops::i32_add(l11, 16i32))?;
    ops::i32_store(vm, 0, l11, 4u32, 3i32)?;
    ops::i32_store(vm, 0, l11, 8u32, 3i32)?;
    ops::i32_store(vm, 0, l11, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l11, 16u32, 110i32)?;
    ops::i32_store8(vm, 0, l11, 17u32, 111i32)?;
    ops::i32_store8(vm, 0, l11, 18u32, 116i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l11, host)?;
    'blk_3: {
        if s_i32_0 != 0 {
            l12 = 1i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 2usize)?;
            l13 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
            l14 = s_i32_0;
            ops::i32_store8(vm, 0, l14, 0u32, l12)?;
            ops::i32_store(vm, 0, l14, 4u32, l13)?;
            l15 = l14;
            return Ok(l15);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 19i32, host)?;
    l16 = s_i32_1;
    ops::i32_store(vm, 0, l16, 0u32, ops::i32_add(l16, 16i32))?;
    ops::i32_store(vm, 0, l16, 4u32, 3i32)?;
    ops::i32_store(vm, 0, l16, 8u32, 3i32)?;
    ops::i32_store(vm, 0, l16, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l16, 16u32, 99i32)?;
    ops::i32_store8(vm, 0, l16, 17u32, 108i32)?;
    ops::i32_store8(vm, 0, l16, 18u32, 122i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l16, host)?;
    'blk_4: {
        if s_i32_0 != 0 {
            l17 = 1i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 3usize)?;
            l18 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
            l19 = s_i32_0;
            ops::i32_store8(vm, 0, l19, 0u32, l17)?;
            ops::i32_store(vm, 0, l19, 4u32, l18)?;
            l20 = l19;
            return Ok(l20);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 19i32, host)?;
    l21 = s_i32_1;
    ops::i32_store(vm, 0, l21, 0u32, ops::i32_add(l21, 16i32))?;
    ops::i32_store(vm, 0, l21, 4u32, 3i32)?;
    ops::i32_store(vm, 0, l21, 8u32, 3i32)?;
    ops::i32_store(vm, 0, l21, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l21, 16u32, 99i32)?;
    ops::i32_store8(vm, 0, l21, 17u32, 116i32)?;
    ops::i32_store8(vm, 0, l21, 18u32, 122i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l21, host)?;
    'blk_5: {
        if s_i32_0 != 0 {
            l22 = 1i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 4usize)?;
            l23 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
            l24 = s_i32_0;
            ops::i32_store8(vm, 0, l24, 0u32, l22)?;
            ops::i32_store(vm, 0, l24, 4u32, l23)?;
            l25 = l24;
            return Ok(l25);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 22i32, host)?;
    l26 = s_i32_1;
    ops::i32_store(vm, 0, l26, 0u32, ops::i32_add(l26, 16i32))?;
    vm.deduct_1(host)?;
    ops::i32_store(vm, 0, l26, 4u32, 6i32)?;
    ops::i32_store(vm, 0, l26, 8u32, 6i32)?;
    ops::i32_store(vm, 0, l26, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l26, 16u32, 112i32)?;
    ops::i32_store8(vm, 0, l26, 17u32, 111i32)?;
    ops::i32_store8(vm, 0, l26, 18u32, 112i32)?;
    ops::i32_store8(vm, 0, l26, 19u32, 99i32)?;
    ops::i32_store8(vm, 0, l26, 20u32, 110i32)?;
    ops::i32_store8(vm, 0, l26, 21u32, 116i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l26, host)?;
    'blk_6: {
        if s_i32_0 != 0 {
            l27 = 1i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 5usize)?;
            l28 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
            l29 = s_i32_0;
            ops::i32_store8(vm, 0, l29, 0u32, l27)?;
            ops::i32_store(vm, 0, l29, 4u32, l28)?;
            l30 = l29;
            return Ok(l30);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 19i32, host)?;
    l31 = s_i32_1;
    ops::i32_store(vm, 0, l31, 0u32, ops::i32_add(l31, 16i32))?;
    ops::i32_store(vm, 0, l31, 4u32, 3i32)?;
    ops::i32_store(vm, 0, l31, 8u32, 3i32)?;
    ops::i32_store(vm, 0, l31, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l31, 16u32, 108i32)?;
    ops::i32_store8(vm, 0, l31, 17u32, 101i32)?;
    ops::i32_store8(vm, 0, l31, 18u32, 110i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l31, host)?;
    'blk_7: {
        if s_i32_0 != 0 {
            l32 = 1i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 6usize)?;
            l33 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
            l34 = s_i32_0;
            ops::i32_store8(vm, 0, l34, 0u32, l32)?;
            ops::i32_store(vm, 0, l34, 4u32, l33)?;
            l35 = l34;
            return Ok(l35);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 25i32, host)?;
    l36 = s_i32_1;
    ops::i32_store(vm, 0, l36, 0u32, ops::i32_add(l36, 16i32))?;
    ops::i32_store(vm, 0, l36, 4u32, 9i32)?;
    ops::i32_store(vm, 0, l36, 8u32, 9i32)?;
    ops::i32_store(vm, 0, l36, 12u32, 1i32)?;
    ops::i64_store(vm, 0, l36, 16u32, 8819566986756781410i64)?;
    ops::i32_store8(vm, 0, l36, 24u32, 101i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l36, host)?;
    'blk_8: {
        if s_i32_0 != 0 {
            l37 = 1i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 7usize)?;
            l38 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
            l39 = s_i32_0;
            ops::i32_store8(vm, 0, l39, 0u32, l37)?;
            ops::i32_store(vm, 0, l39, 4u32, l38)?;
            l40 = l39;
            return Ok(l40);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 22i32, host)?;
    l41 = s_i32_1;
    ops::i32_store(vm, 0, l41, 0u32, ops::i32_add(l41, 16i32))?;
    ops::i32_store(vm, 0, l41, 4u32, 6i32)?;
    ops::i32_store(vm, 0, l41, 8u32, 6i32)?;
    ops::i32_store(vm, 0, l41, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l41, 16u32, 105i32)?;
    ops::i32_store8(vm, 0, l41, 17u32, 115i32)?;
    ops::i32_store8(vm, 0, l41, 18u32, 83i32)?;
    ops::i32_store8(vm, 0, l41, 19u32, 111i32)?;
    ops::i32_store8(vm, 0, l41, 20u32, 109i32)?;
    ops::i32_store8(vm, 0, l41, 21u32, 101i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l41, host)?;
    'blk_9: {
        if s_i32_0 != 0 {
            l42 = 1i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 8usize)?;
            l43 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
            l44 = s_i32_0;
            ops::i32_store8(vm, 0, l44, 0u32, l42)?;
            ops::i32_store(vm, 0, l44, 4u32, l43)?;
            l45 = l44;
            return Ok(l45);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 22i32, host)?;
    l46 = s_i32_1;
    ops::i32_store(vm, 0, l46, 0u32, ops::i32_add(l46, 16i32))?;
    ops::i32_store(vm, 0, l46, 4u32, 6i32)?;
    ops::i32_store(vm, 0, l46, 8u32, 6i32)?;
    ops::i32_store(vm, 0, l46, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l46, 16u32, 105i32)?;
    ops::i32_store8(vm, 0, l46, 17u32, 115i32)?;
    ops::i32_store8(vm, 0, l46, 18u32, 78i32)?;
    ops::i32_store8(vm, 0, l46, 19u32, 111i32)?;
    ops::i32_store8(vm, 0, l46, 20u32, 110i32)?;
    ops::i32_store8(vm, 0, l46, 21u32, 101i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l46, host)?;
    'blk_10: {
        if s_i32_0 != 0 {
            l47 = 1i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 9usize)?;
            l48 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
            l49 = s_i32_0;
            ops::i32_store8(vm, 0, l49, 0u32, l47)?;
            ops::i32_store(vm, 0, l49, 4u32, l48)?;
            l50 = l49;
            return Ok(l50);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
    l51 = s_i32_1;
    vm.deduct_1(host)?;
    ops::i32_store(vm, 0, l51, 0u32, ops::i32_add(l51, 16i32))?;
    ops::i32_store(vm, 0, l51, 4u32, 4i32)?;
    ops::i32_store(vm, 0, l51, 8u32, 4i32)?;
    ops::i32_store(vm, 0, l51, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l51, 16u32, 105i32)?;
    ops::i32_store8(vm, 0, l51, 17u32, 115i32)?;
    ops::i32_store8(vm, 0, l51, 18u32, 79i32)?;
    ops::i32_store8(vm, 0, l51, 19u32, 107i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l51, host)?;
    'blk_11: {
        if s_i32_0 != 0 {
            l52 = 1i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 10usize)?;
            l53 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
            l54 = s_i32_0;
            ops::i32_store8(vm, 0, l54, 0u32, l52)?;
            ops::i32_store(vm, 0, l54, 4u32, l53)?;
            l55 = l54;
            return Ok(l55);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 21i32, host)?;
    l56 = s_i32_1;
    ops::i32_store(vm, 0, l56, 0u32, ops::i32_add(l56, 16i32))?;
    ops::i32_store(vm, 0, l56, 4u32, 5i32)?;
    ops::i32_store(vm, 0, l56, 8u32, 5i32)?;
    ops::i32_store(vm, 0, l56, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l56, 16u32, 105i32)?;
    ops::i32_store8(vm, 0, l56, 17u32, 115i32)?;
    ops::i32_store8(vm, 0, l56, 18u32, 69i32)?;
    ops::i32_store8(vm, 0, l56, 19u32, 114i32)?;
    ops::i32_store8(vm, 0, l56, 20u32, 114i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l56, host)?;
    'blk_12: {
        if s_i32_0 != 0 {
            l57 = 1i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 11usize)?;
            l58 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
            l59 = s_i32_0;
            ops::i32_store8(vm, 0, l59, 0u32, l57)?;
            ops::i32_store(vm, 0, l59, 4u32, l58)?;
            l60 = l59;
            return Ok(l60);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 23i32, host)?;
    l61 = s_i32_1;
    ops::i32_store(vm, 0, l61, 0u32, ops::i32_add(l61, 16i32))?;
    ops::i32_store(vm, 0, l61, 4u32, 7i32)?;
    ops::i32_store(vm, 0, l61, 8u32, 7i32)?;
    ops::i32_store(vm, 0, l61, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l61, 16u32, 98i32)?;
    ops::i32_store8(vm, 0, l61, 17u32, 121i32)?;
    ops::i32_store8(vm, 0, l61, 18u32, 116i32)?;
    ops::i32_store8(vm, 0, l61, 19u32, 101i32)?;
    ops::i32_store8(vm, 0, l61, 20u32, 76i32)?;
    ops::i32_store8(vm, 0, l61, 21u32, 101i32)?;
    ops::i32_store8(vm, 0, l61, 22u32, 110i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l61, host)?;
    'blk_13: {
        if s_i32_0 != 0 {
            l62 = 1i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 12usize)?;
            l63 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
            l64 = s_i32_0;
            ops::i32_store8(vm, 0, l64, 0u32, l62)?;
            ops::i32_store(vm, 0, l64, 4u32, l63)?;
            l65 = l64;
            return Ok(l65);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 26i32, host)?;
    l66 = s_i32_1;
    ops::i32_store(vm, 0, l66, 0u32, ops::i32_add(l66, 16i32))?;
    ops::i32_store(vm, 0, l66, 4u32, 10i32)?;
    ops::i32_store(vm, 0, l66, 8u32, 10i32)?;
    ops::i32_store(vm, 0, l66, 12u32, 1i32)?;
    ops::i64_store(vm, 0, l66, 16u32, 3554867806304887652i64)?;
    ops::i32_store8(vm, 0, l66, 24u32, 50i32)?;
    ops::i32_store8(vm, 0, l66, 25u32, 56i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l66, host)?;
    'blk_14: {
        if s_i32_0 != 0 {
            l67 = 1i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 13usize)?;
            l68 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
            l69 = s_i32_0;
            ops::i32_store8(vm, 0, l69, 0u32, l67)?;
            ops::i32_store(vm, 0, l69, 4u32, l68)?;
            l70 = l69;
            return Ok(l70);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 26i32, host)?;
    l71 = s_i32_1;
    ops::i32_store(vm, 0, l71, 0u32, ops::i32_add(l71, 16i32))?;
    ops::i32_store(vm, 0, l71, 4u32, 10i32)?;
    ops::i32_store(vm, 0, l71, 8u32, 10i32)?;
    ops::i32_store(vm, 0, l71, 12u32, 1i32)?;
    ops::i64_store(vm, 0, l71, 16u32, 7885647118465118581i64)?;
    ops::i32_store8(vm, 0, l71, 24u32, 68i32)?;
    ops::i32_store8(vm, 0, l71, 25u32, 99i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l71, host)?;
    'blk_15: {
        if s_i32_0 != 0 {
            l72 = 1i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 14usize)?;
            l73 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
            l74 = s_i32_0;
            ops::i32_store8(vm, 0, l74, 0u32, l72)?;
            ops::i32_store(vm, 0, l74, 4u32, l73)?;
            l75 = l74;
            return Ok(l75);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 24i32, host)?;
    l76 = s_i32_1;
    vm.deduct_1(host)?;
    ops::i32_store(vm, 0, l76, 0u32, ops::i32_add(l76, 16i32))?;
    ops::i32_store(vm, 0, l76, 4u32, 8i32)?;
    ops::i32_store(vm, 0, l76, 8u32, 8i32)?;
    ops::i32_store(vm, 0, l76, 12u32, 1i32)?;
    ops::i64_store(vm, 0, l76, 16u32, 6011583614208402276i64)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l76, host)?;
    'blk_16: {
        if s_i32_0 != 0 {
            l77 = 1i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 15usize)?;
            l78 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
            l79 = s_i32_0;
            ops::i32_store8(vm, 0, l79, 0u32, l77)?;
            ops::i32_store(vm, 0, l79, 4u32, l78)?;
            l80 = l79;
            return Ok(l80);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 24i32, host)?;
    l81 = s_i32_1;
    ops::i32_store(vm, 0, l81, 0u32, ops::i32_add(l81, 16i32))?;
    ops::i32_store(vm, 0, l81, 4u32, 8i32)?;
    ops::i32_store(vm, 0, l81, 8u32, 8i32)?;
    ops::i32_store(vm, 0, l81, 12u32, 1i32)?;
    ops::i64_store(vm, 0, l81, 16u32, 8314564573867951731i64)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l81, host)?;
    'blk_17: {
        if s_i32_0 != 0 {
            l82 = 1i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 16usize)?;
            l83 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
            l84 = s_i32_0;
            ops::i32_store8(vm, 0, l84, 0u32, l82)?;
            ops::i32_store(vm, 0, l84, 4u32, l83)?;
            l85 = l84;
            return Ok(l85);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 33i32, host)?;
    l86 = s_i32_1;
    ops::i32_store(vm, 0, l86, 0u32, ops::i32_add(l86, 16i32))?;
    ops::i32_store(vm, 0, l86, 4u32, 17i32)?;
    ops::i32_store(vm, 0, l86, 8u32, 17i32)?;
    ops::i32_store(vm, 0, l86, 12u32, 1i32)?;
    ops::i64_store(vm, 0, l86, 16u32, 4860636777438864754i64)?;
    ops::i64_store(vm, 0, l86, 24u32, 8388354980832178273i64)?;
    ops::i32_store8(vm, 0, l86, 32u32, 121i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l86, host)?;
    'blk_18: {
        if s_i32_0 != 0 {
            l87 = 1i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 17usize)?;
            l88 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
            l89 = s_i32_0;
            ops::i32_store8(vm, 0, l89, 0u32, l87)?;
            ops::i32_store(vm, 0, l89, 4u32, l88)?;
            l90 = l89;
            return Ok(l90);
        } else {
        }
    }
    l91 = 0i32;
    l92 = 0i64;
    l93 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l94 = s_i32_0;
    ops::i64_store(vm, 0, l94, 0u32, l92)?;
    ops::i64_store(vm, 0, l94, 8u32, l93)?;
    l95 = l94;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
    l96 = s_i32_0;
    ops::i32_store8(vm, 0, l96, 0u32, l91)?;
    ops::i32_store(vm, 0, l96, 4u32, l95)?;
    l97 = l96;
    return Ok(l97);
    }

    #[inline(never)]
    pub fn f_4e65b5352d91(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l125: i32 = 0i32;
    let mut l126: i32 = 0i32;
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
    let mut l172: i64 = 0i64;
    let mut l173: i64 = 0i64;
    let mut l174: i32 = 0i32;
    let mut l175: i32 = 0i32;
    let mut l176: i32 = 0i32;
    let mut l177: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 19i32, host)?;
    l1 = s_i32_1;
    ops::i32_store(vm, 0, l1, 0u32, ops::i32_add(l1, 16i32))?;
    ops::i32_store(vm, 0, l1, 4u32, 3i32)?;
    ops::i32_store(vm, 0, l1, 8u32, 3i32)?;
    ops::i32_store(vm, 0, l1, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l1, 16u32, 97i32)?;
    ops::i32_store8(vm, 0, l1, 17u32, 100i32)?;
    ops::i32_store8(vm, 0, l1, 18u32, 100i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l1, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l2 = 1i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
            l3 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
            l4 = s_i32_0;
            ops::i32_store8(vm, 0, l4, 0u32, l2)?;
            ops::i32_store(vm, 0, l4, 4u32, l3)?;
            l5 = l4;
            return Ok(l5);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 19i32, host)?;
    l6 = s_i32_1;
    ops::i32_store(vm, 0, l6, 0u32, ops::i32_add(l6, 16i32))?;
    ops::i32_store(vm, 0, l6, 4u32, 3i32)?;
    ops::i32_store(vm, 0, l6, 8u32, 3i32)?;
    ops::i32_store(vm, 0, l6, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l6, 16u32, 115i32)?;
    ops::i32_store8(vm, 0, l6, 17u32, 117i32)?;
    ops::i32_store8(vm, 0, l6, 18u32, 98i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l6, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            l7 = 1i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
            l8 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
            l9 = s_i32_0;
            ops::i32_store8(vm, 0, l9, 0u32, l7)?;
            ops::i32_store(vm, 0, l9, 4u32, l8)?;
            l10 = l9;
            return Ok(l10);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 19i32, host)?;
    l11 = s_i32_1;
    ops::i32_store(vm, 0, l11, 0u32, ops::i32_add(l11, 16i32))?;
    ops::i32_store(vm, 0, l11, 4u32, 3i32)?;
    ops::i32_store(vm, 0, l11, 8u32, 3i32)?;
    ops::i32_store(vm, 0, l11, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l11, 16u32, 109i32)?;
    ops::i32_store8(vm, 0, l11, 17u32, 117i32)?;
    ops::i32_store8(vm, 0, l11, 18u32, 108i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l11, host)?;
    'blk_3: {
        if s_i32_0 != 0 {
            l12 = 1i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 2usize)?;
            l13 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
            l14 = s_i32_0;
            ops::i32_store8(vm, 0, l14, 0u32, l12)?;
            ops::i32_store(vm, 0, l14, 4u32, l13)?;
            l15 = l14;
            return Ok(l15);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 19i32, host)?;
    l16 = s_i32_1;
    ops::i32_store(vm, 0, l16, 0u32, ops::i32_add(l16, 16i32))?;
    ops::i32_store(vm, 0, l16, 4u32, 3i32)?;
    ops::i32_store(vm, 0, l16, 8u32, 3i32)?;
    ops::i32_store(vm, 0, l16, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l16, 16u32, 100i32)?;
    ops::i32_store8(vm, 0, l16, 17u32, 105i32)?;
    ops::i32_store8(vm, 0, l16, 18u32, 118i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l16, host)?;
    'blk_4: {
        if s_i32_0 != 0 {
            l17 = 1i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 3usize)?;
            l18 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
            l19 = s_i32_0;
            ops::i32_store8(vm, 0, l19, 0u32, l17)?;
            ops::i32_store(vm, 0, l19, 4u32, l18)?;
            l20 = l19;
            return Ok(l20);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 19i32, host)?;
    l21 = s_i32_1;
    ops::i32_store(vm, 0, l21, 0u32, ops::i32_add(l21, 16i32))?;
    ops::i32_store(vm, 0, l21, 4u32, 3i32)?;
    ops::i32_store(vm, 0, l21, 8u32, 3i32)?;
    ops::i32_store(vm, 0, l21, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l21, 16u32, 109i32)?;
    ops::i32_store8(vm, 0, l21, 17u32, 111i32)?;
    ops::i32_store8(vm, 0, l21, 18u32, 100i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l21, host)?;
    'blk_5: {
        if s_i32_0 != 0 {
            l22 = 1i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 4usize)?;
            l23 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
            l24 = s_i32_0;
            ops::i32_store8(vm, 0, l24, 0u32, l22)?;
            ops::i32_store(vm, 0, l24, 4u32, l23)?;
            l25 = l24;
            return Ok(l25);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 24i32, host)?;
    l26 = s_i32_1;
    ops::i32_store(vm, 0, l26, 0u32, ops::i32_add(l26, 16i32))?;
    ops::i32_store(vm, 0, l26, 4u32, 8i32)?;
    ops::i32_store(vm, 0, l26, 8u32, 8i32)?;
    ops::i32_store(vm, 0, l26, 12u32, 1i32)?;
    vm.deduct_1(host)?;
    ops::i64_store(vm, 0, l26, 16u32, 7882797309790351988i64)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l26, host)?;
    'blk_6: {
        if s_i32_0 != 0 {
            l27 = 1i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 5usize)?;
            l28 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
            l29 = s_i32_0;
            ops::i32_store8(vm, 0, l29, 0u32, l27)?;
            ops::i32_store(vm, 0, l29, 4u32, l28)?;
            l30 = l29;
            return Ok(l30);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 23i32, host)?;
    l31 = s_i32_1;
    ops::i32_store(vm, 0, l31, 0u32, ops::i32_add(l31, 16i32))?;
    ops::i32_store(vm, 0, l31, 4u32, 7i32)?;
    ops::i32_store(vm, 0, l31, 8u32, 7i32)?;
    ops::i32_store(vm, 0, l31, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l31, 16u32, 119i32)?;
    ops::i32_store8(vm, 0, l31, 17u32, 114i32)?;
    ops::i32_store8(vm, 0, l31, 18u32, 97i32)?;
    ops::i32_store8(vm, 0, l31, 19u32, 112i32)?;
    ops::i32_store8(vm, 0, l31, 20u32, 65i32)?;
    ops::i32_store8(vm, 0, l31, 21u32, 100i32)?;
    ops::i32_store8(vm, 0, l31, 22u32, 100i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l31, host)?;
    'blk_7: {
        if s_i32_0 != 0 {
            l32 = 1i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 6usize)?;
            l33 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
            l34 = s_i32_0;
            ops::i32_store8(vm, 0, l34, 0u32, l32)?;
            ops::i32_store(vm, 0, l34, 4u32, l33)?;
            l35 = l34;
            return Ok(l35);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 23i32, host)?;
    l36 = s_i32_1;
    ops::i32_store(vm, 0, l36, 0u32, ops::i32_add(l36, 16i32))?;
    ops::i32_store(vm, 0, l36, 4u32, 7i32)?;
    ops::i32_store(vm, 0, l36, 8u32, 7i32)?;
    ops::i32_store(vm, 0, l36, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l36, 16u32, 119i32)?;
    ops::i32_store8(vm, 0, l36, 17u32, 114i32)?;
    ops::i32_store8(vm, 0, l36, 18u32, 97i32)?;
    ops::i32_store8(vm, 0, l36, 19u32, 112i32)?;
    ops::i32_store8(vm, 0, l36, 20u32, 83i32)?;
    ops::i32_store8(vm, 0, l36, 21u32, 117i32)?;
    ops::i32_store8(vm, 0, l36, 22u32, 98i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l36, host)?;
    'blk_8: {
        if s_i32_0 != 0 {
            l37 = 1i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 7usize)?;
            l38 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
            l39 = s_i32_0;
            ops::i32_store8(vm, 0, l39, 0u32, l37)?;
            ops::i32_store(vm, 0, l39, 4u32, l38)?;
            l40 = l39;
            return Ok(l40);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 23i32, host)?;
    l41 = s_i32_1;
    ops::i32_store(vm, 0, l41, 0u32, ops::i32_add(l41, 16i32))?;
    ops::i32_store(vm, 0, l41, 4u32, 7i32)?;
    ops::i32_store(vm, 0, l41, 8u32, 7i32)?;
    ops::i32_store(vm, 0, l41, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l41, 16u32, 119i32)?;
    ops::i32_store8(vm, 0, l41, 17u32, 114i32)?;
    ops::i32_store8(vm, 0, l41, 18u32, 97i32)?;
    ops::i32_store8(vm, 0, l41, 19u32, 112i32)?;
    ops::i32_store8(vm, 0, l41, 20u32, 77i32)?;
    ops::i32_store8(vm, 0, l41, 21u32, 117i32)?;
    ops::i32_store8(vm, 0, l41, 22u32, 108i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l41, host)?;
    'blk_9: {
        if s_i32_0 != 0 {
            l42 = 1i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 8usize)?;
            l43 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
            l44 = s_i32_0;
            ops::i32_store8(vm, 0, l44, 0u32, l42)?;
            ops::i32_store(vm, 0, l44, 4u32, l43)?;
            l45 = l44;
            return Ok(l45);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 22i32, host)?;
    l46 = s_i32_1;
    ops::i32_store(vm, 0, l46, 0u32, ops::i32_add(l46, 16i32))?;
    ops::i32_store(vm, 0, l46, 4u32, 6i32)?;
    ops::i32_store(vm, 0, l46, 8u32, 6i32)?;
    ops::i32_store(vm, 0, l46, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l46, 16u32, 98i32)?;
    ops::i32_store8(vm, 0, l46, 17u32, 105i32)?;
    ops::i32_store8(vm, 0, l46, 18u32, 116i32)?;
    ops::i32_store8(vm, 0, l46, 19u32, 65i32)?;
    ops::i32_store8(vm, 0, l46, 20u32, 110i32)?;
    ops::i32_store8(vm, 0, l46, 21u32, 100i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l46, host)?;
    'blk_10: {
        if s_i32_0 != 0 {
            l47 = 1i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 9usize)?;
            l48 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
            l49 = s_i32_0;
            ops::i32_store8(vm, 0, l49, 0u32, l47)?;
            ops::i32_store(vm, 0, l49, 4u32, l48)?;
            l50 = l49;
            return Ok(l50);
        } else {
        }
    }
    vm.deduct_1(host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 21i32, host)?;
    l51 = s_i32_1;
    ops::i32_store(vm, 0, l51, 0u32, ops::i32_add(l51, 16i32))?;
    ops::i32_store(vm, 0, l51, 4u32, 5i32)?;
    ops::i32_store(vm, 0, l51, 8u32, 5i32)?;
    ops::i32_store(vm, 0, l51, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l51, 16u32, 98i32)?;
    ops::i32_store8(vm, 0, l51, 17u32, 105i32)?;
    ops::i32_store8(vm, 0, l51, 18u32, 116i32)?;
    ops::i32_store8(vm, 0, l51, 19u32, 79i32)?;
    ops::i32_store8(vm, 0, l51, 20u32, 114i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l51, host)?;
    'blk_11: {
        if s_i32_0 != 0 {
            l52 = 1i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 10usize)?;
            l53 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
            l54 = s_i32_0;
            ops::i32_store8(vm, 0, l54, 0u32, l52)?;
            ops::i32_store(vm, 0, l54, 4u32, l53)?;
            l55 = l54;
            return Ok(l55);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 22i32, host)?;
    l56 = s_i32_1;
    ops::i32_store(vm, 0, l56, 0u32, ops::i32_add(l56, 16i32))?;
    ops::i32_store(vm, 0, l56, 4u32, 6i32)?;
    ops::i32_store(vm, 0, l56, 8u32, 6i32)?;
    ops::i32_store(vm, 0, l56, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l56, 16u32, 98i32)?;
    ops::i32_store8(vm, 0, l56, 17u32, 105i32)?;
    ops::i32_store8(vm, 0, l56, 18u32, 116i32)?;
    ops::i32_store8(vm, 0, l56, 19u32, 88i32)?;
    ops::i32_store8(vm, 0, l56, 20u32, 111i32)?;
    ops::i32_store8(vm, 0, l56, 21u32, 114i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l56, host)?;
    'blk_12: {
        if s_i32_0 != 0 {
            l57 = 1i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 11usize)?;
            l58 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
            l59 = s_i32_0;
            ops::i32_store8(vm, 0, l59, 0u32, l57)?;
            ops::i32_store(vm, 0, l59, 4u32, l58)?;
            l60 = l59;
            return Ok(l60);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 19i32, host)?;
    l61 = s_i32_1;
    ops::i32_store(vm, 0, l61, 0u32, ops::i32_add(l61, 16i32))?;
    ops::i32_store(vm, 0, l61, 4u32, 3i32)?;
    ops::i32_store(vm, 0, l61, 8u32, 3i32)?;
    ops::i32_store(vm, 0, l61, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l61, 16u32, 115i32)?;
    ops::i32_store8(vm, 0, l61, 17u32, 104i32)?;
    ops::i32_store8(vm, 0, l61, 18u32, 108i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l61, host)?;
    'blk_13: {
        if s_i32_0 != 0 {
            l62 = 1i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 12usize)?;
            l63 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
            l64 = s_i32_0;
            ops::i32_store8(vm, 0, l64, 0u32, l62)?;
            ops::i32_store(vm, 0, l64, 4u32, l63)?;
            l65 = l64;
            return Ok(l65);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 19i32, host)?;
    l66 = s_i32_1;
    ops::i32_store(vm, 0, l66, 0u32, ops::i32_add(l66, 16i32))?;
    ops::i32_store(vm, 0, l66, 4u32, 3i32)?;
    ops::i32_store(vm, 0, l66, 8u32, 3i32)?;
    ops::i32_store(vm, 0, l66, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l66, 16u32, 115i32)?;
    ops::i32_store8(vm, 0, l66, 17u32, 104i32)?;
    ops::i32_store8(vm, 0, l66, 18u32, 114i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l66, host)?;
    'blk_14: {
        if s_i32_0 != 0 {
            l67 = 1i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 13usize)?;
            l68 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
            l69 = s_i32_0;
            ops::i32_store8(vm, 0, l69, 0u32, l67)?;
            ops::i32_store(vm, 0, l69, 4u32, l68)?;
            l70 = l69;
            return Ok(l70);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
    l71 = s_i32_1;
    ops::i32_store(vm, 0, l71, 0u32, ops::i32_add(l71, 16i32))?;
    ops::i32_store(vm, 0, l71, 4u32, 4i32)?;
    ops::i32_store(vm, 0, l71, 8u32, 4i32)?;
    ops::i32_store(vm, 0, l71, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l71, 16u32, 114i32)?;
    ops::i32_store8(vm, 0, l71, 17u32, 111i32)?;
    ops::i32_store8(vm, 0, l71, 18u32, 116i32)?;
    ops::i32_store8(vm, 0, l71, 19u32, 108i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l71, host)?;
    'blk_15: {
        if s_i32_0 != 0 {
            l72 = 1i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 14usize)?;
            l73 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
            l74 = s_i32_0;
            ops::i32_store8(vm, 0, l74, 0u32, l72)?;
            ops::i32_store(vm, 0, l74, 4u32, l73)?;
            l75 = l74;
            return Ok(l75);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
    l76 = s_i32_1;
    vm.deduct_1(host)?;
    ops::i32_store(vm, 0, l76, 0u32, ops::i32_add(l76, 16i32))?;
    ops::i32_store(vm, 0, l76, 4u32, 4i32)?;
    ops::i32_store(vm, 0, l76, 8u32, 4i32)?;
    ops::i32_store(vm, 0, l76, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l76, 16u32, 114i32)?;
    ops::i32_store8(vm, 0, l76, 17u32, 111i32)?;
    ops::i32_store8(vm, 0, l76, 18u32, 116i32)?;
    ops::i32_store8(vm, 0, l76, 19u32, 114i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l76, host)?;
    'blk_16: {
        if s_i32_0 != 0 {
            l77 = 1i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 15usize)?;
            l78 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
            l79 = s_i32_0;
            ops::i32_store8(vm, 0, l79, 0u32, l77)?;
            ops::i32_store(vm, 0, l79, 4u32, l78)?;
            l80 = l79;
            return Ok(l80);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 19i32, host)?;
    l81 = s_i32_1;
    ops::i32_store(vm, 0, l81, 0u32, ops::i32_add(l81, 16i32))?;
    ops::i32_store(vm, 0, l81, 4u32, 3i32)?;
    ops::i32_store(vm, 0, l81, 8u32, 3i32)?;
    ops::i32_store(vm, 0, l81, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l81, 16u32, 97i32)?;
    ops::i32_store8(vm, 0, l81, 17u32, 110i32)?;
    ops::i32_store8(vm, 0, l81, 18u32, 100i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l81, host)?;
    'blk_17: {
        if s_i32_0 != 0 {
            l82 = 1i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 16usize)?;
            l83 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
            l84 = s_i32_0;
            ops::i32_store8(vm, 0, l84, 0u32, l82)?;
            ops::i32_store(vm, 0, l84, 4u32, l83)?;
            l85 = l84;
            return Ok(l85);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 18i32, host)?;
    l86 = s_i32_1;
    ops::i32_store(vm, 0, l86, 0u32, ops::i32_add(l86, 16i32))?;
    ops::i32_store(vm, 0, l86, 4u32, 2i32)?;
    ops::i32_store(vm, 0, l86, 8u32, 2i32)?;
    ops::i32_store(vm, 0, l86, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l86, 16u32, 111i32)?;
    ops::i32_store8(vm, 0, l86, 17u32, 114i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l86, host)?;
    'blk_18: {
        if s_i32_0 != 0 {
            l87 = 1i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 17usize)?;
            l88 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
            l89 = s_i32_0;
            ops::i32_store8(vm, 0, l89, 0u32, l87)?;
            ops::i32_store(vm, 0, l89, 4u32, l88)?;
            l90 = l89;
            return Ok(l90);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 18i32, host)?;
    l91 = s_i32_1;
    ops::i32_store(vm, 0, l91, 0u32, ops::i32_add(l91, 16i32))?;
    ops::i32_store(vm, 0, l91, 4u32, 2i32)?;
    ops::i32_store(vm, 0, l91, 8u32, 2i32)?;
    ops::i32_store(vm, 0, l91, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l91, 16u32, 101i32)?;
    ops::i32_store8(vm, 0, l91, 17u32, 113i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l91, host)?;
    'blk_19: {
        if s_i32_0 != 0 {
            l92 = 1i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 18usize)?;
            l93 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
            l94 = s_i32_0;
            ops::i32_store8(vm, 0, l94, 0u32, l92)?;
            ops::i32_store(vm, 0, l94, 4u32, l93)?;
            l95 = l94;
            return Ok(l95);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 18i32, host)?;
    l96 = s_i32_1;
    ops::i32_store(vm, 0, l96, 0u32, ops::i32_add(l96, 16i32))?;
    ops::i32_store(vm, 0, l96, 4u32, 2i32)?;
    ops::i32_store(vm, 0, l96, 8u32, 2i32)?;
    ops::i32_store(vm, 0, l96, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l96, 16u32, 110i32)?;
    ops::i32_store8(vm, 0, l96, 17u32, 101i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l96, host)?;
    'blk_20: {
        if s_i32_0 != 0 {
            l97 = 1i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 19usize)?;
            l98 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
            l99 = s_i32_0;
            ops::i32_store8(vm, 0, l99, 0u32, l97)?;
            ops::i32_store(vm, 0, l99, 4u32, l98)?;
            l100 = l99;
            return Ok(l100);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 18i32, host)?;
    l101 = s_i32_1;
    ops::i32_store(vm, 0, l101, 0u32, ops::i32_add(l101, 16i32))?;
    ops::i32_store(vm, 0, l101, 4u32, 2i32)?;
    ops::i32_store(vm, 0, l101, 8u32, 2i32)?;
    ops::i32_store(vm, 0, l101, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l101, 16u32, 108i32)?;
    ops::i32_store8(vm, 0, l101, 17u32, 116i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l101, host)?;
    'blk_21: {
        if s_i32_0 != 0 {
            l102 = 1i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 20usize)?;
            l103 = s_i32_0;
            vm.deduct_1(host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
            l104 = s_i32_0;
            ops::i32_store8(vm, 0, l104, 0u32, l102)?;
            ops::i32_store(vm, 0, l104, 4u32, l103)?;
            l105 = l104;
            return Ok(l105);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 18i32, host)?;
    l106 = s_i32_1;
    vm.deduct_1(host)?;
    ops::i32_store(vm, 0, l106, 0u32, ops::i32_add(l106, 16i32))?;
    ops::i32_store(vm, 0, l106, 4u32, 2i32)?;
    ops::i32_store(vm, 0, l106, 8u32, 2i32)?;
    ops::i32_store(vm, 0, l106, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l106, 16u32, 108i32)?;
    ops::i32_store8(vm, 0, l106, 17u32, 101i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l106, host)?;
    'blk_22: {
        if s_i32_0 != 0 {
            l107 = 1i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 21usize)?;
            l108 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
            l109 = s_i32_0;
            ops::i32_store8(vm, 0, l109, 0u32, l107)?;
            ops::i32_store(vm, 0, l109, 4u32, l108)?;
            l110 = l109;
            return Ok(l110);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 18i32, host)?;
    l111 = s_i32_1;
    ops::i32_store(vm, 0, l111, 0u32, ops::i32_add(l111, 16i32))?;
    ops::i32_store(vm, 0, l111, 4u32, 2i32)?;
    ops::i32_store(vm, 0, l111, 8u32, 2i32)?;
    ops::i32_store(vm, 0, l111, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l111, 16u32, 103i32)?;
    ops::i32_store8(vm, 0, l111, 17u32, 116i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l111, host)?;
    'blk_23: {
        if s_i32_0 != 0 {
            l112 = 1i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 22usize)?;
            l113 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
            l114 = s_i32_0;
            ops::i32_store8(vm, 0, l114, 0u32, l112)?;
            ops::i32_store(vm, 0, l114, 4u32, l113)?;
            l115 = l114;
            return Ok(l115);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 18i32, host)?;
    l116 = s_i32_1;
    ops::i32_store(vm, 0, l116, 0u32, ops::i32_add(l116, 16i32))?;
    ops::i32_store(vm, 0, l116, 4u32, 2i32)?;
    ops::i32_store(vm, 0, l116, 8u32, 2i32)?;
    ops::i32_store(vm, 0, l116, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l116, 16u32, 103i32)?;
    ops::i32_store8(vm, 0, l116, 17u32, 101i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l116, host)?;
    'blk_24: {
        if s_i32_0 != 0 {
            l117 = 1i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 23usize)?;
            l118 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
            l119 = s_i32_0;
            ops::i32_store8(vm, 0, l119, 0u32, l117)?;
            ops::i32_store(vm, 0, l119, 4u32, l118)?;
            l120 = l119;
            return Ok(l120);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 19i32, host)?;
    l121 = s_i32_1;
    ops::i32_store(vm, 0, l121, 0u32, ops::i32_add(l121, 16i32))?;
    ops::i32_store(vm, 0, l121, 4u32, 3i32)?;
    ops::i32_store(vm, 0, l121, 8u32, 3i32)?;
    ops::i32_store(vm, 0, l121, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l121, 16u32, 103i32)?;
    ops::i32_store8(vm, 0, l121, 17u32, 101i32)?;
    ops::i32_store8(vm, 0, l121, 18u32, 116i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l121, host)?;
    'blk_25: {
        if s_i32_0 != 0 {
            l122 = 1i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 24usize)?;
            l123 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
            l124 = s_i32_0;
            ops::i32_store8(vm, 0, l124, 0u32, l122)?;
            ops::i32_store(vm, 0, l124, 4u32, l123)?;
            l125 = l124;
            return Ok(l125);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 22i32, host)?;
    l126 = s_i32_1;
    ops::i32_store(vm, 0, l126, 0u32, ops::i32_add(l126, 16i32))?;
    ops::i32_store(vm, 0, l126, 4u32, 6i32)?;
    ops::i32_store(vm, 0, l126, 8u32, 6i32)?;
    ops::i32_store(vm, 0, l126, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l126, 16u32, 99i32)?;
    ops::i32_store8(vm, 0, l126, 17u32, 111i32)?;
    ops::i32_store8(vm, 0, l126, 18u32, 110i32)?;
    ops::i32_store8(vm, 0, l126, 19u32, 99i32)?;
    ops::i32_store8(vm, 0, l126, 20u32, 97i32)?;
    ops::i32_store8(vm, 0, l126, 21u32, 116i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l126, host)?;
    'blk_26: {
        if s_i32_0 != 0 {
            l127 = 1i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 25usize)?;
            l128 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
            l129 = s_i32_0;
            ops::i32_store8(vm, 0, l129, 0u32, l127)?;
            ops::i32_store(vm, 0, l129, 4u32, l128)?;
            l130 = l129;
            return Ok(l130);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 23i32, host)?;
    l131 = s_i32_1;
    ops::i32_store(vm, 0, l131, 0u32, ops::i32_add(l131, 16i32))?;
    ops::i32_store(vm, 0, l131, 4u32, 7i32)?;
    ops::i32_store(vm, 0, l131, 8u32, 7i32)?;
    ops::i32_store(vm, 0, l131, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l131, 16u32, 98i32)?;
    ops::i32_store8(vm, 0, l131, 17u32, 117i32)?;
    vm.deduct_1(host)?;
    ops::i32_store8(vm, 0, l131, 18u32, 102i32)?;
    ops::i32_store8(vm, 0, l131, 19u32, 70i32)?;
    ops::i32_store8(vm, 0, l131, 20u32, 105i32)?;
    ops::i32_store8(vm, 0, l131, 21u32, 108i32)?;
    ops::i32_store8(vm, 0, l131, 22u32, 108i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l131, host)?;
    'blk_27: {
        if s_i32_0 != 0 {
            l132 = 1i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 26usize)?;
            l133 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
            l134 = s_i32_0;
            ops::i32_store8(vm, 0, l134, 0u32, l132)?;
            ops::i32_store(vm, 0, l134, 4u32, l133)?;
            l135 = l134;
            return Ok(l135);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 23i32, host)?;
    l136 = s_i32_1;
    ops::i32_store(vm, 0, l136, 0u32, ops::i32_add(l136, 16i32))?;
    ops::i32_store(vm, 0, l136, 4u32, 7i32)?;
    ops::i32_store(vm, 0, l136, 8u32, 7i32)?;
    ops::i32_store(vm, 0, l136, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l136, 16u32, 98i32)?;
    ops::i32_store8(vm, 0, l136, 17u32, 117i32)?;
    ops::i32_store8(vm, 0, l136, 18u32, 102i32)?;
    ops::i32_store8(vm, 0, l136, 19u32, 80i32)?;
    ops::i32_store8(vm, 0, l136, 20u32, 117i32)?;
    ops::i32_store8(vm, 0, l136, 21u32, 115i32)?;
    ops::i32_store8(vm, 0, l136, 22u32, 104i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l136, host)?;
    'blk_28: {
        if s_i32_0 != 0 {
            l137 = 1i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 27usize)?;
            l138 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
            l139 = s_i32_0;
            ops::i32_store8(vm, 0, l139, 0u32, l137)?;
            ops::i32_store(vm, 0, l139, 4u32, l138)?;
            l140 = l139;
            return Ok(l140);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 25i32, host)?;
    l141 = s_i32_1;
    ops::i32_store(vm, 0, l141, 0u32, ops::i32_add(l141, 16i32))?;
    ops::i32_store(vm, 0, l141, 4u32, 9i32)?;
    ops::i32_store(vm, 0, l141, 8u32, 9i32)?;
    ops::i32_store(vm, 0, l141, 12u32, 1i32)?;
    ops::i64_store(vm, 0, l141, 16u32, 7954892376729089378i64)?;
    ops::i32_store8(vm, 0, l141, 24u32, 100i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l141, host)?;
    'blk_29: {
        if s_i32_0 != 0 {
            l142 = 1i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 28usize)?;
            l143 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
            l144 = s_i32_0;
            ops::i32_store8(vm, 0, l144, 0u32, l142)?;
            ops::i32_store(vm, 0, l144, 4u32, l143)?;
            l145 = l144;
            return Ok(l145);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 24i32, host)?;
    l146 = s_i32_1;
    ops::i32_store(vm, 0, l146, 0u32, ops::i32_add(l146, 16i32))?;
    ops::i32_store(vm, 0, l146, 4u32, 8i32)?;
    ops::i32_store(vm, 0, l146, 8u32, 8i32)?;
    ops::i32_store(vm, 0, l146, 12u32, 1i32)?;
    ops::i64_store(vm, 0, l146, 16u32, 8236925807318494837i64)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l146, host)?;
    'blk_30: {
        if s_i32_0 != 0 {
            l147 = 1i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 29usize)?;
            l148 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
            l149 = s_i32_0;
            ops::i32_store8(vm, 0, l149, 0u32, l147)?;
            ops::i32_store(vm, 0, l149, 4u32, l148)?;
            l150 = l149;
            return Ok(l150);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
    l151 = s_i32_1;
    ops::i32_store(vm, 0, l151, 0u32, ops::i32_add(l151, 16i32))?;
    ops::i32_store(vm, 0, l151, 4u32, 4i32)?;
    ops::i32_store(vm, 0, l151, 8u32, 4i32)?;
    ops::i32_store(vm, 0, l151, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l151, 16u32, 111i32)?;
    ops::i32_store8(vm, 0, l151, 17u32, 107i32)?;
    ops::i32_store8(vm, 0, l151, 18u32, 79i32)?;
    ops::i32_store8(vm, 0, l151, 19u32, 114i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l151, host)?;
    'blk_31: {
        if s_i32_0 != 0 {
            l152 = 1i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 30usize)?;
            l153 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
            l154 = s_i32_0;
            ops::i32_store8(vm, 0, l154, 0u32, l152)?;
            ops::i32_store(vm, 0, l154, 4u32, l153)?;
            l155 = l154;
            return Ok(l155);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 23i32, host)?;
    l156 = s_i32_1;
    ops::i32_store(vm, 0, l156, 0u32, ops::i32_add(l156, 16i32))?;
    ops::i32_store(vm, 0, l156, 4u32, 7i32)?;
    ops::i32_store(vm, 0, l156, 8u32, 7i32)?;
    ops::i32_store(vm, 0, l156, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l156, 16u32, 109i32)?;
    ops::i32_store8(vm, 0, l156, 17u32, 97i32)?;
    ops::i32_store8(vm, 0, l156, 18u32, 107i32)?;
    vm.deduct_1(host)?;
    ops::i32_store8(vm, 0, l156, 19u32, 101i32)?;
    ops::i32_store8(vm, 0, l156, 20u32, 82i32)?;
    ops::i32_store8(vm, 0, l156, 21u32, 97i32)?;
    ops::i32_store8(vm, 0, l156, 22u32, 116i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l156, host)?;
    'blk_32: {
        if s_i32_0 != 0 {
            l157 = 1i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 31usize)?;
            l158 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
            l159 = s_i32_0;
            ops::i32_store8(vm, 0, l159, 0u32, l157)?;
            ops::i32_store(vm, 0, l159, 4u32, l158)?;
            l160 = l159;
            return Ok(l160);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 23i32, host)?;
    l161 = s_i32_1;
    ops::i32_store(vm, 0, l161, 0u32, ops::i32_add(l161, 16i32))?;
    ops::i32_store(vm, 0, l161, 4u32, 7i32)?;
    ops::i32_store(vm, 0, l161, 8u32, 7i32)?;
    ops::i32_store(vm, 0, l161, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l161, 16u32, 101i32)?;
    ops::i32_store8(vm, 0, l161, 17u32, 120i32)?;
    ops::i32_store8(vm, 0, l161, 18u32, 112i32)?;
    ops::i32_store8(vm, 0, l161, 19u32, 108i32)?;
    ops::i32_store8(vm, 0, l161, 20u32, 111i32)?;
    ops::i32_store8(vm, 0, l161, 21u32, 100i32)?;
    ops::i32_store8(vm, 0, l161, 22u32, 101i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l161, host)?;
    'blk_33: {
        if s_i32_0 != 0 {
            l162 = 1i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 32usize)?;
            l163 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
            l164 = s_i32_0;
            ops::i32_store8(vm, 0, l164, 0u32, l162)?;
            ops::i32_store(vm, 0, l164, 4u32, l163)?;
            l165 = l164;
            return Ok(l165);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 23i32, host)?;
    l166 = s_i32_1;
    ops::i32_store(vm, 0, l166, 0u32, ops::i32_add(l166, 16i32))?;
    ops::i32_store(vm, 0, l166, 4u32, 7i32)?;
    ops::i32_store(vm, 0, l166, 8u32, 7i32)?;
    ops::i32_store(vm, 0, l166, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l166, 16u32, 105i32)?;
    ops::i32_store8(vm, 0, l166, 17u32, 109i32)?;
    ops::i32_store8(vm, 0, l166, 18u32, 112i32)?;
    ops::i32_store8(vm, 0, l166, 19u32, 108i32)?;
    ops::i32_store8(vm, 0, l166, 20u32, 111i32)?;
    ops::i32_store8(vm, 0, l166, 21u32, 100i32)?;
    ops::i32_store8(vm, 0, l166, 22u32, 101i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l166, host)?;
    'blk_34: {
        if s_i32_0 != 0 {
            l167 = 1i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 33usize)?;
            l168 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
            l169 = s_i32_0;
            ops::i32_store8(vm, 0, l169, 0u32, l167)?;
            ops::i32_store(vm, 0, l169, 4u32, l168)?;
            l170 = l169;
            return Ok(l170);
        } else {
        }
    }
    l171 = 0i32;
    l172 = 0i64;
    l173 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l174 = s_i32_0;
    ops::i64_store(vm, 0, l174, 0u32, l172)?;
    ops::i64_store(vm, 0, l174, 8u32, l173)?;
    l175 = l174;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
    l176 = s_i32_0;
    ops::i32_store8(vm, 0, l176, 0u32, l171)?;
    ops::i32_store(vm, 0, l176, 4u32, l175)?;
    l177 = l176;
    return Ok(l177);
    }

    #[inline(never)]
    pub fn f_a7caa037b710(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l12: i64 = 0i64;
    let mut l13: i64 = 0i64;
    let mut l14: i32 = 0i32;
    let mut l15: i32 = 0i32;
    let mut l16: i32 = 0i32;
    let mut l17: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 21i32, host)?;
    l1 = s_i32_1;
    ops::i32_store(vm, 0, l1, 0u32, ops::i32_add(l1, 16i32))?;
    ops::i32_store(vm, 0, l1, 4u32, 5i32)?;
    ops::i32_store(vm, 0, l1, 8u32, 5i32)?;
    ops::i32_store(vm, 0, l1, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l1, 16u32, 115i32)?;
    ops::i32_store8(vm, 0, l1, 17u32, 108i32)?;
    ops::i32_store8(vm, 0, l1, 18u32, 105i32)?;
    ops::i32_store8(vm, 0, l1, 19u32, 99i32)?;
    ops::i32_store8(vm, 0, l1, 20u32, 101i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l1, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l2 = 1i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
            l3 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
            l4 = s_i32_0;
            ops::i32_store8(vm, 0, l4, 0u32, l2)?;
            ops::i32_store(vm, 0, l4, 4u32, l3)?;
            l5 = l4;
            return Ok(l5);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 22i32, host)?;
    l6 = s_i32_1;
    ops::i32_store(vm, 0, l6, 0u32, ops::i32_add(l6, 16i32))?;
    ops::i32_store(vm, 0, l6, 4u32, 6i32)?;
    ops::i32_store(vm, 0, l6, 8u32, 6i32)?;
    ops::i32_store(vm, 0, l6, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l6, 16u32, 98i32)?;
    ops::i32_store8(vm, 0, l6, 17u32, 117i32)?;
    ops::i32_store8(vm, 0, l6, 18u32, 102i32)?;
    ops::i32_store8(vm, 0, l6, 19u32, 83i32)?;
    ops::i32_store8(vm, 0, l6, 20u32, 101i32)?;
    ops::i32_store8(vm, 0, l6, 21u32, 116i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l6, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            l7 = 1i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
            l8 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
            l9 = s_i32_0;
            ops::i32_store8(vm, 0, l9, 0u32, l7)?;
            ops::i32_store(vm, 0, l9, 4u32, l8)?;
            l10 = l9;
            return Ok(l10);
        } else {
        }
    }
    l11 = 0i32;
    l12 = 0i64;
    l13 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l14 = s_i32_0;
    ops::i64_store(vm, 0, l14, 0u32, l12)?;
    ops::i64_store(vm, 0, l14, 8u32, l13)?;
    l15 = l14;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
    l16 = s_i32_0;
    ops::i32_store8(vm, 0, l16, 0u32, l11)?;
    ops::i32_store(vm, 0, l16, 4u32, l15)?;
    l17 = l16;
    return Ok(l17);
    }

    #[inline(never)]
    pub fn f_001a0503ab97_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i64 = 0i64;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i64 = 0i64;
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
    let mut l19: i64 = 0i64;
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
    let mut l30: i64 = 0i64;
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
    let mut l43: i64 = 0i64;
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
    let mut l62: i32 = 0i32;
    let mut l63: i32 = 0i32;
    let mut l64: i32 = 0i32;
    let mut l65: i64 = 0i64;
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
    let mut l76: i32 = 0i32;
    let mut l77: i32 = 0i32;
    let mut l78: i32 = 0i32;
    let mut l79: i32 = 0i32;
    let mut l80: i32 = 0i32;
    let mut l81: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
    l2 = ops::i64_extend_i32_u(s_i32_0);
    'blk_1: {
        if ops::i64_eq(l2, 1i64) != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l0, host)?;
            l3 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l3, 0u32)?;
            'blk_2: {
                if ops::i32_eqz(s_i32_0) != 0 {
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l3, 4u32)?;
                    l4 = s_i32_0;
                    l5 = l1;
                    l6 = 0i64;
                    s_i32_1 = ops::i32_load(vm, 0, l5, 4u32)?;
                    'blk_3: {
                        if ops::i64_lt_u(l6, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                            l7 = 1i32;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l5, l6, host)?;
                            l8 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                            l9 = s_i32_0;
                            ops::i32_store8(vm, 0, l9, 0u32, l7)?;
                            ops::i32_store(vm, 0, l9, 4u32, l8)?;
                            s_i32_0 = l9;
                        } else {
                            l10 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l11 = s_i32_0;
                            ops::i32_store(vm, 0, l11, 0u32, ops::i32_add(l11, 16i32))?;
                            ops::i32_store(vm, 0, l11, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l11, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l11, 12u32, 1i32)?;
                            l12 = l11;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                            l13 = s_i32_0;
                            ops::i32_store8(vm, 0, l13, 0u32, l10)?;
                            ops::i32_store(vm, 0, l13, 4u32, l12)?;
                            s_i32_0 = l13;
                        }
                    }
                    l14 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l14, 0u32)?;
                    'blk_4: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l14, 4u32)?;
                            l15 = s_i32_0;
                            let __t0 = l4;
                            let __t1 = l15;
                            return dispatch.tail_step_p_i32_i32_ret_i32(c_map, 4usize, __t0, __t1);
                        } else {
                        }
                    }
                }
            }
        } else {
            'blk_5: {
                if ops::i64_eq(l2, 2i64) != 0 {
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l0, host)?;
                    l16 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l16, 0u32)?;
                    'blk_6: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                        } else {
                            s_i32_0 = ops::i32_load(vm, 0, l16, 4u32)?;
                            l17 = s_i32_0;
                            l18 = l1;
                            l19 = 0i64;
                            s_i32_1 = ops::i32_load(vm, 0, l18, 4u32)?;
                            'blk_7: {
                                if ops::i64_lt_u(l19, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                    l20 = 1i32;
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l18, l19, host)?;
                                    l21 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                                    l22 = s_i32_0;
                                    ops::i32_store8(vm, 0, l22, 0u32, l20)?;
                                    ops::i32_store(vm, 0, l22, 4u32, l21)?;
                                    s_i32_0 = l22;
                                } else {
                                    l23 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l24 = s_i32_0;
                                    ops::i32_store(vm, 0, l24, 0u32, ops::i32_add(l24, 16i32))?;
                                    ops::i32_store(vm, 0, l24, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l24, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l24, 12u32, 1i32)?;
                                    l25 = l24;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                                    l26 = s_i32_0;
                                    ops::i32_store8(vm, 0, l26, 0u32, l23)?;
                                    ops::i32_store(vm, 0, l26, 4u32, l25)?;
                                    s_i32_0 = l26;
                                }
                            }
                            l27 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l27, 0u32)?;
                            'blk_8: {
                                if ops::i32_eqz(s_i32_0) != 0 {
                                } else {
                                    s_i32_0 = ops::i32_load(vm, 0, l27, 4u32)?;
                                    l28 = s_i32_0;
                                    l29 = l1;
                                    l30 = 1i64;
                                    s_i32_1 = ops::i32_load(vm, 0, l29, 4u32)?;
                                    'blk_9: {
                                        if ops::i64_lt_u(l30, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                            l31 = 1i32;
                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l29, l30, host)?;
                                            l32 = s_i32_0;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                                            l33 = s_i32_0;
                                            ops::i32_store8(vm, 0, l33, 0u32, l31)?;
                                            ops::i32_store(vm, 0, l33, 4u32, l32)?;
                                            s_i32_0 = l33;
                                        } else {
                                            l34 = 0i32;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l35 = s_i32_0;
                                            ops::i32_store(vm, 0, l35, 0u32, ops::i32_add(l35, 16i32))?;
                                            ops::i32_store(vm, 0, l35, 4u32, 0i32)?;
                                            ops::i32_store(vm, 0, l35, 8u32, 0i32)?;
                                            ops::i32_store(vm, 0, l35, 12u32, 1i32)?;
                                            l36 = l35;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                                            l37 = s_i32_0;
                                            ops::i32_store8(vm, 0, l37, 0u32, l34)?;
                                            ops::i32_store(vm, 0, l37, 4u32, l36)?;
                                            s_i32_0 = l37;
                                        }
                                    }
                                    l38 = s_i32_0;
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l38, 0u32)?;
                                    'blk_10: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = ops::i32_load(vm, 0, l38, 4u32)?;
                                            l39 = s_i32_0;
                                            let __t2 = l17;
                                            let __t3 = l28;
                                            let __t4 = l39;
                                            return dispatch.tail_step_p_i32_i32_i32_ret_i32(c_map, 6usize, __t2, __t3, __t4);
                                        } else {
                                        }
                                    }
                                }
                            }
                        }
                    }
                } else {
                    'blk_11: {
                        if ops::i64_eq(l2, 3i64) != 0 {
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l0, host)?;
                            l40 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l40, 0u32)?;
                            'blk_12: {
                                if ops::i32_eqz(s_i32_0) != 0 {
                                } else {
                                    s_i32_0 = ops::i32_load(vm, 0, l40, 4u32)?;
                                    l41 = s_i32_0;
                                    l42 = l1;
                                    l43 = 0i64;
                                    s_i32_1 = ops::i32_load(vm, 0, l42, 4u32)?;
                                    'blk_13: {
                                        if ops::i64_lt_u(l43, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                            l44 = 1i32;
                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l42, l43, host)?;
                                            l45 = s_i32_0;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                                            l46 = s_i32_0;
                                            ops::i32_store8(vm, 0, l46, 0u32, l44)?;
                                            ops::i32_store(vm, 0, l46, 4u32, l45)?;
                                            s_i32_0 = l46;
                                        } else {
                                            l47 = 0i32;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l48 = s_i32_0;
                                            ops::i32_store(vm, 0, l48, 0u32, ops::i32_add(l48, 16i32))?;
                                            ops::i32_store(vm, 0, l48, 4u32, 0i32)?;
                                            ops::i32_store(vm, 0, l48, 8u32, 0i32)?;
                                            ops::i32_store(vm, 0, l48, 12u32, 1i32)?;
                                            l49 = l48;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                                            l50 = s_i32_0;
                                            ops::i32_store8(vm, 0, l50, 0u32, l47)?;
                                            ops::i32_store(vm, 0, l50, 4u32, l49)?;
                                            s_i32_0 = l50;
                                        }
                                    }
                                    l51 = s_i32_0;
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l51, 0u32)?;
                                    'blk_14: {
                                        if ops::i32_eqz(s_i32_0) != 0 {
                                        } else {
                                            s_i32_0 = ops::i32_load(vm, 0, l51, 4u32)?;
                                            l52 = s_i32_0;
                                            l53 = l1;
                                            l54 = 1i64;
                                            s_i32_1 = ops::i32_load(vm, 0, l53, 4u32)?;
                                            'blk_15: {
                                                if ops::i64_lt_u(l54, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                    l55 = 1i32;
                                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l53, l54, host)?;
                                                    l56 = s_i32_0;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                                                    l57 = s_i32_0;
                                                    ops::i32_store8(vm, 0, l57, 0u32, l55)?;
                                                    ops::i32_store(vm, 0, l57, 4u32, l56)?;
                                                    s_i32_0 = l57;
                                                } else {
                                                    l58 = 0i32;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                    l59 = s_i32_0;
                                                    ops::i32_store(vm, 0, l59, 0u32, ops::i32_add(l59, 16i32))?;
                                                    ops::i32_store(vm, 0, l59, 4u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l59, 8u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l59, 12u32, 1i32)?;
                                                    l60 = l59;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                                                    l61 = s_i32_0;
                                                    ops::i32_store8(vm, 0, l61, 0u32, l58)?;
                                                    ops::i32_store(vm, 0, l61, 4u32, l60)?;
                                                    s_i32_0 = l61;
                                                }
                                            }
                                            l62 = s_i32_0;
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l62, 0u32)?;
                                            'blk_16: {
                                                if ops::i32_eqz(s_i32_0) != 0 {
                                                } else {
                                                    s_i32_0 = ops::i32_load(vm, 0, l62, 4u32)?;
                                                    l63 = s_i32_0;
                                                    l64 = l1;
                                                    l65 = 2i64;
                                                    s_i32_1 = ops::i32_load(vm, 0, l64, 4u32)?;
                                                    'blk_17: {
                                                        if ops::i64_lt_u(l65, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                            l66 = 1i32;
                                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l64, l65, host)?;
                                                            l67 = s_i32_0;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                                                            l68 = s_i32_0;
                                                            ops::i32_store8(vm, 0, l68, 0u32, l66)?;
                                                            ops::i32_store(vm, 0, l68, 4u32, l67)?;
                                                            s_i32_0 = l68;
                                                        } else {
                                                            l69 = 0i32;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                            l70 = s_i32_0;
                                                            ops::i32_store(vm, 0, l70, 0u32, ops::i32_add(l70, 16i32))?;
                                                            ops::i32_store(vm, 0, l70, 4u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l70, 8u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l70, 12u32, 1i32)?;
                                                            l71 = l70;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                                                            l72 = s_i32_0;
                                                            ops::i32_store8(vm, 0, l72, 0u32, l69)?;
                                                            ops::i32_store(vm, 0, l72, 4u32, l71)?;
                                                            s_i32_0 = l72;
                                                        }
                                                    }
                                                    l73 = s_i32_0;
                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l73, 0u32)?;
                                                    'blk_18: {
                                                        if s_i32_0 != 0 {
                                                            s_i32_0 = ops::i32_load(vm, 0, l73, 4u32)?;
                                                            l74 = s_i32_0;
                                                            l75 = l41;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 20i32, host)?;
                                                            l76 = s_i32_0;
                                                            ops::i32_store(vm, 0, l76, 0u32, ops::i32_add(l76, 16i32))?;
                                                            ops::i32_store(vm, 0, l76, 4u32, 1i32)?;
                                                            ops::i32_store(vm, 0, l76, 8u32, 1i32)?;
                                                            ops::i32_store(vm, 0, l76, 12u32, 1i32)?;
                                                            ops::i32_store(vm, 0, l76, 16u32, l75)?;
                                                            l77 = l76;
                                                            l78 = l52;
                                                            l79 = l63;
                                                            l80 = l74;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 32i32, host)?;
                                                            l81 = s_i32_0;
                                                            ops::i32_store(vm, 0, l81, 0u32, ops::i32_add(l81, 16i32))?;
                                                            ops::i32_store(vm, 0, l81, 4u32, 4i32)?;
                                                            ops::i32_store(vm, 0, l81, 8u32, 4i32)?;
                                                            ops::i32_store(vm, 0, l81, 12u32, 1i32)?;
                                                            ops::i32_store(vm, 0, l81, 16u32, l77)?;
                                                            ops::i32_store(vm, 0, l81, 20u32, l78)?;
                                                            ops::i32_store(vm, 0, l81, 24u32, l79)?;
                                                            ops::i32_store(vm, 0, l81, 28u32, l80)?;
                                                            let __t5 = l81;
                                                            return dispatch.tail_step_p_i32_ret_i32(c_map, 8usize, __t5);
                                                        } else {
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        } else {
                        }
                    }
                }
            }
        }
    }
    let __t6 = l0;
    let __t7 = l1;
    return dispatch.tail_step_p_i32_i32_ret_i32(c_map, 9usize, __t6, __t7);
    }

    #[inline(never)]
    pub fn f_001a0503ab97(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_001a0503ab97_step(vm, dispatch, g_map, c_map, p0, p1, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_3a2e292cd9b5(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l4 = l0;
    l5 = l1;
    l6 = l2;
    l7 = l3;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
    l8 = s_i32_0;
    ops::i32_store8(vm, 0, l8, 0u32, l4)?;
    ops::i32_store(vm, 0, l8, 4u32, l5)?;
    ops::i32_store8(vm, 0, l8, 8u32, l6)?;
    ops::i32_store8(vm, 0, l8, 9u32, l7)?;
    l9 = l8;
    return Ok(l9);
    }

    #[inline(never)]
    pub fn f_cd5eff19aa87_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i64 = 0i64;
    let mut l3: i64 = 0i64;
    let mut l4: i32 = 0i32;
    let mut l5: i64 = 0i64;
    let mut l6: i64 = 0i64;
    let mut l7: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l1 = l0;
    s_i32_0 = ops::i32_load(vm, 0, l1, 0u32)?;
    'blk_1: {
        if ops::i32_eq(s_i32_0, 67i32) != 0 {
            l2 = 1114112i64;
            l3 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l4 = s_i32_1;
            ops::i64_store(vm, 0, l4, 0u32, l2)?;
            ops::i64_store(vm, 0, l4, 8u32, l3)?;
            let __t0 = 1i32;
            let __t1 = l4;
            let __t2 = 0i32;
            let __t3 = 1i32;
            return dispatch.tail_step_p_i32_i32_i32_i32_ret_i32(c_map, 2usize, __t0, __t1, __t2, __t3);
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l1, 0u32)?;
            'blk_2: {
                if ops::i32_eq(s_i32_0, 60i32) != 0 {
                    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
                    let __t4 = 2i32;
                    let __t5 = s_i32_1;
                    let __t6 = 0i32;
                    let __t7 = 0i32;
                    return dispatch.tail_step_p_i32_i32_i32_i32_ret_i32(c_map, 2usize, __t4, __t5, __t6, __t7);
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l1, 0u32)?;
                    'blk_3: {
                        if ops::i32_eq(s_i32_0, 59i32) != 0 {
                            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
                            let __t8 = 3i32;
                            let __t9 = s_i32_1;
                            let __t10 = 0i32;
                            let __t11 = 0i32;
                            return dispatch.tail_step_p_i32_i32_i32_i32_ret_i32(c_map, 2usize, __t8, __t9, __t10, __t11);
                        } else {
                            s_i32_0 = ops::i32_load(vm, 0, l1, 0u32)?;
                            'blk_4: {
                                if ops::i32_eq(s_i32_0, 43i32) != 0 {
                                    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
                                    let __t12 = 4i32;
                                    let __t13 = s_i32_1;
                                    let __t14 = 0i32;
                                    let __t15 = 0i32;
                                    return dispatch.tail_step_p_i32_i32_i32_i32_ret_i32(c_map, 2usize, __t12, __t13, __t14, __t15);
                                } else {
                                    s_i32_0 = ops::i32_load(vm, 0, l1, 0u32)?;
                                    'blk_5: {
                                        if ops::i32_eq(s_i32_0, 44i32) != 0 {
                                            s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
                                            let __t16 = 4i32;
                                            let __t17 = s_i32_1;
                                            let __t18 = 0i32;
                                            let __t19 = 0i32;
                                            return dispatch.tail_step_p_i32_i32_i32_i32_ret_i32(c_map, 2usize, __t16, __t17, __t18, __t19);
                                        } else {
                                            s_i32_0 = ops::i32_load(vm, 0, l1, 0u32)?;
                                            'blk_6: {
                                                if ops::i32_eq(s_i32_0, 45i32) != 0 {
                                                    s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
                                                    let __t20 = 4i32;
                                                    let __t21 = s_i32_1;
                                                    let __t22 = 0i32;
                                                    let __t23 = 0i32;
                                                    return dispatch.tail_step_p_i32_i32_i32_i32_ret_i32(c_map, 2usize, __t20, __t21, __t22, __t23);
                                                } else {
                                                    s_i32_0 = ops::i32_load(vm, 0, l1, 0u32)?;
                                                    'blk_7: {
                                                        if ops::i32_eq(s_i32_0, 46i32) != 0 {
                                                            s_i32_1 = vm.get_mapped_i32(g_map, 5usize)?;
                                                            let __t24 = 4i32;
                                                            let __t25 = s_i32_1;
                                                            let __t26 = 0i32;
                                                            let __t27 = 0i32;
                                                            return dispatch.tail_step_p_i32_i32_i32_i32_ret_i32(c_map, 2usize, __t24, __t25, __t26, __t27);
                                                        } else {
                                                            s_i32_0 = ops::i32_load(vm, 0, l1, 0u32)?;
                                                            'blk_8: {
                                                                if ops::i32_eq(s_i32_0, 47i32) != 0 {
                                                                    s_i32_1 = vm.get_mapped_i32(g_map, 6usize)?;
                                                                    let __t28 = 4i32;
                                                                    let __t29 = s_i32_1;
                                                                    let __t30 = 0i32;
                                                                    let __t31 = 0i32;
                                                                    return dispatch.tail_step_p_i32_i32_i32_i32_ret_i32(c_map, 2usize, __t28, __t29, __t30, __t31);
                                                                } else {
                                                                    s_i32_0 = ops::i32_load(vm, 0, l1, 0u32)?;
                                                                    'blk_9: {
                                                                        if ops::i32_eq(s_i32_0, 48i32) != 0 {
                                                                            s_i32_1 = vm.get_mapped_i32(g_map, 7usize)?;
                                                                            let __t32 = 4i32;
                                                                            let __t33 = s_i32_1;
                                                                            let __t34 = 0i32;
                                                                            let __t35 = 0i32;
                                                                            return dispatch.tail_step_p_i32_i32_i32_i32_ret_i32(c_map, 2usize, __t32, __t33, __t34, __t35);
                                                                        } else {
                                                                            s_i32_0 = ops::i32_load(vm, 0, l1, 0u32)?;
                                                                            'blk_10: {
                                                                                if ops::i32_eq(s_i32_0, 62i32) != 0 {
                                                                                    s_i32_1 = vm.get_mapped_i32(g_map, 8usize)?;
                                                                                    let __t36 = 5i32;
                                                                                    let __t37 = s_i32_1;
                                                                                    let __t38 = 0i32;
                                                                                    let __t39 = 0i32;
                                                                                    return dispatch.tail_step_p_i32_i32_i32_i32_ret_i32(c_map, 2usize, __t36, __t37, __t38, __t39);
                                                                                } else {
                                                                                    s_i32_0 = ops::i32_load(vm, 0, l1, 0u32)?;
                                                                                    'blk_11: {
                                                                                        if ops::i32_eq(s_i32_0, 63i32) != 0 {
                                                                                            s_i32_1 = vm.get_mapped_i32(g_map, 9usize)?;
                                                                                            let __t40 = 6i32;
                                                                                            let __t41 = s_i32_1;
                                                                                            let __t42 = 0i32;
                                                                                            let __t43 = 0i32;
                                                                                            return dispatch.tail_step_p_i32_i32_i32_i32_ret_i32(c_map, 2usize, __t40, __t41, __t42, __t43);
                                                                                        } else {
                                                                                            s_i32_0 = ops::i32_load(vm, 0, l1, 0u32)?;
                                                                                            'blk_12: {
                                                                                                if ops::i32_eq(s_i32_0, 64i32) != 0 {
                                                                                                    s_i32_1 = vm.get_mapped_i32(g_map, 10usize)?;
                                                                                                    let __t44 = 7i32;
                                                                                                    let __t45 = s_i32_1;
                                                                                                    let __t46 = 0i32;
                                                                                                    let __t47 = 0i32;
                                                                                                    return dispatch.tail_step_p_i32_i32_i32_i32_ret_i32(c_map, 2usize, __t44, __t45, __t46, __t47);
                                                                                                } else {
                                                                                                    s_i32_0 = ops::i32_load(vm, 0, l1, 0u32)?;
                                                                                                    'blk_13: {
                                                                                                        if ops::i32_eq(s_i32_0, 49i32) != 0 {
                                                                                                            s_i32_1 = vm.get_mapped_i32(g_map, 11usize)?;
                                                                                                            let __t48 = 8i32;
                                                                                                            let __t49 = s_i32_1;
                                                                                                            let __t50 = 0i32;
                                                                                                            let __t51 = 0i32;
                                                                                                            return dispatch.tail_step_p_i32_i32_i32_i32_ret_i32(c_map, 2usize, __t48, __t49, __t50, __t51);
                                                                                                        } else {
                                                                                                            s_i32_0 = ops::i32_load(vm, 0, l1, 0u32)?;
                                                                                                            'blk_14: {
                                                                                                                if ops::i32_eq(s_i32_0, 50i32) != 0 {
                                                                                                                    s_i32_1 = vm.get_mapped_i32(g_map, 11usize)?;
                                                                                                                    let __t52 = 8i32;
                                                                                                                    let __t53 = s_i32_1;
                                                                                                                    let __t54 = 1i32;
                                                                                                                    let __t55 = 0i32;
                                                                                                                    return dispatch.tail_step_p_i32_i32_i32_i32_ret_i32(c_map, 2usize, __t52, __t53, __t54, __t55);
                                                                                                                } else {
                                                                                                                    s_i32_0 = ops::i32_load(vm, 0, l1, 0u32)?;
                                                                                                                    'blk_15: {
                                                                                                                        if ops::i32_eq(s_i32_0, 51i32) != 0 {
                                                                                                                            s_i32_1 = vm.get_mapped_i32(g_map, 12usize)?;
                                                                                                                            let __t56 = 8i32;
                                                                                                                            let __t57 = s_i32_1;
                                                                                                                            let __t58 = 0i32;
                                                                                                                            let __t59 = 0i32;
                                                                                                                            return dispatch.tail_step_p_i32_i32_i32_i32_ret_i32(c_map, 2usize, __t56, __t57, __t58, __t59);
                                                                                                                        } else {
                                                                                                                            s_i32_0 = ops::i32_load(vm, 0, l1, 0u32)?;
                                                                                                                            'blk_16: {
                                                                                                                                if ops::i32_eq(s_i32_0, 52i32) != 0 {
                                                                                                                                    s_i32_1 = vm.get_mapped_i32(g_map, 12usize)?;
                                                                                                                                    let __t60 = 8i32;
                                                                                                                                    let __t61 = s_i32_1;
                                                                                                                                    let __t62 = 1i32;
                                                                                                                                    let __t63 = 0i32;
                                                                                                                                    return dispatch.tail_step_p_i32_i32_i32_i32_ret_i32(c_map, 2usize, __t60, __t61, __t62, __t63);
                                                                                                                                } else {
                                                                                                                                    s_i32_0 = ops::i32_load(vm, 0, l1, 0u32)?;
                                                                                                                                    'blk_17: {
                                                                                                                                        if ops::i32_eq(s_i32_0, 33i32) != 0 {
                                                                                                                                            s_i32_1 = vm.get_mapped_i32(g_map, 13usize)?;
                                                                                                                                            let __t64 = 8i32;
                                                                                                                                            let __t65 = s_i32_1;
                                                                                                                                            let __t66 = 0i32;
                                                                                                                                            let __t67 = 0i32;
                                                                                                                                            return dispatch.tail_step_p_i32_i32_i32_i32_ret_i32(c_map, 2usize, __t64, __t65, __t66, __t67);
                                                                                                                                        } else {
                                                                                                                                            s_i32_0 = ops::i32_load(vm, 0, l1, 0u32)?;
                                                                                                                                            'blk_18: {
                                                                                                                                                if ops::i32_eq(s_i32_0, 54i32) != 0 {
                                                                                                                                                    s_i32_1 = vm.get_mapped_i32(g_map, 14usize)?;
                                                                                                                                                    let __t68 = 9i32;
                                                                                                                                                    let __t69 = s_i32_1;
                                                                                                                                                    let __t70 = 0i32;
                                                                                                                                                    let __t71 = 0i32;
                                                                                                                                                    return dispatch.tail_step_p_i32_i32_i32_i32_ret_i32(c_map, 2usize, __t68, __t69, __t70, __t71);
                                                                                                                                                } else {
                                                                                                                                                    s_i32_0 = ops::i32_load(vm, 0, l1, 0u32)?;
                                                                                                                                                    'blk_19: {
                                                                                                                                                        if ops::i32_eq(s_i32_0, 55i32) != 0 {
                                                                                                                                                            s_i32_1 = vm.get_mapped_i32(g_map, 14usize)?;
                                                                                                                                                            let __t72 = 9i32;
                                                                                                                                                            let __t73 = s_i32_1;
                                                                                                                                                            let __t74 = 1i32;
                                                                                                                                                            let __t75 = 0i32;
                                                                                                                                                            return dispatch.tail_step_p_i32_i32_i32_i32_ret_i32(c_map, 2usize, __t72, __t73, __t74, __t75);
                                                                                                                                                        } else {
                                                                                                                                                            s_i32_0 = ops::i32_load(vm, 0, l1, 0u32)?;
                                                                                                                                                            'blk_20: {
                                                                                                                                                                if ops::i32_eq(s_i32_0, 39i32) != 0 {
                                                                                                                                                                    s_i32_1 = vm.get_mapped_i32(g_map, 15usize)?;
                                                                                                                                                                    let __t76 = 9i32;
                                                                                                                                                                    let __t77 = s_i32_1;
                                                                                                                                                                    let __t78 = 0i32;
                                                                                                                                                                    let __t79 = 0i32;
                                                                                                                                                                    return dispatch.tail_step_p_i32_i32_i32_i32_ret_i32(c_map, 2usize, __t76, __t77, __t78, __t79);
                                                                                                                                                                } else {
                                                                                                                                                                    s_i32_0 = ops::i32_load(vm, 0, l1, 0u32)?;
                                                                                                                                                                    'blk_21: {
                                                                                                                                                                        if ops::i32_eq(s_i32_0, 40i32) != 0 {
                                                                                                                                                                            s_i32_1 = vm.get_mapped_i32(g_map, 15usize)?;
                                                                                                                                                                            let __t80 = 9i32;
                                                                                                                                                                            let __t81 = s_i32_1;
                                                                                                                                                                            let __t82 = 1i32;
                                                                                                                                                                            let __t83 = 0i32;
                                                                                                                                                                            return dispatch.tail_step_p_i32_i32_i32_i32_ret_i32(c_map, 2usize, __t80, __t81, __t82, __t83);
                                                                                                                                                                        } else {
                                                                                                                                                                            s_i32_0 = ops::i32_load(vm, 0, l1, 0u32)?;
                                                                                                                                                                            'blk_22: {
                                                                                                                                                                                if ops::i32_eq(s_i32_0, 56i32) != 0 {
                                                                                                                                                                                    s_i32_1 = vm.get_mapped_i32(g_map, 16usize)?;
                                                                                                                                                                                    let __t84 = 9i32;
                                                                                                                                                                                    let __t85 = s_i32_1;
                                                                                                                                                                                    let __t86 = 0i32;
                                                                                                                                                                                    let __t87 = 0i32;
                                                                                                                                                                                    return dispatch.tail_step_p_i32_i32_i32_i32_ret_i32(c_map, 2usize, __t84, __t85, __t86, __t87);
                                                                                                                                                                                } else {
                                                                                                                                                                                    s_i32_0 = ops::i32_load(vm, 0, l1, 0u32)?;
                                                                                                                                                                                    'blk_23: {
                                                                                                                                                                                        if ops::i32_eq(s_i32_0, 57i32) != 0 {
                                                                                                                                                                                            s_i32_1 = vm.get_mapped_i32(g_map, 16usize)?;
                                                                                                                                                                                            let __t88 = 9i32;
                                                                                                                                                                                            let __t89 = s_i32_1;
                                                                                                                                                                                            let __t90 = 1i32;
                                                                                                                                                                                            let __t91 = 0i32;
                                                                                                                                                                                            return dispatch.tail_step_p_i32_i32_i32_i32_ret_i32(c_map, 2usize, __t88, __t89, __t90, __t91);
                                                                                                                                                                                        } else {
                                                                                                                                                                                            l5 = 1114112i64;
                                                                                                                                                                                            l6 = 0i64;
                                                                                                                                                                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                                                                                                                                                            l7 = s_i32_1;
                                                                                                                                                                                            ops::i64_store(vm, 0, l7, 0u32, l5)?;
                                                                                                                                                                                            ops::i64_store(vm, 0, l7, 8u32, l6)?;
                                                                                                                                                                                            let __t92 = 0i32;
                                                                                                                                                                                            let __t93 = l7;
                                                                                                                                                                                            let __t94 = 0i32;
                                                                                                                                                                                            let __t95 = 0i32;
                                                                                                                                                                                            return dispatch.tail_step_p_i32_i32_i32_i32_ret_i32(c_map, 2usize, __t92, __t93, __t94, __t95);
                                                                                                                                                                                        }
                                                                                                                                                                                    }
                                                                                                                                                                                    return Err(WasmTrap::Unreachable);
                                                                                                                                                                                }
                                                                                                                                                                            }
                                                                                                                                                                            return Err(WasmTrap::Unreachable);
                                                                                                                                                                        }
                                                                                                                                                                    }
                                                                                                                                                                    return Err(WasmTrap::Unreachable);
                                                                                                                                                                }
                                                                                                                                                            }
                                                                                                                                                            return Err(WasmTrap::Unreachable);
                                                                                                                                                        }
                                                                                                                                                    }
                                                                                                                                                    return Err(WasmTrap::Unreachable);
                                                                                                                                                }
                                                                                                                                            }
                                                                                                                                            return Err(WasmTrap::Unreachable);
                                                                                                                                        }
                                                                                                                                    }
                                                                                                                                    return Err(WasmTrap::Unreachable);
                                                                                                                                }
                                                                                                                            }
                                                                                                                            return Err(WasmTrap::Unreachable);
                                                                                                                        }
                                                                                                                    }
                                                                                                                    return Err(WasmTrap::Unreachable);
                                                                                                                }
                                                                                                            }
                                                                                                            return Err(WasmTrap::Unreachable);
                                                                                                        }
                                                                                                    }
                                                                                                    return Err(WasmTrap::Unreachable);
                                                                                                }
                                                                                            }
                                                                                            return Err(WasmTrap::Unreachable);
                                                                                        }
                                                                                    }
                                                                                    return Err(WasmTrap::Unreachable);
                                                                                }
                                                                            }
                                                                            return Err(WasmTrap::Unreachable);
                                                                        }
                                                                    }
                                                                    return Err(WasmTrap::Unreachable);
                                                                }
                                                            }
                                                            return Err(WasmTrap::Unreachable);
                                                        }
                                                    }
                                                    return Err(WasmTrap::Unreachable);
                                                }
                                            }
                                            return Err(WasmTrap::Unreachable);
                                        }
                                    }
                                    return Err(WasmTrap::Unreachable);
                                }
                            }
                            return Err(WasmTrap::Unreachable);
                        }
                    }
                    return Err(WasmTrap::Unreachable);
                }
            }
            return Err(WasmTrap::Unreachable);
        }
    }
    return Err(WasmTrap::Unreachable);
    }

    #[inline(never)]
    pub fn f_cd5eff19aa87(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_cd5eff19aa87_step(vm, dispatch, g_map, c_map, p0, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_cc074d520fdc_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, l1, l2, host)?;
    l3 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l0, 8u32)?;
    'blk_1: {
        if s_i32_0 != 0 {
            let __t0 = l3;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 2usize, __t0);
        } else {
            s_i32_0 = l3;
        }
    }
    l4 = s_i32_0;
    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l4));
    }

    #[inline(never)]
    pub fn f_cc074d520fdc(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_cc074d520fdc_step(vm, dispatch, g_map, c_map, p0, p1, p2, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_d3d738340f30(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i64 = 0i64;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut l10: i64 = 0i64;
    let mut l11: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l2 = 0i32;
    l3 = l0;
    l4 = l1;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l5 = s_i32_0;
    ops::i32_store(vm, 0, l5, 0u32, l3)?;
    ops::i64_store(vm, 0, l5, 8u32, l4)?;
    l6 = l5;
    l7 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 4i32, host)?;
    l8 = s_i32_0;
    ops::i32_store(vm, 0, l8, 0u32, l7)?;
    l9 = l8;
    l10 = 0i64;
    l11 = 0i64;
    l12 = 0i32;
    l13 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 24i32, host)?;
    l14 = s_i32_0;
    ops::i64_store(vm, 0, l14, 0u32, l10)?;
    ops::i64_store(vm, 0, l14, 8u32, l11)?;
    ops::i32_store(vm, 0, l14, 16u32, l12)?;
    ops::i32_store(vm, 0, l14, 20u32, l13)?;
    l15 = l14;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l16 = s_i32_0;
    ops::i32_store(vm, 0, l16, 0u32, ops::i32_add(l16, 16i32))?;
    ops::i32_store(vm, 0, l16, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l16, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l16, 12u32, 1i32)?;
    l17 = l16;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
    l18 = s_i32_0;
    ops::i32_store(vm, 0, l18, 0u32, l9)?;
    ops::i32_store(vm, 0, l18, 4u32, l15)?;
    ops::i32_store(vm, 0, l18, 8u32, l17)?;
    l19 = l18;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
    l20 = s_i32_0;
    ops::i32_store(vm, 0, l20, 0u32, l2)?;
    ops::i32_store(vm, 0, l20, 4u32, l6)?;
    ops::i32_store(vm, 0, l20, 8u32, l19)?;
    l21 = l20;
    return Ok(l21);
    }

    #[inline(never)]
    pub fn f_161afcad7379(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = 0i64;
    let mut l3: i32 = 0i32;
    let mut l4: i64 = 0i64;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, l1, host)?;
    l2 = s_i64_0;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l2, host)?;
    l3 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l3, 0u32)?;
    'blk_1: {
        if ops::i32_eq(s_i32_0, 30i32) != 0 {
            s_i64_0 = ops::i64_add(l2, 1i64);
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l3, 0u32)?;
            'blk_2: {
                if ops::i32_eq(s_i32_0, 31i32) != 0 {
                    s_i64_0 = ops::i64_add(l2, 1i64);
                } else {
                    s_i64_0 = l2;
                }
            }
        }
    }
    l4 = s_i64_0;
    return Ok(l4);
    }

    #[inline(never)]
    pub fn f_f0c9b60aa00a_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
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
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l0, host)?;
    l2 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l2, 0u32)?;
    'blk_1: {
        if ops::i32_eq(s_i32_0, 1i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l2, 8u32)?;
            l3 = s_i32_0;
            l4 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l5 = s_i32_0;
            ops::i32_store(vm, 0, l5, 0u32, ops::i32_add(l5, 16i32))?;
            ops::i32_store(vm, 0, l5, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l5, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l5, 12u32, 1i32)?;
            l6 = l5;
            l7 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l8 = s_i32_0;
            ops::i32_store(vm, 0, l8, 0u32, l6)?;
            ops::i64_store(vm, 0, l8, 8u32, l7)?;
            l9 = l8;
            l10 = l3;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l11 = s_i32_0;
            ops::i32_store(vm, 0, l11, 0u32, l4)?;
            ops::i32_store(vm, 0, l11, 4u32, l9)?;
            ops::i32_store(vm, 0, l11, 8u32, l10)?;
            s_i32_0 = l11;
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l2, 4u32)?;
            l12 = s_i32_0;
            let __t0 = l12;
            let __t1 = 0i64;
            let __t2 = l1;
            return dispatch.tail_step_p_i32_i64_i32_ret_i32(c_map, 3usize, __t0, __t1, __t2);
        }
    }
    l13 = s_i32_0;
    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l13));
    }

    #[inline(never)]
    pub fn f_f0c9b60aa00a(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_f0c9b60aa00a_step(vm, dispatch, g_map, c_map, p0, p1, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_228a1eae37e5_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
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
    let mut l21: i32 = 0i32;
    let mut l22: i64 = 0i64;
    let mut l23: i32 = 0i32;
    let mut l24: i32 = 0i32;
    let mut l25: i32 = 0i32;
    let mut l26: i32 = 0i32;
    let mut l27: i32 = 0i32;
    let mut l28: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, ops::i64_extend_i32_u(s_i32_0), host)?;
    l3 = s_i32_0;
    l4 = l0;
    s_i32_0 = ops::i32_load(vm, 0, l4, 0u32)?;
    l5 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l4, 4u32)?;
    l6 = s_i32_0;
    l7 = 0i32;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l7, l6) != 0 {
                break 'blk_1;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l5, ops::i32_mul(l7, 4i32)), 0u32)?;
            l8 = s_i32_0;
            'blk_3: {
                l9 = l8;
                s_i32_0 = ops::i32_load(vm, 0, l9, 0u32)?;
                'blk_4: {
                    if ops::i32_eq(s_i32_0, 0i32) != 0 {
                        s_i32_0 = ops::i32_load(vm, 0, l9, 4u32)?;
                        l10 = s_i32_0;
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l3, l10, host)?;
                    } else {
                        s_i32_0 = ops::i32_load(vm, 0, l9, 0u32)?;
                        'blk_5: {
                            if ops::i32_eq(s_i32_0, 1i32) != 0 {
                                s_i32_0 = ops::i32_load(vm, 0, l9, 8u32)?;
                                l11 = s_i32_0;
                                l12 = 0i32;
                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                l13 = s_i32_1;
                                ops::i32_store(vm, 0, l13, 0u32, ops::i32_add(l13, 16i32))?;
                                ops::i32_store(vm, 0, l13, 4u32, 0i32)?;
                                ops::i32_store(vm, 0, l13, 8u32, 0i32)?;
                                ops::i32_store(vm, 0, l13, 12u32, 1i32)?;
                                l14 = l13;
                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                                l15 = s_i32_1;
                                ops::i32_store8(vm, 0, l15, 0u32, l12)?;
                                ops::i32_store(vm, 0, l15, 4u32, l14)?;
                                s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l15, l11, host)?;
                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l3, s_i32_1, host)?;
                            } else {
                                s_i32_0 = ops::i32_load(vm, 0, l9, 12u32)?;
                                l16 = s_i32_0;
                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l16, l2, host)?;
                                l17 = s_i32_0;
                                s_i32_0 = ops::i32_load(vm, 0, l17, 0u32)?;
                                'blk_6: {
                                    if ops::i32_eq(s_i32_0, 1i32) != 0 {
                                        s_i32_0 = ops::i32_load(vm, 0, l17, 8u32)?;
                                        l18 = s_i32_0;
                                        l19 = 1i32;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                        l20 = s_i32_0;
                                        ops::i32_store(vm, 0, l20, 0u32, ops::i32_add(l20, 16i32))?;
                                        ops::i32_store(vm, 0, l20, 4u32, 0i32)?;
                                        ops::i32_store(vm, 0, l20, 8u32, 0i32)?;
                                        ops::i32_store(vm, 0, l20, 12u32, 1i32)?;
                                        l21 = l20;
                                        l22 = 0i64;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                        l23 = s_i32_0;
                                        ops::i32_store(vm, 0, l23, 0u32, l21)?;
                                        ops::i64_store(vm, 0, l23, 8u32, l22)?;
                                        l24 = l23;
                                        l25 = l18;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                                        l26 = s_i32_0;
                                        ops::i32_store(vm, 0, l26, 0u32, l19)?;
                                        ops::i32_store(vm, 0, l26, 4u32, l24)?;
                                        ops::i32_store(vm, 0, l26, 8u32, l25)?;
                                        l27 = l26;
                                        return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l27));
                                    } else {
                                        s_i32_0 = ops::i32_load(vm, 0, l17, 4u32)?;
                                        l28 = s_i32_0;
                                        s_i32_1 = ops::i32_load(vm, 0, l28, 0u32)?;
                                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l3, s_i32_1, host)?;
                                    }
                                }
                            }
                        }
                    }
                }
            }
            l7 = ops::i32_add(l7, 1i32);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l3, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, s_i32_0, host)?;
    let __t0 = s_i32_0;
    let __t1 = l1;
    return dispatch.tail_step_p_i32_i64_ret_i32(c_map, 8usize, __t0, __t1);
    }

    #[inline(never)]
    pub fn f_228a1eae37e5(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_228a1eae37e5_step(vm, dispatch, g_map, c_map, p0, p1, p2, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_fc24d75a818e_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, p3: i32, p4: i32, p5: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = p3;
    let mut l4: i32 = p4;
    let mut l5: i32 = p5;
    let mut l6: i64 = 0i64;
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
    let mut l39: i64 = 0i64;
    let mut l40: i32 = 0i32;
    let mut l41: i32 = 0i32;
    let mut l42: i32 = 0i32;
    let mut l43: i32 = 0i32;
    let mut l44: i32 = 0i32;
    let mut l45: i32 = 0i32;
    let mut l46: i32 = 0i32;
    let mut l47: i32 = 0i32;
    let mut l48: i32 = 0i32;
    let mut l49: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l6 = ops::i64_add(l1, 1i64);
    'blk_1: {
        if l3 != 0 {
            let __t0 = l2;
            let __t1 = l6;
            let __t2 = l5;
            return dispatch.tail_step_p_i32_i64_i32_ret_i32(c_map, 1usize, __t0, __t1, __t2);
        } else {
        }
    }
    'blk_2: {
        if l4 != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l7 = s_i32_0;
            ops::i32_store(vm, 0, l7, 0u32, ops::i32_add(l7, 16i32))?;
            ops::i32_store(vm, 0, l7, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l7, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l7, 12u32, 1i32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l7, host)?;
        } else {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l8 = s_i32_0;
            ops::i32_store(vm, 0, l8, 0u32, ops::i32_add(l8, 16i32))?;
            ops::i32_store(vm, 0, l8, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l8, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l8, 12u32, 1i32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l8, host)?;
        }
    }
    l9 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l2, 4u32)?;
    'blk_3: {
        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
            let __t3 = l9;
            let __t4 = l6;
            return dispatch.tail_step_p_i32_i64_ret_i32(c_map, 5usize, __t3, __t4);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l2, 4u32)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 6usize, ops::i64_extend_i32_u(s_i32_0), host)?;
    l10 = s_i32_0;
    l11 = l2;
    s_i32_0 = ops::i32_load(vm, 0, l11, 0u32)?;
    l12 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l11, 4u32)?;
    l13 = s_i32_0;
    l14 = 0i32;
    'blk_4: {
        'blk_5: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l14, l13) != 0 {
                break 'blk_4;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l12, ops::i32_mul(l14, 4i32)), 0u32)?;
            l15 = s_i32_0;
            'blk_6: {
                l16 = l15;
                s_i32_0 = ops::i32_load(vm, 0, l16, 0u32)?;
                'blk_7: {
                    if ops::i32_eq(s_i32_0, 0i32) != 0 {
                        s_i32_0 = ops::i32_load(vm, 0, l16, 4u32)?;
                        l17 = s_i32_0;
                        s_i32_0 = l10;
                        'blk_8: {
                            if l4 != 0 {
                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l17, host)?;
                            } else {
                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l17, host)?;
                            }
                        }
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, s_i32_0, s_i32_1, host)?;
                    } else {
                        s_i32_0 = ops::i32_load(vm, 0, l16, 0u32)?;
                        'blk_9: {
                            if ops::i32_eq(s_i32_0, 1i32) != 0 {
                                s_i32_0 = ops::i32_load(vm, 0, l16, 8u32)?;
                                l18 = s_i32_0;
                                l19 = 0i32;
                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                l20 = s_i32_1;
                                ops::i32_store(vm, 0, l20, 0u32, ops::i32_add(l20, 16i32))?;
                                ops::i32_store(vm, 0, l20, 4u32, 0i32)?;
                                ops::i32_store(vm, 0, l20, 8u32, 0i32)?;
                                ops::i32_store(vm, 0, l20, 12u32, 1i32)?;
                                l21 = l20;
                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                l22 = s_i32_1;
                                ops::i32_store8(vm, 0, l22, 0u32, l19)?;
                                ops::i32_store(vm, 0, l22, 4u32, l21)?;
                                s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l22, l18, host)?;
                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l10, s_i32_1, host)?;
                            } else {
                                s_i32_0 = ops::i32_load(vm, 0, l16, 12u32)?;
                                l23 = s_i32_0;
                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l23, l5, host)?;
                                l24 = s_i32_0;
                                s_i32_0 = ops::i32_load(vm, 0, l24, 0u32)?;
                                'blk_10: {
                                    if ops::i32_eq(s_i32_0, 1i32) != 0 {
                                        s_i32_0 = ops::i32_load(vm, 0, l24, 8u32)?;
                                        l25 = s_i32_0;
                                        l26 = 1i32;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                        l27 = s_i32_0;
                                        ops::i32_store(vm, 0, l27, 0u32, ops::i32_add(l27, 16i32))?;
                                        ops::i32_store(vm, 0, l27, 4u32, 0i32)?;
                                        ops::i32_store(vm, 0, l27, 8u32, 0i32)?;
                                        ops::i32_store(vm, 0, l27, 12u32, 1i32)?;
                                        l28 = l27;
                                        l29 = 0i64;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                        l30 = s_i32_0;
                                        ops::i32_store(vm, 0, l30, 0u32, l28)?;
                                        ops::i64_store(vm, 0, l30, 8u32, l29)?;
                                        l31 = l30;
                                        l32 = l25;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                                        l33 = s_i32_0;
                                        ops::i32_store(vm, 0, l33, 0u32, l26)?;
                                        ops::i32_store(vm, 0, l33, 4u32, l31)?;
                                        ops::i32_store(vm, 0, l33, 8u32, l32)?;
                                        l34 = l33;
                                        return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l34));
                                    } else {
                                        s_i32_0 = ops::i32_load(vm, 0, l24, 4u32)?;
                                        l35 = s_i32_0;
                                        s_i32_1 = ops::i32_load(vm, 0, l35, 0u32)?;
                                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l10, s_i32_1, host)?;
                                    }
                                }
                            }
                        }
                    }
                }
            }
            l14 = ops::i32_add(l14, 1i32);
            continue 'blk_5;
            break 'blk_5;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l10, host)?;
    l36 = s_i32_0;
    l38 = l36;
    l39 = 0i64;
    s_i32_1 = ops::i32_load(vm, 0, l38, 4u32)?;
    'blk_11: {
        if ops::i64_lt_u(l39, ops::i64_extend_i32_u(s_i32_1)) != 0 {
            l40 = 1i32;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 11usize, l38, l39, host)?;
            l41 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l42 = s_i32_0;
            ops::i32_store8(vm, 0, l42, 0u32, l40)?;
            ops::i32_store(vm, 0, l42, 4u32, l41)?;
            s_i32_0 = l42;
        } else {
            l43 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l44 = s_i32_0;
            ops::i32_store(vm, 0, l44, 0u32, ops::i32_add(l44, 16i32))?;
            ops::i32_store(vm, 0, l44, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l44, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l44, 12u32, 1i32)?;
            l45 = l44;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l46 = s_i32_0;
            ops::i32_store8(vm, 0, l46, 0u32, l43)?;
            ops::i32_store(vm, 0, l46, 4u32, l45)?;
            s_i32_0 = l46;
        }
    }
    l47 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l47, 0u32)?;
    'blk_12: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l47, 4u32)?;
            l48 = s_i32_0;
            s_i32_0 = l48;
        } else {
            s_i32_0 = l9;
        }
    }
    l37 = s_i32_0;
    l49 = 1i64;
    'blk_13: {
        'blk_14: loop {
            vm.deduct_1(host)?;
            s_i32_1 = ops::i32_load(vm, 0, l36, 4u32)?;
            if ops::i32_eqz(ops::i64_lt_u(l49, ops::i64_extend_i32_u(s_i32_1))) != 0 {
                break 'blk_13;
            }
            l50 = l36;
            l51 = l49;
            s_i32_1 = ops::i32_load(vm, 0, l50, 4u32)?;
            'blk_15: {
                if ops::i64_lt_u(l51, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    l52 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 11usize, l50, l51, host)?;
                    l53 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                    l54 = s_i32_0;
                    ops::i32_store8(vm, 0, l54, 0u32, l52)?;
                    ops::i32_store(vm, 0, l54, 4u32, l53)?;
                    s_i32_0 = l54;
                } else {
                    l55 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l56 = s_i32_0;
                    ops::i32_store(vm, 0, l56, 0u32, ops::i32_add(l56, 16i32))?;
                    ops::i32_store(vm, 0, l56, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l56, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l56, 12u32, 1i32)?;
                    l57 = l56;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                    l58 = s_i32_0;
                    ops::i32_store8(vm, 0, l58, 0u32, l55)?;
                    ops::i32_store(vm, 0, l58, 4u32, l57)?;
                    s_i32_0 = l58;
                }
            }
            l59 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l59, 0u32)?;
            'blk_16: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l59, 4u32)?;
                    l60 = s_i32_0;
                    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
                    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 12usize, s_i32_0, l37, l60, host)?;
                    l37 = s_i32_0;
                } else {
                }
            }
            l49 = ops::i64_add(l49, 1i64);
            continue 'blk_14;
            break 'blk_14;
        }
    }
    let __t5 = l37;
    let __t6 = l6;
    return dispatch.tail_step_p_i32_i64_ret_i32(c_map, 5usize, __t5, __t6);
    }

    #[inline(never)]
    pub fn f_fc24d75a818e(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, p3: i32, p4: i32, p5: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_fc24d75a818e_step(vm, dispatch, g_map, c_map, p0, p1, p2, p3, p4, p5, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_e24e63a1634e(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i64 = 0i64;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, l1, host)?;
    l2 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l2, 0u32)?;
    'blk_1: {
        if ops::i32_eq(s_i32_0, 4i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l2, 12u32)?;
            l3 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, ops::i64_add(l1, 1i64), host)?;
            l4 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l4, 0u32)?;
            'blk_2: {
                if ops::i32_eq(s_i32_0, 34i32) != 0 {
                    s_i64_0 = ops::i64_add(l1, 2i64);
                } else {
                    s_i64_0 = l1;
                }
            }
        } else {
            s_i64_0 = l1;
        }
    }
    l5 = s_i64_0;
    return Ok(l5);
    }

    #[inline(never)]
    pub fn f_80393d9065a8_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = p2;
    let mut l3: i64 = 0i64;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i64 = 0i64;
    let mut l10: i32 = 0i32;
    let mut l11: i32 = 0i32;
    let mut l12: i32 = 0i32;
    let mut l13: i32 = 0i32;
    let mut l14: i32 = 0i32;
    let mut l15: i64 = 0i64;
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
    let mut l30: i32 = 0i32;
    let mut l31: i32 = 0i32;
    let mut l32: i64 = 0i64;
    let mut l33: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, ops::i64_add(l1, 1i64), host)?;
    l3 = s_i64_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, 4i64, host)?;
    l4 = s_i32_0;
    l5 = 0i32;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i32_eqz(l5)) != 0 {
                break 'blk_1;
            }
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, l3, host)?;
            l3 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, l3, host)?;
            l6 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l6, 0u32)?;
            'blk_3: {
                if ops::i32_eq(s_i32_0, 0i32) != 0 {
                    l7 = 15i32;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 4i32, host)?;
                    l8 = s_i32_2;
                    ops::i32_store(vm, 0, l8, 0u32, l7)?;
                    let __t0 = l0;
                    let __t1 = l3;
                    let __t2 = l8;
                    return dispatch.tail_step_p_i32_i64_i32_ret_i32(c_map, 5usize, __t0, __t1, __t2);
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l6, 0u32)?;
                    'blk_4: {
                        if ops::i32_eq(s_i32_0, 23i32) != 0 {
                            l5 = 1i32;
                            l3 = ops::i64_add(l3, 1i64);
                        } else {
                            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 6usize, l0, l3, host)?;
                            l9 = s_i64_0;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 7usize, l0, l9, l2, host)?;
                            l10 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l10, 0u32)?;
                            'blk_5: {
                                if ops::i32_eq(s_i32_0, 1i32) != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l10, 8u32)?;
                                    l11 = s_i32_0;
                                    l12 = 1i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                                    l13 = s_i32_0;
                                    ops::i32_store(vm, 0, l13, 0u32, ops::i32_add(l13, 16i32))?;
                                    ops::i32_store(vm, 0, l13, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l13, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l13, 12u32, 1i32)?;
                                    l14 = l13;
                                    l15 = 0i64;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                                    l16 = s_i32_0;
                                    ops::i32_store(vm, 0, l16, 0u32, l14)?;
                                    ops::i64_store(vm, 0, l16, 8u32, l15)?;
                                    l17 = l16;
                                    l18 = l11;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
                                    l19 = s_i32_0;
                                    ops::i32_store(vm, 0, l19, 0u32, l12)?;
                                    ops::i32_store(vm, 0, l19, 4u32, l17)?;
                                    ops::i32_store(vm, 0, l19, 8u32, l18)?;
                                    l20 = l19;
                                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l20));
                                } else {
                                    s_i32_0 = ops::i32_load(vm, 0, l10, 4u32)?;
                                    l21 = s_i32_0;
                                    s_i32_0 = l21;
                                }
                            }
                            l22 = s_i32_0;
                            s_i32_1 = ops::i32_load(vm, 0, l22, 0u32)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l4, s_i32_1, host)?;
                            s_i64_1 = ops::i64_load(vm, 0, l22, 8u32)?;
                            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 9usize, l0, s_i64_1, host)?;
                            l3 = s_i64_0;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, l3, host)?;
                            l23 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l23, 0u32)?;
                            'blk_6: {
                                if ops::i32_eq(s_i32_0, 29i32) != 0 {
                                    l3 = ops::i64_add(l3, 1i64);
                                } else {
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
    l24 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l4, host)?;
    l25 = s_i32_0;
    l26 = l3;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
    l27 = s_i32_0;
    ops::i32_store(vm, 0, l27, 0u32, l25)?;
    ops::i64_store(vm, 0, l27, 8u32, l26)?;
    l28 = l27;
    l29 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 4i32, host)?;
    l30 = s_i32_0;
    ops::i32_store(vm, 0, l30, 0u32, l29)?;
    l31 = l30;
    l32 = 0i64;
    l33 = 0i64;
    l34 = 0i32;
    l35 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 24i32, host)?;
    l36 = s_i32_0;
    ops::i64_store(vm, 0, l36, 0u32, l32)?;
    ops::i64_store(vm, 0, l36, 8u32, l33)?;
    ops::i32_store(vm, 0, l36, 16u32, l34)?;
    ops::i32_store(vm, 0, l36, 20u32, l35)?;
    l37 = l36;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
    l38 = s_i32_0;
    ops::i32_store(vm, 0, l38, 0u32, ops::i32_add(l38, 16i32))?;
    ops::i32_store(vm, 0, l38, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l38, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l38, 12u32, 1i32)?;
    l39 = l38;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
    l40 = s_i32_0;
    ops::i32_store(vm, 0, l40, 0u32, l31)?;
    ops::i32_store(vm, 0, l40, 4u32, l37)?;
    ops::i32_store(vm, 0, l40, 8u32, l39)?;
    l41 = l40;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
    l42 = s_i32_0;
    ops::i32_store(vm, 0, l42, 0u32, l24)?;
    ops::i32_store(vm, 0, l42, 4u32, l28)?;
    ops::i32_store(vm, 0, l42, 8u32, l41)?;
    l43 = l42;
    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l43));
    }

    #[inline(never)]
    pub fn f_80393d9065a8(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_80393d9065a8_step(vm, dispatch, g_map, c_map, p0, p1, p2, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_edcc20848c7f_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = p3;
    let mut l4: i64 = 0i64;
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
    let mut l15: i64 = 0i64;
    let mut l16: i32 = 0i32;
    let mut l17: i32 = 0i32;
    let mut l18: i32 = 0i32;
    let mut l19: i32 = 0i32;
    let mut l20: i32 = 0i32;
    let mut l21: i32 = 0i32;
    let mut l22: i32 = 0i32;
    let mut l23: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, ops::i64_add(l1, 1i64), host)?;
    l4 = s_i64_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, 4i64, host)?;
    l5 = s_i32_0;
    l6 = 0i32;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i32_eqz(l6)) != 0 {
                break 'blk_1;
            }
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, l4, host)?;
            l4 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, l4, host)?;
            l7 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l7, 0u32)?;
            'blk_3: {
                if ops::i32_eq(s_i32_0, 0i32) != 0 {
                    l8 = 15i32;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 4i32, host)?;
                    l9 = s_i32_2;
                    ops::i32_store(vm, 0, l9, 0u32, l8)?;
                    let __t0 = l0;
                    let __t1 = l4;
                    let __t2 = l9;
                    return dispatch.tail_step_p_i32_i64_i32_ret_i32(c_map, 5usize, __t0, __t1, __t2);
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l7, 0u32)?;
                    'blk_4: {
                        if ops::i32_eq(s_i32_0, 25i32) != 0 {
                            l6 = 1i32;
                            l4 = ops::i64_add(l4, 1i64);
                        } else {
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 6usize, l0, l4, l3, host)?;
                            l10 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l10, 0u32)?;
                            'blk_5: {
                                if ops::i32_eq(s_i32_0, 1i32) != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l10, 8u32)?;
                                    l11 = s_i32_0;
                                    l12 = 1i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                                    l13 = s_i32_0;
                                    ops::i32_store(vm, 0, l13, 0u32, ops::i32_add(l13, 16i32))?;
                                    ops::i32_store(vm, 0, l13, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l13, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l13, 12u32, 1i32)?;
                                    l14 = l13;
                                    l15 = 0i64;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                                    l16 = s_i32_0;
                                    ops::i32_store(vm, 0, l16, 0u32, l14)?;
                                    ops::i64_store(vm, 0, l16, 8u32, l15)?;
                                    l17 = l16;
                                    l18 = l11;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
                                    l19 = s_i32_0;
                                    ops::i32_store(vm, 0, l19, 0u32, l12)?;
                                    ops::i32_store(vm, 0, l19, 4u32, l17)?;
                                    ops::i32_store(vm, 0, l19, 8u32, l18)?;
                                    l20 = l19;
                                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l20));
                                } else {
                                    s_i32_0 = ops::i32_load(vm, 0, l10, 4u32)?;
                                    l21 = s_i32_0;
                                    s_i32_0 = l21;
                                }
                            }
                            l22 = s_i32_0;
                            s_i32_1 = ops::i32_load(vm, 0, l22, 0u32)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l5, s_i32_1, host)?;
                            s_i64_1 = ops::i64_load(vm, 0, l22, 8u32)?;
                            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 8usize, l0, s_i64_1, host)?;
                            l4 = s_i64_0;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, l4, host)?;
                            l23 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l23, 0u32)?;
                            'blk_6: {
                                if ops::i32_eq(s_i32_0, 29i32) != 0 {
                                    l4 = ops::i64_add(l4, 1i64);
                                } else {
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
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l5, host)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l2, s_i32_1, host)?;
    let __t3 = s_i32_0;
    let __t4 = l4;
    return dispatch.tail_step_p_i32_i64_ret_i32(c_map, 11usize, __t3, __t4);
    }

    #[inline(never)]
    pub fn f_edcc20848c7f(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_edcc20848c7f_step(vm, dispatch, g_map, c_map, p0, p1, p2, p3, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_122a8c02dbdf_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = p3;
    let mut l4: i64 = 0i64;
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
    let mut l15: i64 = 0i64;
    let mut l16: i32 = 0i32;
    let mut l17: i32 = 0i32;
    let mut l18: i32 = 0i32;
    let mut l19: i32 = 0i32;
    let mut l20: i32 = 0i32;
    let mut l21: i32 = 0i32;
    let mut l22: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l4 = l1;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, 4i64, host)?;
    l5 = s_i32_0;
    l6 = 0i32;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i32_eqz(l6)) != 0 {
                break 'blk_1;
            }
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 2usize, l0, l4, host)?;
            l4 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, l4, host)?;
            l7 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l7, 0u32)?;
            'blk_3: {
                if ops::i32_eq(s_i32_0, 0i32) != 0 {
                    l8 = 15i32;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 4i32, host)?;
                    l9 = s_i32_2;
                    ops::i32_store(vm, 0, l9, 0u32, l8)?;
                    let __t0 = l0;
                    let __t1 = l4;
                    let __t2 = l9;
                    return dispatch.tail_step_p_i32_i64_i32_ret_i32(c_map, 5usize, __t0, __t1, __t2);
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l7, 0u32)?;
                    'blk_4: {
                        if ops::i32_eq(s_i32_0, 36i32) != 0 {
                            l6 = 1i32;
                            l4 = ops::i64_add(l4, 1i64);
                        } else {
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 6usize, l0, l4, l3, host)?;
                            l10 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l10, 0u32)?;
                            'blk_5: {
                                if ops::i32_eq(s_i32_0, 1i32) != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l10, 8u32)?;
                                    l11 = s_i32_0;
                                    l12 = 1i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                                    l13 = s_i32_0;
                                    ops::i32_store(vm, 0, l13, 0u32, ops::i32_add(l13, 16i32))?;
                                    ops::i32_store(vm, 0, l13, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l13, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l13, 12u32, 1i32)?;
                                    l14 = l13;
                                    l15 = 0i64;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                                    l16 = s_i32_0;
                                    ops::i32_store(vm, 0, l16, 0u32, l14)?;
                                    ops::i64_store(vm, 0, l16, 8u32, l15)?;
                                    l17 = l16;
                                    l18 = l11;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
                                    l19 = s_i32_0;
                                    ops::i32_store(vm, 0, l19, 0u32, l12)?;
                                    ops::i32_store(vm, 0, l19, 4u32, l17)?;
                                    ops::i32_store(vm, 0, l19, 8u32, l18)?;
                                    l20 = l19;
                                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l20));
                                } else {
                                    s_i32_0 = ops::i32_load(vm, 0, l10, 4u32)?;
                                    l21 = s_i32_0;
                                    s_i32_0 = l21;
                                }
                            }
                            l22 = s_i32_0;
                            s_i32_1 = ops::i32_load(vm, 0, l22, 0u32)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l5, s_i32_1, host)?;
                            s_i64_0 = ops::i64_load(vm, 0, l22, 8u32)?;
                            l4 = s_i64_0;
                        }
                    }
                }
            }
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l5, host)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l2, s_i32_1, host)?;
    let __t3 = s_i32_0;
    let __t4 = l4;
    return dispatch.tail_step_p_i32_i64_ret_i32(c_map, 10usize, __t3, __t4);
    }

    #[inline(never)]
    pub fn f_122a8c02dbdf(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_122a8c02dbdf_step(vm, dispatch, g_map, c_map, p0, p1, p2, p3, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_719c65d7cddc_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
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
    let mut l12: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, ops::i64_add(l1, 1i64), host)?;
    l3 = s_i64_0;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l3, l2, host)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l4, 0u32)?;
    'blk_1: {
        if ops::i32_eq(s_i32_0, 1i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l4, 8u32)?;
            l5 = s_i32_0;
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l4, 4u32)?;
            l6 = s_i32_0;
            s_i64_1 = ops::i64_load(vm, 0, l6, 8u32)?;
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, s_i64_1, host)?;
            l7 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, l7, host)?;
            l8 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l8, 0u32)?;
            'blk_2: {
                if ops::i32_eq(s_i32_0, 4i32) != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l8, 12u32)?;
                    l9 = s_i32_0;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 19i32, host)?;
                    l10 = s_i32_1;
                    ops::i32_store(vm, 0, l10, 0u32, ops::i32_add(l10, 16i32))?;
                    ops::i32_store(vm, 0, l10, 4u32, 3i32)?;
                    ops::i32_store(vm, 0, l10, 8u32, 3i32)?;
                    ops::i32_store(vm, 0, l10, 12u32, 1i32)?;
                    ops::i32_store8(vm, 0, l10, 16u32, 118i32)?;
                    ops::i32_store8(vm, 0, l10, 17u32, 97i32)?;
                    ops::i32_store8(vm, 0, l10, 18u32, 114i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l9, l10, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            l11 = s_i32_0;
            'blk_3: {
                if l11 != 0 {
                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, ops::i64_add(l7, 1i64), host)?;
                    l12 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, l12, host)?;
                    l13 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l13, 0u32)?;
                    'blk_4: {
                        if ops::i32_eq(s_i32_0, 4i32) != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l13, 12u32)?;
                            l14 = s_i32_0;
                            l15 = 1i32;
                            s_i32_0 = ops::i32_load(vm, 0, l6, 0u32)?;
                            l16 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 8i32, host)?;
                            l17 = s_i32_0;
                            ops::i32_store8(vm, 0, l17, 0u32, l15)?;
                            ops::i32_store(vm, 0, l17, 4u32, l16)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l17, l14, host)?;
                            let __t0 = s_i32_0;
                            let __t1 = ops::i64_add(l12, 1i64);
                            return dispatch.tail_step_p_i32_i64_ret_i32(c_map, 7usize, __t0, __t1);
                        } else {
                        }
                    }
                } else {
                }
            }
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, l3, host)?;
    l18 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l18, 0u32)?;
    'blk_5: {
        if ops::i32_eq(s_i32_0, 4i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l18, 12u32)?;
            l19 = s_i32_0;
            l20 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l21 = s_i32_0;
            ops::i32_store(vm, 0, l21, 0u32, ops::i32_add(l21, 16i32))?;
            ops::i32_store(vm, 0, l21, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l21, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l21, 12u32, 1i32)?;
            l22 = l21;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 8i32, host)?;
            l23 = s_i32_0;
            ops::i32_store8(vm, 0, l23, 0u32, l20)?;
            ops::i32_store(vm, 0, l23, 4u32, l22)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l23, l19, host)?;
            let __t2 = s_i32_0;
            let __t3 = ops::i64_add(l3, 1i64);
            return dispatch.tail_step_p_i32_i64_ret_i32(c_map, 7usize, __t2, __t3);
        } else {
            l24 = 12i32;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 4i32, host)?;
            l25 = s_i32_2;
            ops::i32_store(vm, 0, l25, 0u32, l24)?;
            let __t4 = l0;
            let __t5 = l3;
            let __t6 = l25;
            return dispatch.tail_step_p_i32_i64_i32_ret_i32(c_map, 8usize, __t4, __t5, __t6);
        }
    }
    return Err(WasmTrap::Unreachable);
    }

    #[inline(never)]
    pub fn f_719c65d7cddc(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_719c65d7cddc_step(vm, dispatch, g_map, c_map, p0, p1, p2, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_2b42295b182b_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = p3;
    let mut l4: i64 = 0i64;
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
    let mut l20: i64 = 0i64;
    let mut l21: i32 = 0i32;
    let mut l22: i32 = 0i32;
    let mut l23: i32 = 0i32;
    let mut l24: i32 = 0i32;
    let mut l25: i32 = 0i32;
    let mut l26: i32 = 0i32;
    let mut l27: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l4 = l1;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, 8i64, host)?;
    l5 = s_i32_0;
    l6 = 0i32;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i32_eqz(l6)) != 0 {
                break 'blk_1;
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l4, host)?;
            l7 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l7, 0u32)?;
            'blk_3: {
                if ops::i32_eq(s_i32_0, 1i32) != 0 {
                    l4 = ops::i64_add(l4, 1i64);
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l7, 0u32)?;
                    'blk_4: {
                        if ops::i32_eq(s_i32_0, 2i32) != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l7, 4u32)?;
                            l8 = s_i32_0;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l8, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l5, s_i32_1, host)?;
                            l4 = ops::i64_add(l4, 1i64);
                        } else {
                            s_i32_0 = ops::i32_load(vm, 0, l7, 0u32)?;
                            'blk_5: {
                                if ops::i32_eq(s_i32_0, 0i32) != 0 {
                                    l9 = 15i32;
                                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 4i32, host)?;
                                    l10 = s_i32_2;
                                    ops::i32_store(vm, 0, l10, 0u32, l9)?;
                                    let __t0 = l0;
                                    let __t1 = l4;
                                    let __t2 = l10;
                                    return dispatch.tail_step_p_i32_i64_i32_ret_i32(c_map, 6usize, __t0, __t1, __t2);
                                } else {
                                    s_i32_0 = ops::i32_load(vm, 0, l7, 0u32)?;
                                    'blk_6: {
                                        if ops::i32_eq(s_i32_0, 27i32) != 0 {
                                            'blk_7: {
                                                if l2 != 0 {
                                                    l6 = 1i32;
                                                    l4 = ops::i64_add(l4, 1i64);
                                                } else {
                                                    l11 = 11i32;
                                                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 4i32, host)?;
                                                    l12 = s_i32_2;
                                                    ops::i32_store(vm, 0, l12, 0u32, l11)?;
                                                    let __t3 = l0;
                                                    let __t4 = l4;
                                                    let __t5 = l12;
                                                    return dispatch.tail_step_p_i32_i64_i32_ret_i32(c_map, 6usize, __t3, __t4, __t5);
                                                }
                                            }
                                        } else {
                                            s_i32_0 = ops::i32_load(vm, 0, l7, 0u32)?;
                                            'blk_8: {
                                                if ops::i32_eq(s_i32_0, 36i32) != 0 {
                                                    'blk_9: {
                                                        if ops::i32_eqz(l2) != 0 {
                                                            l6 = 1i32;
                                                            l4 = ops::i64_add(l4, 1i64);
                                                        } else {
                                                            l13 = 11i32;
                                                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 4i32, host)?;
                                                            l14 = s_i32_2;
                                                            ops::i32_store(vm, 0, l14, 0u32, l13)?;
                                                            let __t6 = l0;
                                                            let __t7 = l4;
                                                            let __t8 = l14;
                                                            return dispatch.tail_step_p_i32_i64_i32_ret_i32(c_map, 6usize, __t6, __t7, __t8);
                                                        }
                                                    }
                                                } else {
                                                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 7usize, l0, l4, l3, host)?;
                                                    l15 = s_i32_0;
                                                    s_i32_0 = ops::i32_load(vm, 0, l15, 0u32)?;
                                                    'blk_10: {
                                                        if ops::i32_eq(s_i32_0, 1i32) != 0 {
                                                            s_i32_0 = ops::i32_load(vm, 0, l15, 8u32)?;
                                                            l16 = s_i32_0;
                                                            l17 = 1i32;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                                            l18 = s_i32_0;
                                                            ops::i32_store(vm, 0, l18, 0u32, ops::i32_add(l18, 16i32))?;
                                                            ops::i32_store(vm, 0, l18, 4u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l18, 8u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l18, 12u32, 1i32)?;
                                                            l19 = l18;
                                                            l20 = 0i64;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                                            l21 = s_i32_0;
                                                            ops::i32_store(vm, 0, l21, 0u32, l19)?;
                                                            ops::i64_store(vm, 0, l21, 8u32, l20)?;
                                                            l22 = l21;
                                                            l23 = l16;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 12i32, host)?;
                                                            l24 = s_i32_0;
                                                            ops::i32_store(vm, 0, l24, 0u32, l17)?;
                                                            ops::i32_store(vm, 0, l24, 4u32, l22)?;
                                                            ops::i32_store(vm, 0, l24, 8u32, l23)?;
                                                            l25 = l24;
                                                            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l25));
                                                        } else {
                                                            s_i32_0 = ops::i32_load(vm, 0, l15, 4u32)?;
                                                            l26 = s_i32_0;
                                                            s_i32_0 = l26;
                                                        }
                                                    }
                                                    l27 = s_i32_0;
                                                    s_i32_1 = ops::i32_load(vm, 0, l27, 0u32)?;
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l5, s_i32_1, host)?;
                                                    s_i64_0 = ops::i64_load(vm, 0, l27, 8u32)?;
                                                    l4 = s_i64_0;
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
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l5, host)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l2, s_i32_1, host)?;
    let __t9 = s_i32_0;
    let __t10 = l4;
    return dispatch.tail_step_p_i32_i64_ret_i32(c_map, 10usize, __t9, __t10);
    }

    #[inline(never)]
    pub fn f_2b42295b182b(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_2b42295b182b_step(vm, dispatch, g_map, c_map, p0, p1, p2, p3, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_2e95a7ec904a_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = p3;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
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
    let mut l17: i64 = 0i64;
    let mut l18: i32 = 0i32;
    let mut l19: i32 = 0i32;
    let mut l20: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    'blk_1: {
        if ops::i32_eqz(l2) != 0 {
            let __t0 = l0;
            let __t1 = l1;
            let __t2 = l3;
            return dispatch.tail_step_p_i32_i64_i32_ret_i32(c_map, 1usize, __t0, __t1, __t2);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 1usize, l0, ops::i64_add(l1, 1i64), l3, host)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l4, 0u32)?;
    'blk_2: {
        if ops::i32_eq(s_i32_0, 1i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l4, 8u32)?;
            l5 = s_i32_0;
            l6 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l7 = s_i32_0;
            ops::i32_store(vm, 0, l7, 0u32, ops::i32_add(l7, 16i32))?;
            ops::i32_store(vm, 0, l7, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l7, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l7, 12u32, 1i32)?;
            l8 = l7;
            l9 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l10 = s_i32_0;
            ops::i32_store(vm, 0, l10, 0u32, l8)?;
            ops::i64_store(vm, 0, l10, 8u32, l9)?;
            l11 = l10;
            l12 = l5;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l13 = s_i32_0;
            ops::i32_store(vm, 0, l13, 0u32, l6)?;
            ops::i32_store(vm, 0, l13, 4u32, l11)?;
            ops::i32_store(vm, 0, l13, 8u32, l12)?;
            l14 = l13;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l14));
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l4, 4u32)?;
            l15 = s_i32_0;
            s_i32_0 = l15;
        }
    }
    l16 = s_i32_0;
    s_i64_1 = ops::i64_load(vm, 0, l16, 8u32)?;
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 3usize, l0, s_i64_1, host)?;
    l17 = s_i64_0;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l0, l17, host)?;
    l18 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l18, 0u32)?;
    'blk_3: {
        if ops::i32_eq(s_i32_0, 23i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l16, 0u32)?;
            let __t3 = s_i32_0;
            let __t4 = ops::i64_add(l17, 1i64);
            return dispatch.tail_step_p_i32_i64_ret_i32(c_map, 5usize, __t3, __t4);
        } else {
            l19 = 15i32;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
            l20 = s_i32_2;
            ops::i32_store(vm, 0, l20, 0u32, l19)?;
            let __t5 = l0;
            let __t6 = l17;
            let __t7 = l20;
            return dispatch.tail_step_p_i32_i64_i32_ret_i32(c_map, 6usize, __t5, __t6, __t7);
        }
    }
    return Err(WasmTrap::Unreachable);
    }

    #[inline(never)]
    pub fn f_2e95a7ec904a(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_2e95a7ec904a_step(vm, dispatch, g_map, c_map, p0, p1, p2, p3, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_67d01f221981_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = p2;
    let mut l3: i64 = 0i64;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, l1, host)?;
    l3 = s_i64_0;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l3, host)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l4, 0u32)?;
    'blk_1: {
        if ops::i32_eq(s_i32_0, 26i32) != 0 {
            let __t0 = l0;
            let __t1 = ops::i64_add(l3, 1i64);
            let __t2 = 1i32;
            let __t3 = l2;
            return dispatch.tail_step_p_i32_i64_i32_i32_ret_i32(c_map, 3usize, __t0, __t1, __t2, __t3);
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l4, 0u32)?;
            'blk_2: {
                if ops::i32_eq(s_i32_0, 4i32) != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l4, 12u32)?;
                    l5 = s_i32_0;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 22i32, host)?;
                    l6 = s_i32_1;
                    ops::i32_store(vm, 0, l6, 0u32, ops::i32_add(l6, 16i32))?;
                    ops::i32_store(vm, 0, l6, 4u32, 6i32)?;
                    ops::i32_store(vm, 0, l6, 8u32, 6i32)?;
                    ops::i32_store(vm, 0, l6, 12u32, 1i32)?;
                    ops::i32_store8(vm, 0, l6, 16u32, 114i32)?;
                    ops::i32_store8(vm, 0, l6, 17u32, 101i32)?;
                    ops::i32_store8(vm, 0, l6, 18u32, 116i32)?;
                    ops::i32_store8(vm, 0, l6, 19u32, 117i32)?;
                    ops::i32_store8(vm, 0, l6, 20u32, 114i32)?;
                    ops::i32_store8(vm, 0, l6, 21u32, 110i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l5, l6, host)?;
                    'blk_3: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 19i32, host)?;
                            l7 = s_i32_1;
                            ops::i32_store(vm, 0, l7, 0u32, ops::i32_add(l7, 16i32))?;
                            ops::i32_store(vm, 0, l7, 4u32, 3i32)?;
                            ops::i32_store(vm, 0, l7, 8u32, 3i32)?;
                            ops::i32_store(vm, 0, l7, 12u32, 1i32)?;
                            ops::i32_store8(vm, 0, l7, 16u32, 115i32)?;
                            ops::i32_store8(vm, 0, l7, 17u32, 101i32)?;
                            ops::i32_store8(vm, 0, l7, 18u32, 116i32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l5, l7, host)?;
                        }
                    }
                    'blk_4: {
                        if s_i32_0 != 0 {
                            let __t4 = l0;
                            let __t5 = l3;
                            let __t6 = l2;
                            return dispatch.tail_step_p_i32_i64_i32_ret_i32(c_map, 6usize, __t4, __t5, __t6);
                        } else {
                            let __t7 = l0;
                            let __t8 = l3;
                            let __t9 = l2;
                            return dispatch.tail_step_p_i32_i64_i32_ret_i32(c_map, 7usize, __t7, __t8, __t9);
                        }
                    }
                    return Err(WasmTrap::Unreachable);
                } else {
                    let __t10 = l0;
                    let __t11 = l3;
                    let __t12 = l2;
                    return dispatch.tail_step_p_i32_i64_i32_ret_i32(c_map, 7usize, __t10, __t11, __t12);
                }
            }
            return Err(WasmTrap::Unreachable);
        }
    }
    return Err(WasmTrap::Unreachable);
    }

    #[inline(never)]
    pub fn f_67d01f221981(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_67d01f221981_step(vm, dispatch, g_map, c_map, p0, p1, p2, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_b72bc73f6379_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = p2;
    let mut l3: i64 = 0i64;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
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
    let mut l20: i32 = 0i32;
    let mut l21: i32 = 0i32;
    let mut l22: i32 = 0i32;
    let mut l23: i32 = 0i32;
    let mut l24: i64 = 0i64;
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
    let mut l38: i32 = 0i32;
    let mut l39: i32 = 0i32;
    let mut l40: i32 = 0i32;
    let mut l41: i32 = 0i32;
    let mut l42: i32 = 0i32;
    let mut l43: i64 = 0i64;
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
    let mut l57: i64 = 0i64;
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
    let mut l70: i64 = 0i64;
    let mut l71: i32 = 0i32;
    let mut l72: i32 = 0i32;
    let mut l73: i32 = 0i32;
    let mut l74: i32 = 0i32;
    let mut l75: i32 = 0i32;
    let mut l76: i32 = 0i32;
    let mut l77: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, ops::i64_add(l1, 1i64), host)?;
    l3 = s_i64_0;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l3, host)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l4, 0u32)?;
    'blk_1: {
        if ops::i32_eq(s_i32_0, 22i32) != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = 0i32;
        }
    }
    l5 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i64_i32_i32_ret_i32(vm, c_map, 3usize, l0, l3, l5, l2, host)?;
    l6 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l6, 0u32)?;
    'blk_2: {
        if ops::i32_eq(s_i32_0, 1i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l6, 8u32)?;
            l7 = s_i32_0;
            l8 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l9 = s_i32_0;
            ops::i32_store(vm, 0, l9, 0u32, ops::i32_add(l9, 16i32))?;
            ops::i32_store(vm, 0, l9, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l9, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l9, 12u32, 1i32)?;
            l10 = l9;
            l11 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l12 = s_i32_0;
            ops::i32_store(vm, 0, l12, 0u32, l10)?;
            ops::i64_store(vm, 0, l12, 8u32, l11)?;
            l13 = l12;
            l14 = l7;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
            l15 = s_i32_0;
            ops::i32_store(vm, 0, l15, 0u32, l8)?;
            ops::i32_store(vm, 0, l15, 4u32, l13)?;
            ops::i32_store(vm, 0, l15, 8u32, l14)?;
            l16 = l15;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l16));
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l6, 4u32)?;
            l17 = s_i32_0;
            s_i32_0 = l17;
        }
    }
    l18 = s_i32_0;
    s_i64_1 = ops::i64_load(vm, 0, l18, 8u32)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 5usize, l0, s_i64_1, l2, host)?;
    l19 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l19, 0u32)?;
    'blk_3: {
        if ops::i32_eq(s_i32_0, 1i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l19, 8u32)?;
            l20 = s_i32_0;
            l21 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l22 = s_i32_0;
            ops::i32_store(vm, 0, l22, 0u32, ops::i32_add(l22, 16i32))?;
            ops::i32_store(vm, 0, l22, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l22, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l22, 12u32, 1i32)?;
            l23 = l22;
            l24 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l25 = s_i32_0;
            ops::i32_store(vm, 0, l25, 0u32, l23)?;
            ops::i64_store(vm, 0, l25, 8u32, l24)?;
            l26 = l25;
            l27 = l20;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
            l28 = s_i32_0;
            ops::i32_store(vm, 0, l28, 0u32, l21)?;
            ops::i32_store(vm, 0, l28, 4u32, l26)?;
            ops::i32_store(vm, 0, l28, 8u32, l27)?;
            l29 = l28;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l29));
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l19, 4u32)?;
            l30 = s_i32_0;
            s_i32_0 = l30;
        }
    }
    l31 = s_i32_0;
    s_i64_1 = ops::i64_load(vm, 0, l31, 8u32)?;
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, s_i64_1, host)?;
    l32 = s_i64_0;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l32, host)?;
    l33 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l33, 0u32)?;
    'blk_4: {
        if ops::i32_eq(s_i32_0, 4i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l33, 12u32)?;
            l34 = s_i32_0;
            s_i32_0 = l34;
        } else {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l35 = s_i32_0;
            ops::i32_store(vm, 0, l35, 0u32, ops::i32_add(l35, 16i32))?;
            ops::i32_store(vm, 0, l35, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l35, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l35, 12u32, 1i32)?;
            s_i32_0 = l35;
        }
    }
    l36 = s_i32_0;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 20i32, host)?;
    l37 = s_i32_1;
    ops::i32_store(vm, 0, l37, 0u32, ops::i32_add(l37, 16i32))?;
    ops::i32_store(vm, 0, l37, 4u32, 4i32)?;
    ops::i32_store(vm, 0, l37, 8u32, 4i32)?;
    ops::i32_store(vm, 0, l37, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l37, 16u32, 101i32)?;
    ops::i32_store8(vm, 0, l37, 17u32, 108i32)?;
    ops::i32_store8(vm, 0, l37, 18u32, 105i32)?;
    ops::i32_store8(vm, 0, l37, 19u32, 102i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l36, l37, host)?;
    'blk_5: {
        if s_i32_0 != 0 {
            vm.enter_call()?;
            let __call_res = Self::f_b72bc73f6379(vm, dispatch, g_map, c_map, l0, l32, l2, host);
            vm.exit_call();
            s_i32_0 = __call_res?;
            l38 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l38, 0u32)?;
            'blk_6: {
                if ops::i32_eq(s_i32_0, 1i32) != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l38, 8u32)?;
                    l39 = s_i32_0;
                    l40 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l41 = s_i32_0;
                    ops::i32_store(vm, 0, l41, 0u32, ops::i32_add(l41, 16i32))?;
                    ops::i32_store(vm, 0, l41, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l41, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l41, 12u32, 1i32)?;
                    l42 = l41;
                    l43 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    vm.deduct_1(host)?;
                    l44 = s_i32_0;
                    ops::i32_store(vm, 0, l44, 0u32, l42)?;
                    ops::i64_store(vm, 0, l44, 8u32, l43)?;
                    l45 = l44;
                    l46 = l39;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
                    l47 = s_i32_0;
                    ops::i32_store(vm, 0, l47, 0u32, l40)?;
                    ops::i32_store(vm, 0, l47, 4u32, l45)?;
                    ops::i32_store(vm, 0, l47, 8u32, l46)?;
                    l48 = l47;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l48));
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l38, 4u32)?;
                    l49 = s_i32_0;
                    s_i32_0 = l49;
                }
            }
            l50 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l18, 0u32)?;
            s_i32_1 = ops::i32_load(vm, 0, l31, 0u32)?;
            s_i32_2 = ops::i32_load(vm, 0, l50, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, s_i32_1, s_i32_2, host)?;
            s_i64_1 = ops::i64_load(vm, 0, l50, 8u32)?;
            let __t0 = s_i32_0;
            let __t1 = s_i64_1;
            return dispatch.tail_step_p_i32_i64_ret_i32(c_map, 8usize, __t0, __t1);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 20i32, host)?;
    l51 = s_i32_1;
    ops::i32_store(vm, 0, l51, 0u32, ops::i32_add(l51, 16i32))?;
    ops::i32_store(vm, 0, l51, 4u32, 4i32)?;
    vm.deduct_1(host)?;
    ops::i32_store(vm, 0, l51, 8u32, 4i32)?;
    ops::i32_store(vm, 0, l51, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l51, 16u32, 101i32)?;
    ops::i32_store8(vm, 0, l51, 17u32, 108i32)?;
    ops::i32_store8(vm, 0, l51, 18u32, 115i32)?;
    ops::i32_store8(vm, 0, l51, 19u32, 101i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l36, l51, host)?;
    'blk_7: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 5usize, l0, ops::i64_add(l32, 1i64), l2, host)?;
            l52 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l52, 0u32)?;
            'blk_8: {
                if ops::i32_eq(s_i32_0, 1i32) != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l52, 8u32)?;
                    l53 = s_i32_0;
                    l54 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l55 = s_i32_0;
                    ops::i32_store(vm, 0, l55, 0u32, ops::i32_add(l55, 16i32))?;
                    ops::i32_store(vm, 0, l55, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l55, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l55, 12u32, 1i32)?;
                    l56 = l55;
                    l57 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l58 = s_i32_0;
                    ops::i32_store(vm, 0, l58, 0u32, l56)?;
                    ops::i64_store(vm, 0, l58, 8u32, l57)?;
                    l59 = l58;
                    l60 = l53;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
                    l61 = s_i32_0;
                    ops::i32_store(vm, 0, l61, 0u32, l54)?;
                    ops::i32_store(vm, 0, l61, 4u32, l59)?;
                    ops::i32_store(vm, 0, l61, 8u32, l60)?;
                    l62 = l61;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l62));
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l52, 4u32)?;
                    l63 = s_i32_0;
                    s_i32_0 = l63;
                }
            }
            l64 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l18, 0u32)?;
            s_i32_1 = ops::i32_load(vm, 0, l31, 0u32)?;
            s_i32_2 = ops::i32_load(vm, 0, l64, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, s_i32_1, s_i32_2, host)?;
            s_i64_1 = ops::i64_load(vm, 0, l64, 8u32)?;
            let __t2 = s_i32_0;
            let __t3 = s_i64_1;
            return dispatch.tail_step_p_i32_i64_ret_i32(c_map, 8usize, __t2, __t3);
        } else {
        }
    }
    'blk_9: {
        if l5 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l18, 0u32)?;
            s_i32_1 = ops::i32_load(vm, 0, l31, 0u32)?;
            s_i32_2 = vm.get_mapped_i32(g_map, 0usize)?;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_2, host)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, s_i32_1, s_i32_2, host)?;
            s_i64_1 = ops::i64_load(vm, 0, l31, 8u32)?;
            let __t4 = s_i32_0;
            let __t5 = s_i64_1;
            return dispatch.tail_step_p_i32_i64_ret_i32(c_map, 8usize, __t4, __t5);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 5usize, l0, l32, l2, host)?;
    l65 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l65, 0u32)?;
    'blk_10: {
        if ops::i32_eq(s_i32_0, 1i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l65, 8u32)?;
            l66 = s_i32_0;
            l67 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l68 = s_i32_0;
            ops::i32_store(vm, 0, l68, 0u32, ops::i32_add(l68, 16i32))?;
            ops::i32_store(vm, 0, l68, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l68, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l68, 12u32, 1i32)?;
            l69 = l68;
            l70 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l71 = s_i32_0;
            ops::i32_store(vm, 0, l71, 0u32, l69)?;
            ops::i64_store(vm, 0, l71, 8u32, l70)?;
            l72 = l71;
            l73 = l66;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
            l74 = s_i32_0;
            ops::i32_store(vm, 0, l74, 0u32, l67)?;
            ops::i32_store(vm, 0, l74, 4u32, l72)?;
            ops::i32_store(vm, 0, l74, 8u32, l73)?;
            l75 = l74;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l75));
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l65, 4u32)?;
            l76 = s_i32_0;
            s_i32_0 = l76;
        }
    }
    l77 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l18, 0u32)?;
    s_i32_1 = ops::i32_load(vm, 0, l31, 0u32)?;
    s_i32_2 = ops::i32_load(vm, 0, l77, 0u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, s_i32_1, s_i32_2, host)?;
    s_i64_1 = ops::i64_load(vm, 0, l77, 8u32)?;
    let __t6 = s_i32_0;
    let __t7 = s_i64_1;
    return dispatch.tail_step_p_i32_i64_ret_i32(c_map, 8usize, __t6, __t7);
    }

    #[inline(never)]
    pub fn f_b72bc73f6379(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_b72bc73f6379_step(vm, dispatch, g_map, c_map, p0, p1, p2, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_97c54496e7bd_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = p2;
    let mut l3: i64 = 0i64;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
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
    let mut l20: i32 = 0i32;
    let mut l21: i32 = 0i32;
    let mut l22: i32 = 0i32;
    let mut l23: i32 = 0i32;
    let mut l24: i64 = 0i64;
    let mut l25: i32 = 0i32;
    let mut l26: i32 = 0i32;
    let mut l27: i32 = 0i32;
    let mut l28: i32 = 0i32;
    let mut l29: i32 = 0i32;
    let mut l30: i32 = 0i32;
    let mut l31: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, ops::i64_add(l1, 1i64), host)?;
    l3 = s_i64_0;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l3, host)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l4, 0u32)?;
    'blk_1: {
        if ops::i32_eq(s_i32_0, 22i32) != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = 0i32;
        }
    }
    l5 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i64_i32_i32_ret_i32(vm, c_map, 3usize, l0, l3, l5, l2, host)?;
    l6 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l6, 0u32)?;
    'blk_2: {
        if ops::i32_eq(s_i32_0, 1i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l6, 8u32)?;
            l7 = s_i32_0;
            l8 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l9 = s_i32_0;
            ops::i32_store(vm, 0, l9, 0u32, ops::i32_add(l9, 16i32))?;
            ops::i32_store(vm, 0, l9, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l9, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l9, 12u32, 1i32)?;
            l10 = l9;
            l11 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l12 = s_i32_0;
            ops::i32_store(vm, 0, l12, 0u32, l10)?;
            ops::i64_store(vm, 0, l12, 8u32, l11)?;
            l13 = l12;
            l14 = l7;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
            l15 = s_i32_0;
            ops::i32_store(vm, 0, l15, 0u32, l8)?;
            ops::i32_store(vm, 0, l15, 4u32, l13)?;
            ops::i32_store(vm, 0, l15, 8u32, l14)?;
            l16 = l15;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l16));
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l6, 4u32)?;
            l17 = s_i32_0;
            s_i32_0 = l17;
        }
    }
    l18 = s_i32_0;
    s_i64_1 = ops::i64_load(vm, 0, l18, 8u32)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 5usize, l0, s_i64_1, l2, host)?;
    l19 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l19, 0u32)?;
    'blk_3: {
        if ops::i32_eq(s_i32_0, 1i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l19, 8u32)?;
            l20 = s_i32_0;
            l21 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l22 = s_i32_0;
            ops::i32_store(vm, 0, l22, 0u32, ops::i32_add(l22, 16i32))?;
            ops::i32_store(vm, 0, l22, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l22, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l22, 12u32, 1i32)?;
            l23 = l22;
            l24 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l25 = s_i32_0;
            ops::i32_store(vm, 0, l25, 0u32, l23)?;
            ops::i64_store(vm, 0, l25, 8u32, l24)?;
            l26 = l25;
            l27 = l20;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
            l28 = s_i32_0;
            ops::i32_store(vm, 0, l28, 0u32, l21)?;
            ops::i32_store(vm, 0, l28, 4u32, l26)?;
            ops::i32_store(vm, 0, l28, 8u32, l27)?;
            l29 = l28;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l29));
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l19, 4u32)?;
            l30 = s_i32_0;
            s_i32_0 = l30;
        }
    }
    l31 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l18, 0u32)?;
    s_i32_1 = ops::i32_load(vm, 0, l31, 0u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, s_i32_0, s_i32_1, host)?;
    s_i64_1 = ops::i64_load(vm, 0, l31, 8u32)?;
    let __t0 = s_i32_0;
    let __t1 = s_i64_1;
    return dispatch.tail_step_p_i32_i64_ret_i32(c_map, 7usize, __t0, __t1);
    }

    #[inline(never)]
    pub fn f_97c54496e7bd(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_97c54496e7bd_step(vm, dispatch, g_map, c_map, p0, p1, p2, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_d48c1a7e9e76_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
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
    let mut l17: i32 = 0i32;
    let mut l18: i32 = 0i32;
    let mut l19: i32 = 0i32;
    let mut l20: i32 = 0i32;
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
    let mut l31: i32 = 0i32;
    let mut l32: i32 = 0i32;
    let mut l33: i64 = 0i64;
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
    let mut l47: i64 = 0i64;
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
    let mut l61: i32 = 0i32;
    let mut l62: i32 = 0i32;
    let mut l63: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 1usize, l0, ops::i64_add(l1, 1i64), l2, host)?;
    l3 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l3, 0u32)?;
    'blk_1: {
        if ops::i32_eq(s_i32_0, 1i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l3, 8u32)?;
            l4 = s_i32_0;
            l5 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l6 = s_i32_0;
            ops::i32_store(vm, 0, l6, 0u32, ops::i32_add(l6, 16i32))?;
            ops::i32_store(vm, 0, l6, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l6, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l6, 12u32, 1i32)?;
            l7 = l6;
            l8 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l9 = s_i32_0;
            ops::i32_store(vm, 0, l9, 0u32, l7)?;
            ops::i64_store(vm, 0, l9, 8u32, l8)?;
            l10 = l9;
            l11 = l4;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l12 = s_i32_0;
            ops::i32_store(vm, 0, l12, 0u32, l5)?;
            ops::i32_store(vm, 0, l12, 4u32, l10)?;
            ops::i32_store(vm, 0, l12, 8u32, l11)?;
            l13 = l12;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l13));
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l3, 4u32)?;
            l14 = s_i32_0;
            s_i32_0 = l14;
        }
    }
    l15 = s_i32_0;
    s_i64_1 = ops::i64_load(vm, 0, l15, 8u32)?;
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 3usize, l0, s_i64_1, host)?;
    l16 = s_i64_0;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l0, l16, host)?;
    l17 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l17, 0u32)?;
    'blk_2: {
        if ops::i32_eq(s_i32_0, 4i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l17, 12u32)?;
            l18 = s_i32_0;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 18i32, host)?;
            l19 = s_i32_1;
            ops::i32_store(vm, 0, l19, 0u32, ops::i32_add(l19, 16i32))?;
            ops::i32_store(vm, 0, l19, 4u32, 2i32)?;
            ops::i32_store(vm, 0, l19, 8u32, 2i32)?;
            ops::i32_store(vm, 0, l19, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l19, 16u32, 97i32)?;
            ops::i32_store8(vm, 0, l19, 17u32, 115i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l18, l19, host)?;
        } else {
            s_i32_0 = 0i32;
        }
    }
    l20 = s_i32_0;
    'blk_3: {
        if ops::i32_eqz(l20) != 0 {
            l21 = 11i32;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
            l22 = s_i32_2;
            ops::i32_store(vm, 0, l22, 0u32, l21)?;
            let __t0 = l0;
            let __t1 = l16;
            let __t2 = l22;
            return dispatch.tail_step_p_i32_i64_i32_ret_i32(c_map, 6usize, __t0, __t1, __t2);
        } else {
        }
    }
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 3usize, l0, ops::i64_add(l16, 1i64), host)?;
    l23 = s_i64_0;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, s_i32_0, host)?;
    l24 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l0, l23, host)?;
    l25 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l25, 0u32)?;
    'blk_4: {
        if ops::i32_eq(s_i32_0, 5i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l25, 16u32)?;
            l26 = s_i32_0;
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = 0i32;
        }
    }
    l27 = s_i32_0;
    'blk_5: {
        if ops::i32_eqz(l27) != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 8usize, l0, l23, l2, host)?;
            l28 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l28, 0u32)?;
            'blk_6: {
                if ops::i32_eq(s_i32_0, 1i32) != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l28, 8u32)?;
                    l29 = s_i32_0;
                    l30 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l31 = s_i32_0;
                    ops::i32_store(vm, 0, l31, 0u32, ops::i32_add(l31, 16i32))?;
                    ops::i32_store(vm, 0, l31, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l31, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l31, 12u32, 1i32)?;
                    l32 = l31;
                    l33 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l34 = s_i32_0;
                    ops::i32_store(vm, 0, l34, 0u32, l32)?;
                    ops::i64_store(vm, 0, l34, 8u32, l33)?;
                    l35 = l34;
                    l36 = l29;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                    l37 = s_i32_0;
                    ops::i32_store(vm, 0, l37, 0u32, l30)?;
                    ops::i32_store(vm, 0, l37, 4u32, l35)?;
                    ops::i32_store(vm, 0, l37, 8u32, l36)?;
                    l38 = l37;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l38));
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l28, 4u32)?;
                    l39 = s_i32_0;
                    s_i32_0 = l39;
                }
            }
            l40 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l40, 0u32)?;
            l24 = s_i32_0;
            s_i64_1 = ops::i64_load(vm, 0, l40, 8u32)?;
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 3usize, l0, s_i64_1, host)?;
            l23 = s_i64_0;
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l0, l23, host)?;
    l41 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l41, 0u32)?;
    'blk_7: {
        if ops::i32_eq(s_i32_0, 5i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l41, 16u32)?;
            l42 = s_i32_0;
            s_i32_0 = l42;
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l41, 0u32)?;
            'blk_8: {
                if ops::i32_eq(s_i32_0, 4i32) != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l41, 12u32)?;
                    l43 = s_i32_0;
                    s_i32_0 = l43;
                } else {
                    l44 = 12i32;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                    l45 = s_i32_2;
                    ops::i32_store(vm, 0, l45, 0u32, l44)?;
                    let __t3 = l0;
                    let __t4 = l23;
                    let __t5 = l45;
                    return dispatch.tail_step_p_i32_i64_i32_ret_i32(c_map, 6usize, __t3, __t4, __t5);
                }
            }
        }
    }
    l46 = s_i32_0;
    vm.deduct_1(host)?;
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 3usize, l0, ops::i64_add(l23, 1i64), host)?;
    l47 = s_i64_0;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l0, l47, host)?;
    l48 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l48, 0u32)?;
    'blk_9: {
        if ops::i32_eq(s_i32_0, 23i32) != 0 {
        } else {
            l49 = 15i32;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
            l50 = s_i32_2;
            ops::i32_store(vm, 0, l50, 0u32, l49)?;
            let __t6 = l0;
            let __t7 = l47;
            let __t8 = l50;
            return dispatch.tail_step_p_i32_i64_i32_ret_i32(c_map, 6usize, __t6, __t7, __t8);
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 9usize, l0, ops::i64_add(l47, 1i64), l2, host)?;
    l51 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l51, 0u32)?;
    'blk_10: {
        if ops::i32_eq(s_i32_0, 1i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l51, 8u32)?;
            l52 = s_i32_0;
            l53 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l54 = s_i32_0;
            ops::i32_store(vm, 0, l54, 0u32, ops::i32_add(l54, 16i32))?;
            ops::i32_store(vm, 0, l54, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l54, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l54, 12u32, 1i32)?;
            l55 = l54;
            l56 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l57 = s_i32_0;
            ops::i32_store(vm, 0, l57, 0u32, l55)?;
            ops::i64_store(vm, 0, l57, 8u32, l56)?;
            l58 = l57;
            l59 = l52;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l60 = s_i32_0;
            ops::i32_store(vm, 0, l60, 0u32, l53)?;
            ops::i32_store(vm, 0, l60, 4u32, l58)?;
            ops::i32_store(vm, 0, l60, 8u32, l59)?;
            l61 = l60;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l61));
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l51, 4u32)?;
            l62 = s_i32_0;
            s_i32_0 = l62;
        }
    }
    l63 = s_i32_0;
    s_i32_2 = ops::i32_load(vm, 0, l15, 0u32)?;
    s_i32_3 = ops::i32_load(vm, 0, l63, 0u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 10usize, l24, l46, s_i32_2, s_i32_3, host)?;
    s_i64_1 = ops::i64_load(vm, 0, l63, 8u32)?;
    let __t9 = s_i32_0;
    let __t10 = s_i64_1;
    return dispatch.tail_step_p_i32_i64_ret_i32(c_map, 11usize, __t9, __t10);
    }

    #[inline(never)]
    pub fn f_d48c1a7e9e76(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_d48c1a7e9e76_step(vm, dispatch, g_map, c_map, p0, p1, p2, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_13248c0d9b39_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = p2;
    let mut l3: i64 = 0i64;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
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
    let mut l29: i32 = 0i32;
    let mut l30: i32 = 0i32;
    let mut l31: i32 = 0i32;
    let mut l32: i64 = 0i64;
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
    let mut l45: i64 = 0i64;
    let mut l46: i32 = 0i32;
    let mut l47: i32 = 0i32;
    let mut l48: i32 = 0i32;
    let mut l49: i32 = 0i32;
    let mut l50: i32 = 0i32;
    let mut l51: i32 = 0i32;
    let mut l52: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, ops::i64_add(l1, 1i64), host)?;
    l3 = s_i64_0;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l3, host)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l4, 0u32)?;
    'blk_1: {
        if ops::i32_eq(s_i32_0, 22i32) != 0 {
            let __t0 = l0;
            let __t1 = l3;
            let __t2 = l2;
            return dispatch.tail_step_p_i32_i64_i32_ret_i32(c_map, 3usize, __t0, __t1, __t2);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l0, l3, l2, host)?;
    l5 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l5, 0u32)?;
    'blk_2: {
        if ops::i32_eq(s_i32_0, 1i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l5, 8u32)?;
            l6 = s_i32_0;
            l7 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l8 = s_i32_0;
            ops::i32_store(vm, 0, l8, 0u32, ops::i32_add(l8, 16i32))?;
            ops::i32_store(vm, 0, l8, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l8, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l8, 12u32, 1i32)?;
            l9 = l8;
            l10 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l11 = s_i32_0;
            ops::i32_store(vm, 0, l11, 0u32, l9)?;
            ops::i64_store(vm, 0, l11, 8u32, l10)?;
            l12 = l11;
            l13 = l6;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 12i32, host)?;
            l14 = s_i32_0;
            ops::i32_store(vm, 0, l14, 0u32, l7)?;
            ops::i32_store(vm, 0, l14, 4u32, l12)?;
            ops::i32_store(vm, 0, l14, 8u32, l13)?;
            l15 = l14;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l15));
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l5, 4u32)?;
            l16 = s_i32_0;
            s_i32_0 = l16;
        }
    }
    l17 = s_i32_0;
    s_i64_0 = ops::i64_load(vm, 0, l17, 8u32)?;
    l18 = s_i64_0;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l18, host)?;
    l19 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l19, 0u32)?;
    'blk_3: {
        if ops::i32_eq(s_i32_0, 37i32) != 0 {
        } else {
            l20 = 11i32;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 4i32, host)?;
            l21 = s_i32_2;
            ops::i32_store(vm, 0, l21, 0u32, l20)?;
            let __t3 = l0;
            let __t4 = l18;
            let __t5 = l21;
            return dispatch.tail_step_p_i32_i64_i32_ret_i32(c_map, 6usize, __t3, __t4, __t5);
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, ops::i64_add(l18, 1i64), host)?;
    l22 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l22, 0u32)?;
    'blk_4: {
        if ops::i32_eq(s_i32_0, 4i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l22, 12u32)?;
            l23 = s_i32_0;
            s_i32_0 = l23;
        } else {
            l24 = 12i32;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 4i32, host)?;
            l25 = s_i32_2;
            ops::i32_store(vm, 0, l25, 0u32, l24)?;
            let __t6 = l0;
            let __t7 = ops::i64_add(l18, 1i64);
            let __t8 = l25;
            return dispatch.tail_step_p_i32_i64_i32_ret_i32(c_map, 6usize, __t6, __t7, __t8);
        }
    }
    l26 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 7usize, l0, ops::i64_add(l18, 2i64), l2, host)?;
    l27 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l27, 0u32)?;
    'blk_5: {
        if ops::i32_eq(s_i32_0, 1i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l27, 8u32)?;
            l28 = s_i32_0;
            l29 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l30 = s_i32_0;
            ops::i32_store(vm, 0, l30, 0u32, ops::i32_add(l30, 16i32))?;
            ops::i32_store(vm, 0, l30, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l30, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l30, 12u32, 1i32)?;
            l31 = l30;
            l32 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l33 = s_i32_0;
            ops::i32_store(vm, 0, l33, 0u32, l31)?;
            ops::i64_store(vm, 0, l33, 8u32, l32)?;
            l34 = l33;
            l35 = l28;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 12i32, host)?;
            l36 = s_i32_0;
            ops::i32_store(vm, 0, l36, 0u32, l29)?;
            ops::i32_store(vm, 0, l36, 4u32, l34)?;
            ops::i32_store(vm, 0, l36, 8u32, l35)?;
            l37 = l36;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l37));
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l27, 4u32)?;
            l38 = s_i32_0;
            s_i32_0 = l38;
        }
    }
    l39 = s_i32_0;
    s_i64_1 = ops::i64_load(vm, 0, l39, 8u32)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 8usize, l0, s_i64_1, l2, host)?;
    l40 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l40, 0u32)?;
    'blk_6: {
        if ops::i32_eq(s_i32_0, 1i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l40, 8u32)?;
            l41 = s_i32_0;
            l42 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l43 = s_i32_0;
            ops::i32_store(vm, 0, l43, 0u32, ops::i32_add(l43, 16i32))?;
            ops::i32_store(vm, 0, l43, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l43, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l43, 12u32, 1i32)?;
            l44 = l43;
            l45 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l46 = s_i32_0;
            ops::i32_store(vm, 0, l46, 0u32, l44)?;
            ops::i64_store(vm, 0, l46, 8u32, l45)?;
            l47 = l46;
            l48 = l41;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 12i32, host)?;
            vm.deduct_1(host)?;
            l49 = s_i32_0;
            ops::i32_store(vm, 0, l49, 0u32, l42)?;
            ops::i32_store(vm, 0, l49, 4u32, l47)?;
            ops::i32_store(vm, 0, l49, 8u32, l48)?;
            l50 = l49;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l50));
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l40, 4u32)?;
            l51 = s_i32_0;
            s_i32_0 = l51;
        }
    }
    l52 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l17, 0u32)?;
    s_i32_2 = ops::i32_load(vm, 0, l39, 0u32)?;
    s_i32_3 = ops::i32_load(vm, 0, l52, 0u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 9usize, s_i32_0, l26, s_i32_2, s_i32_3, host)?;
    s_i64_1 = ops::i64_load(vm, 0, l52, 8u32)?;
    let __t9 = s_i32_0;
    let __t10 = s_i64_1;
    return dispatch.tail_step_p_i32_i64_ret_i32(c_map, 10usize, __t9, __t10);
    }

    #[inline(never)]
    pub fn f_13248c0d9b39(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_13248c0d9b39_step(vm, dispatch, g_map, c_map, p0, p1, p2, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_7c102980ce0c_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, p3: i32, p4: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = p3;
    let mut l4: i32 = p4;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i64 = 0i64;
    let mut l8: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l2, 0i64, host)?;
    l5 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l5, 0u32)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l5, 4u32)?;
            l6 = s_i32_0;
            s_i32_0 = l6;
        } else {
            l7 = 1114112i64;
            l8 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l9 = s_i32_0;
            ops::i64_store(vm, 0, l9, 0u32, l7)?;
            ops::i64_store(vm, 0, l9, 8u32, l8)?;
            s_i32_0 = l9;
        }
    }
    l10 = s_i32_0;
    s_i32_2 = ops::i32_load(vm, 0, l2, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 3usize, l2, 1i64, ops::i64_extend_i32_u(s_i32_2), host)?;
    l11 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l11, 0u32)?;
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l11, 4u32)?;
            l12 = s_i32_0;
            s_i32_0 = l12;
        } else {
            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
        }
    }
    l13 = s_i32_0;
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l10, s_i32_1, host)?;
    'blk_3: {
        if s_i32_0 != 0 {
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
            l14 = s_i32_1;
            ops::i32_store(vm, 0, l14, 0u32, ops::i32_add(l14, 16i32))?;
            ops::i32_store(vm, 0, l14, 4u32, 4i32)?;
            ops::i32_store(vm, 0, l14, 8u32, 4i32)?;
            ops::i32_store(vm, 0, l14, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l14, 16u32, 110i32)?;
            ops::i32_store8(vm, 0, l14, 17u32, 111i32)?;
            ops::i32_store8(vm, 0, l14, 18u32, 110i32)?;
            ops::i32_store8(vm, 0, l14, 19u32, 101i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l3, l14, host)?;
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_4: {
        if s_i32_0 != 0 {
            s_i32_0 = vm.get_mapped_i32(g_map, 2usize)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, l13, host)?;
            let __t0 = s_i32_0;
            let __t1 = l1;
            return dispatch.tail_step_p_i32_i64_ret_i32(c_map, 8usize, __t0, __t1);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 9usize, l0, l1, l4, host)?;
    l15 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l15, 0u32)?;
    'blk_5: {
        if ops::i32_eq(s_i32_0, 1i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l15, 8u32)?;
            l16 = s_i32_0;
            l17 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l18 = s_i32_0;
            ops::i32_store(vm, 0, l18, 0u32, ops::i32_add(l18, 16i32))?;
            ops::i32_store(vm, 0, l18, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l18, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l18, 12u32, 1i32)?;
            l19 = l18;
            l20 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l21 = s_i32_0;
            ops::i32_store(vm, 0, l21, 0u32, l19)?;
            ops::i64_store(vm, 0, l21, 8u32, l20)?;
            l22 = l21;
            l23 = l16;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l24 = s_i32_0;
            ops::i32_store(vm, 0, l24, 0u32, l17)?;
            ops::i32_store(vm, 0, l24, 4u32, l22)?;
            ops::i32_store(vm, 0, l24, 8u32, l23)?;
            l25 = l24;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l25));
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l15, 4u32)?;
            l26 = s_i32_0;
            s_i32_0 = l26;
        }
    }
    l27 = s_i32_0;
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l10, s_i32_1, host)?;
    'blk_6: {
        if s_i32_0 != 0 {
            s_i32_0 = vm.get_mapped_i32(g_map, 3usize)?;
        } else {
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 18i32, host)?;
            l28 = s_i32_1;
            ops::i32_store(vm, 0, l28, 0u32, ops::i32_add(l28, 16i32))?;
            ops::i32_store(vm, 0, l28, 4u32, 2i32)?;
            ops::i32_store(vm, 0, l28, 8u32, 2i32)?;
            ops::i32_store(vm, 0, l28, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l28, 16u32, 111i32)?;
            ops::i32_store8(vm, 0, l28, 17u32, 107i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l3, l28, host)?;
            'blk_7: {
                if s_i32_0 != 0 {
                    s_i32_0 = vm.get_mapped_i32(g_map, 4usize)?;
                } else {
                    s_i32_0 = vm.get_mapped_i32(g_map, 5usize)?;
                }
            }
        }
    }
    l29 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l29, host)?;
    l30 = s_i32_0;
    l31 = l13;
    s_i32_0 = ops::i32_load(vm, 0, l27, 0u32)?;
    l32 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
    l33 = s_i32_0;
    ops::i32_store(vm, 0, l33, 0u32, ops::i32_add(l33, 16i32))?;
    ops::i32_store(vm, 0, l33, 4u32, 3i32)?;
    ops::i32_store(vm, 0, l33, 8u32, 3i32)?;
    ops::i32_store(vm, 0, l33, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l33, 16u32, l30)?;
    ops::i32_store(vm, 0, l33, 20u32, l31)?;
    ops::i32_store(vm, 0, l33, 24u32, l32)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l33, host)?;
    s_i64_1 = ops::i64_load(vm, 0, l27, 8u32)?;
    let __t2 = s_i32_0;
    let __t3 = s_i64_1;
    return dispatch.tail_step_p_i32_i64_ret_i32(c_map, 8usize, __t2, __t3);
    }

    #[inline(never)]
    pub fn f_7c102980ce0c(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, p3: i32, p4: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_7c102980ce0c_step(vm, dispatch, g_map, c_map, p0, p1, p2, p3, p4, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_63f291e50591(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = p3;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i64 = 0i64;
    let mut l7: i64 = 0i64;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut l10: i32 = 0i32;
    let mut l11: i32 = 0i32;
    let mut l12: i32 = 0i32;
    let mut l13: i32 = 0i32;
    let mut l14: i64 = 0i64;
    let mut l15: i32 = 0i32;
    let mut l16: i32 = 0i32;
    let mut l17: i32 = 0i32;
    let mut l18: i32 = 0i32;
    let mut l19: i32 = 0i32;
    let mut l20: i64 = 0i64;
    let mut l21: i64 = 0i64;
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
    let mut l37: i64 = 0i64;
    let mut l38: i32 = 0i32;
    let mut l39: i32 = 0i32;
    let mut l40: i32 = 0i32;
    let mut l41: i32 = 0i32;
    let mut l42: i32 = 0i32;
    let mut l43: i32 = 0i32;
    let mut l44: i32 = 0i32;
    let mut l45: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l2, 0i64, host)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l4, 0u32)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l4, 4u32)?;
            l5 = s_i32_0;
            s_i32_0 = l5;
        } else {
            l6 = 1114112i64;
            l7 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l8 = s_i32_0;
            ops::i64_store(vm, 0, l8, 0u32, l6)?;
            ops::i64_store(vm, 0, l8, 8u32, l7)?;
            s_i32_0 = l8;
        }
    }
    l9 = s_i32_0;
    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l9, s_i32_1, host)?;
    'blk_2: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l10 = 0i32;
            l11 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l12 = s_i32_0;
            ops::i32_store(vm, 0, l12, 0u32, ops::i32_add(l12, 16i32))?;
            ops::i32_store(vm, 0, l12, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l12, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l12, 12u32, 1i32)?;
            l13 = l12;
            l14 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l15 = s_i32_0;
            ops::i32_store(vm, 0, l15, 0u32, l13)?;
            ops::i64_store(vm, 0, l15, 8u32, l14)?;
            l16 = l15;
            l17 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
            l18 = s_i32_0;
            ops::i32_store(vm, 0, l18, 0u32, l17)?;
            l19 = l18;
            l20 = 0i64;
            l21 = 0i64;
            l22 = 0i32;
            l23 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
            l24 = s_i32_0;
            ops::i64_store(vm, 0, l24, 0u32, l20)?;
            ops::i64_store(vm, 0, l24, 8u32, l21)?;
            ops::i32_store(vm, 0, l24, 16u32, l22)?;
            ops::i32_store(vm, 0, l24, 20u32, l23)?;
            l25 = l24;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l26 = s_i32_0;
            ops::i32_store(vm, 0, l26, 0u32, ops::i32_add(l26, 16i32))?;
            ops::i32_store(vm, 0, l26, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l26, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l26, 12u32, 1i32)?;
            l27 = l26;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l28 = s_i32_0;
            ops::i32_store(vm, 0, l28, 0u32, l19)?;
            ops::i32_store(vm, 0, l28, 4u32, l25)?;
            ops::i32_store(vm, 0, l28, 8u32, l27)?;
            l29 = l28;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l30 = s_i32_0;
            ops::i32_store(vm, 0, l30, 0u32, l11)?;
            ops::i32_store(vm, 0, l30, 4u32, l16)?;
            ops::i32_store(vm, 0, l30, 8u32, l29)?;
            l31 = l30;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l32 = s_i32_0;
            ops::i32_store8(vm, 0, l32, 0u32, l10)?;
            ops::i32_store(vm, 0, l32, 4u32, l31)?;
            l33 = l32;
            return Ok(l33);
        } else {
        }
    }
    s_i32_2 = ops::i32_load(vm, 0, l2, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 4usize, l2, 1i64, ops::i64_extend_i32_u(s_i32_2), host)?;
    l34 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l34, 0u32)?;
    'blk_3: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l34, 4u32)?;
            l35 = s_i32_0;
            s_i32_0 = l35;
        } else {
            s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_0, host)?;
        }
    }
    l36 = s_i32_0;
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 6usize, l0, ops::i64_add(l1, 1i64), host)?;
    l37 = s_i64_0;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l0, l37, host)?;
    l38 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l38, 0u32)?;
    'blk_4: {
        if ops::i32_eq(s_i32_0, 24i32) != 0 {
            l39 = 1i32;
            s_i32_0 = dispatch.call_p_i32_i64_i32_i32_ret_i32(vm, c_map, 8usize, l0, l37, l36, l3, host)?;
            l40 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l41 = s_i32_0;
            ops::i32_store8(vm, 0, l41, 0u32, l39)?;
            ops::i32_store(vm, 0, l41, 4u32, l40)?;
            s_i32_0 = l41;
        } else {
            l42 = 1i32;
            s_i32_0 = dispatch.call_p_i32_i64_i32_i32_ret_i32(vm, c_map, 9usize, l0, ops::i64_add(l1, 1i64), l36, l3, host)?;
            l43 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l44 = s_i32_0;
            ops::i32_store8(vm, 0, l44, 0u32, l42)?;
            ops::i32_store(vm, 0, l44, 4u32, l43)?;
            s_i32_0 = l44;
        }
    }
    l45 = s_i32_0;
    return Ok(l45);
    }

    #[inline(never)]
    pub fn f_9fa84a78c802_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = p3;
    let mut l4: i64 = 0i64;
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
    let mut l19: i64 = 0i64;
    let mut l20: i32 = 0i32;
    let mut l21: i32 = 0i32;
    let mut l22: i32 = 0i32;
    let mut l23: i32 = 0i32;
    let mut l24: i32 = 0i32;
    let mut l25: i64 = 0i64;
    let mut l26: i64 = 0i64;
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
    let mut l61: i32 = 0i32;
    let mut l62: i64 = 0i64;
    let mut l63: i64 = 0i64;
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
    let mut l76: i32 = 0i32;
    let mut l77: i32 = 0i32;
    let mut l78: i32 = 0i32;
    let mut l79: i32 = 0i32;
    let mut l80: i32 = 0i32;
    let mut l81: i32 = 0i32;
    let mut l82: i32 = 0i32;
    let mut l83: i32 = 0i32;
    let mut l84: i64 = 0i64;
    let mut l85: i32 = 0i32;
    let mut l86: i32 = 0i32;
    let mut l87: i32 = 0i32;
    let mut l88: i32 = 0i32;
    let mut l89: i32 = 0i32;
    let mut l90: i64 = 0i64;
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
    let mut l105: i32 = 0i32;
    let mut l106: i32 = 0i32;
    let mut l107: i64 = 0i64;
    let mut l108: i32 = 0i32;
    let mut l109: i32 = 0i32;
    let mut l110: i32 = 0i32;
    let mut l111: i32 = 0i32;
    let mut l112: i32 = 0i32;
    let mut l113: i64 = 0i64;
    let mut l114: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l4 = ops::i64_add(l1, 1i64);
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 21i32, host)?;
    l5 = s_i32_1;
    ops::i32_store(vm, 0, l5, 0u32, ops::i32_add(l5, 16i32))?;
    ops::i32_store(vm, 0, l5, 4u32, 5i32)?;
    ops::i32_store(vm, 0, l5, 8u32, 5i32)?;
    ops::i32_store(vm, 0, l5, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l5, 16u32, 101i32)?;
    ops::i32_store8(vm, 0, l5, 17u32, 114i32)?;
    ops::i32_store8(vm, 0, l5, 18u32, 114i32)?;
    ops::i32_store8(vm, 0, l5, 19u32, 111i32)?;
    ops::i32_store8(vm, 0, l5, 20u32, 114i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l2, l5, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, l4, host)?;
            l6 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l6, 0u32)?;
            'blk_2: {
                if ops::i32_eq(s_i32_0, 35i32) != 0 {
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, ops::i64_add(l1, 2i64), host)?;
                    l7 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l7, 0u32)?;
                    'blk_3: {
                        if ops::i32_eq(s_i32_0, 4i32) != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l7, 12u32)?;
                            l8 = s_i32_0;
                            l9 = 1i32;
                            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l8, host)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, s_i32_0, s_i32_1, host)?;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, s_i32_0, ops::i64_add(l1, 3i64), host)?;
                            l10 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                            l11 = s_i32_0;
                            ops::i32_store8(vm, 0, l11, 0u32, l9)?;
                            ops::i32_store(vm, 0, l11, 4u32, l10)?;
                            l12 = l11;
                            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l12));
                        } else {
                        }
                    }
                } else {
                }
            }
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 8usize, l0, l1, l3, host)?;
    l13 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l13, 0u32)?;
    'blk_4: {
        if ops::i32_eq(s_i32_0, 1i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l13, 8u32)?;
            l14 = s_i32_0;
            l15 = 0i32;
            l16 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l17 = s_i32_0;
            ops::i32_store(vm, 0, l17, 0u32, ops::i32_add(l17, 16i32))?;
            ops::i32_store(vm, 0, l17, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l17, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l17, 12u32, 1i32)?;
            l18 = l17;
            l19 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l20 = s_i32_0;
            ops::i32_store(vm, 0, l20, 0u32, l18)?;
            ops::i64_store(vm, 0, l20, 8u32, l19)?;
            l21 = l20;
            l22 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 4i32, host)?;
            l23 = s_i32_0;
            ops::i32_store(vm, 0, l23, 0u32, l22)?;
            l24 = l23;
            l25 = 0i64;
            l26 = 0i64;
            l27 = 0i32;
            l28 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 24i32, host)?;
            l29 = s_i32_0;
            ops::i64_store(vm, 0, l29, 0u32, l25)?;
            ops::i64_store(vm, 0, l29, 8u32, l26)?;
            ops::i32_store(vm, 0, l29, 16u32, l27)?;
            ops::i32_store(vm, 0, l29, 20u32, l28)?;
            l30 = l29;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l31 = s_i32_0;
            ops::i32_store(vm, 0, l31, 0u32, ops::i32_add(l31, 16i32))?;
            ops::i32_store(vm, 0, l31, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l31, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l31, 12u32, 1i32)?;
            l32 = l31;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
            l33 = s_i32_0;
            ops::i32_store(vm, 0, l33, 0u32, l24)?;
            ops::i32_store(vm, 0, l33, 4u32, l30)?;
            ops::i32_store(vm, 0, l33, 8u32, l32)?;
            l34 = l33;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
            l35 = s_i32_0;
            ops::i32_store(vm, 0, l35, 0u32, l16)?;
            ops::i32_store(vm, 0, l35, 4u32, l21)?;
            ops::i32_store(vm, 0, l35, 8u32, l34)?;
            l36 = l35;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
            l37 = s_i32_0;
            ops::i32_store8(vm, 0, l37, 0u32, l15)?;
            ops::i32_store(vm, 0, l37, 4u32, l36)?;
            l38 = l37;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l38));
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l13, 4u32)?;
            l39 = s_i32_0;
            s_i32_0 = l39;
        }
    }
    l40 = s_i32_0;
    s_i64_0 = ops::i64_load(vm, 0, l40, 8u32)?;
    l41 = s_i64_0;
    s_i32_0 = ops::i32_load(vm, 0, l40, 0u32)?;
    l42 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, l41, host)?;
    l43 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l43, 0u32)?;
    'blk_5: {
        if ops::i32_eq(s_i32_0, 37i32) != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, ops::i64_add(l41, 1i64), host)?;
            l44 = s_i32_0;
            vm.deduct_1(host)?;
            s_i32_0 = ops::i32_load(vm, 0, l44, 0u32)?;
            'blk_6: {
                if ops::i32_eq(s_i32_0, 4i32) != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l44, 12u32)?;
                    l45 = s_i32_0;
                    l46 = 1i32;
                    l47 = 1i32;
                    l48 = l42;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                    l49 = s_i32_0;
                    ops::i32_store8(vm, 0, l49, 0u32, l47)?;
                    ops::i32_store(vm, 0, l49, 4u32, l48)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l49, l45, host)?;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, s_i32_0, ops::i64_add(l41, 2i64), host)?;
                    l50 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                    l51 = s_i32_0;
                    ops::i32_store8(vm, 0, l51, 0u32, l46)?;
                    ops::i32_store(vm, 0, l51, 4u32, l50)?;
                    s_i32_0 = l51;
                } else {
                    l52 = 0i32;
                    l53 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l54 = s_i32_0;
                    ops::i32_store(vm, 0, l54, 0u32, ops::i32_add(l54, 16i32))?;
                    ops::i32_store(vm, 0, l54, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l54, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l54, 12u32, 1i32)?;
                    l55 = l54;
                    l56 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l57 = s_i32_0;
                    ops::i32_store(vm, 0, l57, 0u32, l55)?;
                    ops::i64_store(vm, 0, l57, 8u32, l56)?;
                    l58 = l57;
                    l59 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 4i32, host)?;
                    l60 = s_i32_0;
                    ops::i32_store(vm, 0, l60, 0u32, l59)?;
                    l61 = l60;
                    l62 = 0i64;
                    l63 = 0i64;
                    l64 = 0i32;
                    l65 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 24i32, host)?;
                    l66 = s_i32_0;
                    ops::i64_store(vm, 0, l66, 0u32, l62)?;
                    ops::i64_store(vm, 0, l66, 8u32, l63)?;
                    ops::i32_store(vm, 0, l66, 16u32, l64)?;
                    ops::i32_store(vm, 0, l66, 20u32, l65)?;
                    l67 = l66;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l68 = s_i32_0;
                    ops::i32_store(vm, 0, l68, 0u32, ops::i32_add(l68, 16i32))?;
                    ops::i32_store(vm, 0, l68, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l68, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l68, 12u32, 1i32)?;
                    l69 = l68;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                    l70 = s_i32_0;
                    ops::i32_store(vm, 0, l70, 0u32, l61)?;
                    ops::i32_store(vm, 0, l70, 4u32, l67)?;
                    ops::i32_store(vm, 0, l70, 8u32, l69)?;
                    l71 = l70;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                    l72 = s_i32_0;
                    ops::i32_store(vm, 0, l72, 0u32, l53)?;
                    ops::i32_store(vm, 0, l72, 4u32, l58)?;
                    ops::i32_store(vm, 0, l72, 8u32, l71)?;
                    l73 = l72;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                    l74 = s_i32_0;
                    ops::i32_store8(vm, 0, l74, 0u32, l52)?;
                    ops::i32_store(vm, 0, l74, 4u32, l73)?;
                    s_i32_0 = l74;
                }
            }
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l43, 0u32)?;
            'blk_7: {
                if ops::i32_eq(s_i32_0, 34i32) != 0 {
                    vm.deduct_1(host)?;
                    let __t0 = l0;
                    let __t1 = l41;
                    let __t2 = l42;
                    let __t3 = l3;
                    return dispatch.tail_step_p_i32_i64_i32_i32_ret_i32(c_map, 10usize, __t0, __t1, __t2, __t3);
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l43, 0u32)?;
                    vm.deduct_1(host)?;
                    'blk_8: {
                        if ops::i32_eq(s_i32_0, 35i32) != 0 {
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, ops::i64_add(l41, 1i64), host)?;
                            l75 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l75, 0u32)?;
                            'blk_9: {
                                if ops::i32_eq(s_i32_0, 4i32) != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l75, 12u32)?;
                                    l76 = s_i32_0;
                                    l77 = 1i32;
                                    s_i32_0 = dispatch.call_p_i32_i64_i32_i32_i32_ret_i32(vm, c_map, 11usize, l0, ops::i64_add(l41, 2i64), l42, l76, l3, host)?;
                                    l78 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                                    l79 = s_i32_0;
                                    ops::i32_store8(vm, 0, l79, 0u32, l77)?;
                                    ops::i32_store(vm, 0, l79, 4u32, l78)?;
                                    s_i32_0 = l79;
                                } else {
                                    l80 = 0i32;
                                    l81 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                    l82 = s_i32_0;
                                    ops::i32_store(vm, 0, l82, 0u32, ops::i32_add(l82, 16i32))?;
                                    ops::i32_store(vm, 0, l82, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l82, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l82, 12u32, 1i32)?;
                                    l83 = l82;
                                    l84 = 0i64;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                    l85 = s_i32_0;
                                    ops::i32_store(vm, 0, l85, 0u32, l83)?;
                                    ops::i64_store(vm, 0, l85, 8u32, l84)?;
                                    l86 = l85;
                                    l87 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 4i32, host)?;
                                    l88 = s_i32_0;
                                    ops::i32_store(vm, 0, l88, 0u32, l87)?;
                                    l89 = l88;
                                    l90 = 0i64;
                                    l91 = 0i64;
                                    l92 = 0i32;
                                    l93 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 24i32, host)?;
                                    l94 = s_i32_0;
                                    ops::i64_store(vm, 0, l94, 0u32, l90)?;
                                    ops::i64_store(vm, 0, l94, 8u32, l91)?;
                                    ops::i32_store(vm, 0, l94, 16u32, l92)?;
                                    ops::i32_store(vm, 0, l94, 20u32, l93)?;
                                    l95 = l94;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                    l96 = s_i32_0;
                                    ops::i32_store(vm, 0, l96, 0u32, ops::i32_add(l96, 16i32))?;
                                    ops::i32_store(vm, 0, l96, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l96, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l96, 12u32, 1i32)?;
                                    l97 = l96;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                                    l98 = s_i32_0;
                                    ops::i32_store(vm, 0, l98, 0u32, l89)?;
                                    ops::i32_store(vm, 0, l98, 4u32, l95)?;
                                    ops::i32_store(vm, 0, l98, 8u32, l97)?;
                                    l99 = l98;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                                    l100 = s_i32_0;
                                    ops::i32_store(vm, 0, l100, 0u32, l81)?;
                                    ops::i32_store(vm, 0, l100, 4u32, l86)?;
                                    ops::i32_store(vm, 0, l100, 8u32, l99)?;
                                    l101 = l100;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                                    l102 = s_i32_0;
                                    ops::i32_store8(vm, 0, l102, 0u32, l80)?;
                                    ops::i32_store(vm, 0, l102, 4u32, l101)?;
                                    s_i32_0 = l102;
                                }
                            }
                        } else {
                            l103 = 0i32;
                            l104 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l105 = s_i32_0;
                            ops::i32_store(vm, 0, l105, 0u32, ops::i32_add(l105, 16i32))?;
                            ops::i32_store(vm, 0, l105, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l105, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l105, 12u32, 1i32)?;
                            l106 = l105;
                            l107 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l108 = s_i32_0;
                            ops::i32_store(vm, 0, l108, 0u32, l106)?;
                            ops::i64_store(vm, 0, l108, 8u32, l107)?;
                            l109 = l108;
                            l110 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 4i32, host)?;
                            l111 = s_i32_0;
                            ops::i32_store(vm, 0, l111, 0u32, l110)?;
                            l112 = l111;
                            l113 = 0i64;
                            l114 = 0i64;
                            l115 = 0i32;
                            l116 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 24i32, host)?;
                            l117 = s_i32_0;
                            ops::i64_store(vm, 0, l117, 0u32, l113)?;
                            ops::i64_store(vm, 0, l117, 8u32, l114)?;
                            ops::i32_store(vm, 0, l117, 16u32, l115)?;
                            ops::i32_store(vm, 0, l117, 20u32, l116)?;
                            l118 = l117;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l119 = s_i32_0;
                            ops::i32_store(vm, 0, l119, 0u32, ops::i32_add(l119, 16i32))?;
                            ops::i32_store(vm, 0, l119, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l119, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l119, 12u32, 1i32)?;
                            l120 = l119;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                            l121 = s_i32_0;
                            ops::i32_store(vm, 0, l121, 0u32, l112)?;
                            ops::i32_store(vm, 0, l121, 4u32, l118)?;
                            ops::i32_store(vm, 0, l121, 8u32, l120)?;
                            l122 = l121;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                            l123 = s_i32_0;
                            ops::i32_store(vm, 0, l123, 0u32, l104)?;
                            ops::i32_store(vm, 0, l123, 4u32, l109)?;
                            ops::i32_store(vm, 0, l123, 8u32, l122)?;
                            l124 = l123;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                            l125 = s_i32_0;
                            ops::i32_store8(vm, 0, l125, 0u32, l103)?;
                            ops::i32_store(vm, 0, l125, 4u32, l124)?;
                            s_i32_0 = l125;
                        }
                    }
                }
            }
        }
    }
    l126 = s_i32_0;
    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l126));
    }

    #[inline(never)]
    pub fn f_9fa84a78c802(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_9fa84a78c802_step(vm, dispatch, g_map, c_map, p0, p1, p2, p3, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_45264712a88f_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = p3;
    let mut l4: i64 = 0i64;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut l10: i32 = 0i32;
    let mut l11: i32 = 0i32;
    let mut l12: i32 = 0i32;
    let mut l13: i64 = 0i64;
    let mut l14: i32 = 0i32;
    let mut l15: i64 = 0i64;
    let mut l16: i32 = 0i32;
    let mut l17: i32 = 0i32;
    let mut l18: i32 = 0i32;
    let mut l19: i32 = 0i32;
    let mut l20: i32 = 0i32;
    let mut l21: i64 = 0i64;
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
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l4 = ops::i64_add(l1, 1i64);
    l5 = 0i32;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, l4, host)?;
    l6 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l6, 0u32)?;
    'blk_1: {
        if ops::i32_eq(s_i32_0, 70i32) != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l4, host)?;
            s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 8u32)?;
            'blk_2: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l5 = 1i32;
                    l4 = ops::i64_add(l4, 1i64);
                } else {
                }
            }
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l6, 0u32)?;
            'blk_3: {
                if ops::i32_eq(s_i32_0, 37i32) != 0 {
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l4, host)?;
                    s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 8u32)?;
                    'blk_4: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l4, host)?;
                            s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 9u32)?;
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    'blk_5: {
                        if s_i32_0 != 0 {
                            l5 = 1i32;
                            l4 = ops::i64_add(l4, 1i64);
                        } else {
                        }
                    }
                } else {
                }
            }
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l2, host)?;
    l7 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l7, 0u32)?;
    'blk_6: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l7, 4u32)?;
            l8 = s_i32_0;
            s_i64_0 = 1i64;
        } else {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l2, host)?;
            l9 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l9, 0u32)?;
            'blk_7: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l9, 4u32)?;
                    l10 = s_i32_0;
                    s_i64_0 = 2i64;
                } else {
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l2, host)?;
                    l11 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l11, 0u32)?;
                    'blk_8: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l11, 4u32)?;
                            l12 = s_i32_0;
                            s_i64_0 = 3i64;
                        } else {
                            s_i64_0 = 0i64;
                        }
                    }
                }
            }
        }
    }
    l13 = s_i64_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 6usize, l13, host)?;
    l14 = s_i32_0;
    l15 = 0i64;
    'blk_9: {
        'blk_10: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l15, l13)) != 0 {
                break 'blk_9;
            }
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 7usize, l0, l4, l3, host)?;
            l16 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l16, 0u32)?;
            'blk_11: {
                if ops::i32_eq(s_i32_0, 1i32) != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l16, 8u32)?;
                    l17 = s_i32_0;
                    l18 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
                    l19 = s_i32_0;
                    ops::i32_store(vm, 0, l19, 0u32, ops::i32_add(l19, 16i32))?;
                    ops::i32_store(vm, 0, l19, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l19, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l19, 12u32, 1i32)?;
                    l20 = l19;
                    l21 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
                    l22 = s_i32_0;
                    ops::i32_store(vm, 0, l22, 0u32, l20)?;
                    ops::i64_store(vm, 0, l22, 8u32, l21)?;
                    l23 = l22;
                    l24 = l17;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 12i32, host)?;
                    l25 = s_i32_0;
                    ops::i32_store(vm, 0, l25, 0u32, l18)?;
                    ops::i32_store(vm, 0, l25, 4u32, l23)?;
                    ops::i32_store(vm, 0, l25, 8u32, l24)?;
                    l26 = l25;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l26));
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l16, 4u32)?;
                    l27 = s_i32_0;
                    s_i32_0 = l27;
                }
            }
            l28 = s_i32_0;
            s_i32_1 = ops::i32_load(vm, 0, l28, 0u32)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l14, s_i32_1, host)?;
            s_i64_0 = ops::i64_load(vm, 0, l28, 8u32)?;
            l4 = s_i64_0;
            l15 = ops::i64_add(l15, 1i64);
            continue 'blk_10;
            break 'blk_10;
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l14, host)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l2, s_i32_1, host)?;
    l29 = s_i32_0;
    'blk_12: {
        if l5 != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, l29, host)?;
        } else {
            s_i32_0 = l29;
        }
    }
    let __t0 = s_i32_0;
    let __t1 = l4;
    return dispatch.tail_step_p_i32_i64_ret_i32(c_map, 13usize, __t0, __t1);
    }

    #[inline(never)]
    pub fn f_45264712a88f(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_45264712a88f_step(vm, dispatch, g_map, c_map, p0, p1, p2, p3, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_c362d4354050_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = p3;
    let mut l4: i64 = 0i64;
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
    let mut l16: i64 = 0i64;
    let mut l17: i32 = 0i32;
    let mut l18: i32 = 0i32;
    let mut l19: i32 = 0i32;
    let mut l20: i32 = 0i32;
    let mut l21: i32 = 0i32;
    let mut l22: i32 = 0i32;
    let mut l23: i32 = 0i32;
    let mut l24: i64 = 0i64;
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
    let mut l37: i64 = 0i64;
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
    let mut l51: i32 = 0i32;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l4 = ops::i64_add(l1, 1i64);
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
    l5 = s_i32_1;
    ops::i32_store(vm, 0, l5, 0u32, ops::i32_add(l5, 16i32))?;
    ops::i32_store(vm, 0, l5, 4u32, 4i32)?;
    ops::i32_store(vm, 0, l5, 8u32, 4i32)?;
    ops::i32_store(vm, 0, l5, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l5, 16u32, 116i32)?;
    ops::i32_store8(vm, 0, l5, 17u32, 114i32)?;
    ops::i32_store8(vm, 0, l5, 18u32, 117i32)?;
    ops::i32_store8(vm, 0, l5, 19u32, 101i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l2, l5, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 1i32, host)?;
            let __t0 = s_i32_0;
            let __t1 = l4;
            return dispatch.tail_step_p_i32_i64_ret_i32(c_map, 4usize, __t0, __t1);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 21i32, host)?;
    l6 = s_i32_1;
    ops::i32_store(vm, 0, l6, 0u32, ops::i32_add(l6, 16i32))?;
    ops::i32_store(vm, 0, l6, 4u32, 5i32)?;
    ops::i32_store(vm, 0, l6, 8u32, 5i32)?;
    ops::i32_store(vm, 0, l6, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l6, 16u32, 102i32)?;
    ops::i32_store8(vm, 0, l6, 17u32, 97i32)?;
    ops::i32_store8(vm, 0, l6, 18u32, 108i32)?;
    ops::i32_store8(vm, 0, l6, 19u32, 115i32)?;
    ops::i32_store8(vm, 0, l6, 20u32, 101i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l2, l6, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 0i32, host)?;
            let __t2 = s_i32_0;
            let __t3 = l4;
            return dispatch.tail_step_p_i32_i64_ret_i32(c_map, 4usize, __t2, __t3);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 19i32, host)?;
    l7 = s_i32_1;
    ops::i32_store(vm, 0, l7, 0u32, ops::i32_add(l7, 16i32))?;
    ops::i32_store(vm, 0, l7, 4u32, 3i32)?;
    ops::i32_store(vm, 0, l7, 8u32, 3i32)?;
    ops::i32_store(vm, 0, l7, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l7, 16u32, 110i32)?;
    ops::i32_store8(vm, 0, l7, 17u32, 111i32)?;
    ops::i32_store8(vm, 0, l7, 18u32, 112i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l2, l7, host)?;
    'blk_3: {
        if s_i32_0 != 0 {
            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_0, host)?;
            let __t4 = s_i32_0;
            let __t5 = l4;
            return dispatch.tail_step_p_i32_i64_ret_i32(c_map, 4usize, __t4, __t5);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 21i32, host)?;
    l8 = s_i32_1;
    ops::i32_store(vm, 0, l8, 0u32, ops::i32_add(l8, 16i32))?;
    ops::i32_store(vm, 0, l8, 4u32, 5i32)?;
    ops::i32_store(vm, 0, l8, 8u32, 5i32)?;
    ops::i32_store(vm, 0, l8, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l8, 16u32, 98i32)?;
    ops::i32_store8(vm, 0, l8, 17u32, 114i32)?;
    ops::i32_store8(vm, 0, l8, 18u32, 101i32)?;
    ops::i32_store8(vm, 0, l8, 19u32, 97i32)?;
    ops::i32_store8(vm, 0, l8, 20u32, 107i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l2, l8, host)?;
    'blk_4: {
        if s_i32_0 != 0 {
            s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_0, host)?;
            let __t6 = s_i32_0;
            let __t7 = l4;
            return dispatch.tail_step_p_i32_i64_ret_i32(c_map, 4usize, __t6, __t7);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 24i32, host)?;
    l9 = s_i32_1;
    ops::i32_store(vm, 0, l9, 0u32, ops::i32_add(l9, 16i32))?;
    ops::i32_store(vm, 0, l9, 4u32, 8i32)?;
    ops::i32_store(vm, 0, l9, 8u32, 8i32)?;
    ops::i32_store(vm, 0, l9, 12u32, 1i32)?;
    ops::i64_store(vm, 0, l9, 16u32, 7310870969309884259i64)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l2, l9, host)?;
    'blk_5: {
        if s_i32_0 != 0 {
            s_i32_0 = vm.get_mapped_i32(g_map, 2usize)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_0, host)?;
            let __t8 = s_i32_0;
            let __t9 = l4;
            return dispatch.tail_step_p_i32_i64_ret_i32(c_map, 4usize, __t8, __t9);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 18i32, host)?;
    l10 = s_i32_1;
    ops::i32_store(vm, 0, l10, 0u32, ops::i32_add(l10, 16i32))?;
    ops::i32_store(vm, 0, l10, 4u32, 2i32)?;
    ops::i32_store(vm, 0, l10, 8u32, 2i32)?;
    ops::i32_store(vm, 0, l10, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l10, 16u32, 100i32)?;
    ops::i32_store8(vm, 0, l10, 17u32, 111i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l2, l10, host)?;
    'blk_6: {
        if s_i32_0 != 0 {
            let __t10 = l0;
            let __t11 = l4;
            let __t12 = 0i32;
            let __t13 = l3;
            return dispatch.tail_step_p_i32_i64_i32_i32_ret_i32(c_map, 6usize, __t10, __t11, __t12, __t13);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 18i32, host)?;
    l11 = s_i32_1;
    ops::i32_store(vm, 0, l11, 0u32, ops::i32_add(l11, 16i32))?;
    ops::i32_store(vm, 0, l11, 4u32, 2i32)?;
    ops::i32_store(vm, 0, l11, 8u32, 2i32)?;
    ops::i32_store(vm, 0, l11, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l11, 16u32, 105i32)?;
    ops::i32_store8(vm, 0, l11, 17u32, 102i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l2, l11, host)?;
    'blk_7: {
        if s_i32_0 != 0 {
            let __t14 = l0;
            let __t15 = l1;
            let __t16 = l3;
            return dispatch.tail_step_p_i32_i64_i32_ret_i32(c_map, 7usize, __t14, __t15, __t16);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 21i32, host)?;
    l12 = s_i32_1;
    ops::i32_store(vm, 0, l12, 0u32, ops::i32_add(l12, 16i32))?;
    vm.deduct_1(host)?;
    ops::i32_store(vm, 0, l12, 4u32, 5i32)?;
    ops::i32_store(vm, 0, l12, 8u32, 5i32)?;
    ops::i32_store(vm, 0, l12, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l12, 16u32, 119i32)?;
    ops::i32_store8(vm, 0, l12, 17u32, 104i32)?;
    ops::i32_store8(vm, 0, l12, 18u32, 105i32)?;
    ops::i32_store8(vm, 0, l12, 19u32, 108i32)?;
    ops::i32_store8(vm, 0, l12, 20u32, 101i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l2, l12, host)?;
    'blk_8: {
        if s_i32_0 != 0 {
            let __t17 = l0;
            let __t18 = l1;
            let __t19 = l3;
            return dispatch.tail_step_p_i32_i64_i32_ret_i32(c_map, 8usize, __t17, __t18, __t19);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 23i32, host)?;
    l13 = s_i32_1;
    ops::i32_store(vm, 0, l13, 0u32, ops::i32_add(l13, 16i32))?;
    ops::i32_store(vm, 0, l13, 4u32, 7i32)?;
    ops::i32_store(vm, 0, l13, 8u32, 7i32)?;
    ops::i32_store(vm, 0, l13, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l13, 16u32, 102i32)?;
    ops::i32_store8(vm, 0, l13, 17u32, 111i32)?;
    ops::i32_store8(vm, 0, l13, 18u32, 114i32)?;
    ops::i32_store8(vm, 0, l13, 19u32, 101i32)?;
    ops::i32_store8(vm, 0, l13, 20u32, 97i32)?;
    ops::i32_store8(vm, 0, l13, 21u32, 99i32)?;
    ops::i32_store8(vm, 0, l13, 22u32, 104i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l2, l13, host)?;
    'blk_9: {
        if s_i32_0 != 0 {
            let __t20 = l0;
            let __t21 = l1;
            let __t22 = l3;
            return dispatch.tail_step_p_i32_i64_i32_ret_i32(c_map, 9usize, __t20, __t21, __t22);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 19i32, host)?;
    l14 = s_i32_1;
    ops::i32_store(vm, 0, l14, 0u32, ops::i32_add(l14, 16i32))?;
    ops::i32_store(vm, 0, l14, 4u32, 3i32)?;
    ops::i32_store(vm, 0, l14, 8u32, 3i32)?;
    ops::i32_store(vm, 0, l14, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l14, 16u32, 118i32)?;
    ops::i32_store8(vm, 0, l14, 17u32, 97i32)?;
    ops::i32_store8(vm, 0, l14, 18u32, 114i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l2, l14, host)?;
    'blk_10: {
        if s_i32_0 != 0 {
            let __t23 = l0;
            let __t24 = l1;
            let __t25 = l3;
            return dispatch.tail_step_p_i32_i64_i32_ret_i32(c_map, 10usize, __t23, __t24, __t25);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
    l15 = s_i32_1;
    ops::i32_store(vm, 0, l15, 0u32, ops::i32_add(l15, 16i32))?;
    ops::i32_store(vm, 0, l15, 4u32, 4i32)?;
    ops::i32_store(vm, 0, l15, 8u32, 4i32)?;
    ops::i32_store(vm, 0, l15, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l15, 16u32, 99i32)?;
    ops::i32_store8(vm, 0, l15, 17u32, 111i32)?;
    ops::i32_store8(vm, 0, l15, 18u32, 110i32)?;
    ops::i32_store8(vm, 0, l15, 19u32, 118i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l2, l15, host)?;
    'blk_11: {
        if s_i32_0 != 0 {
            l16 = l4;
            l17 = 0i32;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 11usize, l0, l4, host)?;
            l18 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l18, 0u32)?;
            'blk_12: {
                if ops::i32_eq(s_i32_0, 70i32) != 0 {
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 12usize, l0, l4, host)?;
                    s_i32_0 = ops::i32_load8_u(vm, 0, s_i32_0, 8u32)?;
                    'blk_13: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l17 = 1i32;
                            l16 = ops::i64_add(l4, 1i64);
                        } else {
                        }
                    }
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 13usize, l0, l16, l3, host)?;
            l19 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l19, 0u32)?;
            'blk_14: {
                if ops::i32_eq(s_i32_0, 1i32) != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l19, 8u32)?;
                    l20 = s_i32_0;
                    l21 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l22 = s_i32_0;
                    ops::i32_store(vm, 0, l22, 0u32, ops::i32_add(l22, 16i32))?;
                    ops::i32_store(vm, 0, l22, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l22, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l22, 12u32, 1i32)?;
                    l23 = l22;
                    l24 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l25 = s_i32_0;
                    ops::i32_store(vm, 0, l25, 0u32, l23)?;
                    ops::i64_store(vm, 0, l25, 8u32, l24)?;
                    l26 = l25;
                    l27 = l20;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                    l28 = s_i32_0;
                    ops::i32_store(vm, 0, l28, 0u32, l21)?;
                    ops::i32_store(vm, 0, l28, 4u32, l26)?;
                    ops::i32_store(vm, 0, l28, 8u32, l27)?;
                    l29 = l28;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l29));
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l19, 4u32)?;
                    l30 = s_i32_0;
                    s_i32_0 = l30;
                }
            }
            l31 = s_i32_0;
            s_i64_1 = ops::i64_load(vm, 0, l31, 8u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 14usize, l0, s_i64_1, l3, host)?;
            l32 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l32, 0u32)?;
            'blk_15: {
                if ops::i32_eq(s_i32_0, 1i32) != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l32, 8u32)?;
                    l33 = s_i32_0;
                    l34 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l35 = s_i32_0;
                    vm.deduct_1(host)?;
                    ops::i32_store(vm, 0, l35, 0u32, ops::i32_add(l35, 16i32))?;
                    ops::i32_store(vm, 0, l35, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l35, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l35, 12u32, 1i32)?;
                    l36 = l35;
                    l37 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l38 = s_i32_0;
                    ops::i32_store(vm, 0, l38, 0u32, l36)?;
                    ops::i64_store(vm, 0, l38, 8u32, l37)?;
                    l39 = l38;
                    l40 = l33;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                    l41 = s_i32_0;
                    ops::i32_store(vm, 0, l41, 0u32, l34)?;
                    ops::i32_store(vm, 0, l41, 4u32, l39)?;
                    ops::i32_store(vm, 0, l41, 8u32, l40)?;
                    l42 = l41;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l42));
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l32, 4u32)?;
                    l43 = s_i32_0;
                    s_i32_0 = l43;
                }
            }
            l44 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l31, 0u32)?;
            s_i32_1 = ops::i32_load(vm, 0, l44, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 15usize, s_i32_0, s_i32_1, host)?;
            vm.deduct_1(host)?;
            l45 = s_i32_0;
            'blk_16: {
                if l17 != 0 {
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 16usize, l45, host)?;
                } else {
                    s_i32_0 = l45;
                }
            }
            s_i64_1 = ops::i64_load(vm, 0, l44, 8u32)?;
            let __t26 = s_i32_0;
            let __t27 = s_i64_1;
            return dispatch.tail_step_p_i32_i64_ret_i32(c_map, 4usize, __t26, __t27);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 11usize, l0, l4, host)?;
    l46 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l46, 0u32)?;
    'blk_17: {
        if ops::i32_eq(s_i32_0, 22i32) != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 17usize, l0, l4, l3, host)?;
            l47 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l47, 0u32)?;
            'blk_18: {
                if ops::i32_eq(s_i32_0, 1i32) != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l47, 8u32)?;
                    l48 = s_i32_0;
                    l49 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l50 = s_i32_0;
                    ops::i32_store(vm, 0, l50, 0u32, ops::i32_add(l50, 16i32))?;
                    ops::i32_store(vm, 0, l50, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l50, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l50, 12u32, 1i32)?;
                    l51 = l50;
                    l52 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l53 = s_i32_0;
                    ops::i32_store(vm, 0, l53, 0u32, l51)?;
                    ops::i64_store(vm, 0, l53, 8u32, l52)?;
                    l54 = l53;
                    l55 = l48;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                    l56 = s_i32_0;
                    ops::i32_store(vm, 0, l56, 0u32, l49)?;
                    ops::i32_store(vm, 0, l56, 4u32, l54)?;
                    ops::i32_store(vm, 0, l56, 8u32, l55)?;
                    s_i32_0 = l56;
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l47, 4u32)?;
                    l57 = s_i32_0;
                    s_i32_1 = ops::i32_load(vm, 0, l57, 0u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 18usize, l2, s_i32_1, host)?;
                    s_i64_1 = ops::i64_load(vm, 0, l57, 8u32)?;
                    let __t28 = s_i32_0;
                    let __t29 = s_i64_1;
                    return dispatch.tail_step_p_i32_i64_ret_i32(c_map, 4usize, __t28, __t29);
                }
            }
            l58 = s_i32_0;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l58));
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_i32_i32_ret_i32(vm, c_map, 19usize, l0, l1, l2, l3, host)?;
    l59 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l59, 0u32)?;
    'blk_19: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l59, 4u32)?;
            l60 = s_i32_0;
            l61 = l60;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l61));
        } else {
        }
    }
    let __t30 = l0;
    let __t31 = l1;
    let __t32 = l2;
    let __t33 = l3;
    return dispatch.tail_step_p_i32_i64_i32_i32_ret_i32(c_map, 20usize, __t30, __t31, __t32, __t33);
    }

    #[inline(never)]
    pub fn f_c362d4354050(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_c362d4354050_step(vm, dispatch, g_map, c_map, p0, p1, p2, p3, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_590566a7b05b_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = p2;
    let mut l3: i64 = 0i64;
    let mut l4: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, l1, host)?;
    l3 = s_i64_0;
    l4 = ops::i64_add(l3, 1i64);
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l3, host)?;
    l5 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l5, 0u32)?;
    'blk_1: {
        if ops::i32_eq(s_i32_0, 13i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l5, 48u32)?;
            l6 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l6, host)?;
            let __t0 = s_i32_0;
            let __t1 = l4;
            return dispatch.tail_step_p_i32_i64_ret_i32(c_map, 4usize, __t0, __t1);
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l5, 0u32)?;
            'blk_2: {
                if ops::i32_eq(s_i32_0, 14i32) != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l5, 52u32)?;
                    l7 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l7, host)?;
                    let __t2 = s_i32_0;
                    let __t3 = l4;
                    return dispatch.tail_step_p_i32_i64_ret_i32(c_map, 4usize, __t2, __t3);
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l5, 0u32)?;
                    'blk_3: {
                        if ops::i32_eq(s_i32_0, 15i32) != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l5, 56u32)?;
                            l8 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l8, host)?;
                            let __t4 = s_i32_0;
                            let __t5 = l4;
                            return dispatch.tail_step_p_i32_i64_ret_i32(c_map, 4usize, __t4, __t5);
                        } else {
                            s_i32_0 = ops::i32_load(vm, 0, l5, 0u32)?;
                            'blk_4: {
                                if ops::i32_eq(s_i32_0, 16i32) != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l5, 60u32)?;
                                    l9 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l9, host)?;
                                    let __t6 = s_i32_0;
                                    let __t7 = l4;
                                    return dispatch.tail_step_p_i32_i64_ret_i32(c_map, 4usize, __t6, __t7);
                                } else {
                                    s_i32_0 = ops::i32_load(vm, 0, l5, 0u32)?;
                                    'blk_5: {
                                        if ops::i32_eq(s_i32_0, 19i32) != 0 {
                                            s_i32_0 = ops::i32_load(vm, 0, l5, 72u32)?;
                                            l10 = s_i32_0;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l10, host)?;
                                            let __t8 = s_i32_0;
                                            let __t9 = l4;
                                            return dispatch.tail_step_p_i32_i64_ret_i32(c_map, 4usize, __t8, __t9);
                                        } else {
                                            s_i32_0 = ops::i32_load(vm, 0, l5, 0u32)?;
                                            'blk_6: {
                                                if ops::i32_eq(s_i32_0, 17i32) != 0 {
                                                    s_i32_0 = ops::i32_load(vm, 0, l5, 64u32)?;
                                                    l11 = s_i32_0;
                                                    let __t10 = l0;
                                                    let __t11 = l3;
                                                    let __t12 = l11;
                                                    let __t13 = 0i32;
                                                    let __t14 = 0i32;
                                                    let __t15 = l2;
                                                    return dispatch.tail_step_p_i32_i64_i32_i32_i32_i32_ret_i32(c_map, 9usize, __t10, __t11, __t12, __t13, __t14, __t15);
                                                } else {
                                                    s_i32_0 = ops::i32_load(vm, 0, l5, 0u32)?;
                                                    'blk_7: {
                                                        if ops::i32_eq(s_i32_0, 18i32) != 0 {
                                                            s_i32_0 = ops::i32_load(vm, 0, l5, 68u32)?;
                                                            l12 = s_i32_0;
                                                            let __t16 = l0;
                                                            let __t17 = l3;
                                                            let __t18 = l12;
                                                            let __t19 = 0i32;
                                                            let __t20 = 1i32;
                                                            let __t21 = l2;
                                                            return dispatch.tail_step_p_i32_i64_i32_i32_i32_i32_ret_i32(c_map, 9usize, __t16, __t17, __t18, __t19, __t20, __t21);
                                                        } else {
                                                            s_i32_0 = ops::i32_load(vm, 0, l5, 0u32)?;
                                                            'blk_8: {
                                                                if ops::i32_eq(s_i32_0, 20i32) != 0 {
                                                                    s_i32_0 = ops::i32_load(vm, 0, l5, 76u32)?;
                                                                    l13 = s_i32_0;
                                                                    let __t22 = l0;
                                                                    let __t23 = l3;
                                                                    let __t24 = l13;
                                                                    let __t25 = 0i32;
                                                                    let __t26 = 0i32;
                                                                    let __t27 = l2;
                                                                    return dispatch.tail_step_p_i32_i64_i32_i32_i32_i32_ret_i32(c_map, 9usize, __t22, __t23, __t24, __t25, __t26, __t27);
                                                                } else {
                                                                    s_i32_0 = ops::i32_load(vm, 0, l5, 0u32)?;
                                                                    'blk_9: {
                                                                        if ops::i32_eq(s_i32_0, 21i32) != 0 {
                                                                            s_i32_0 = ops::i32_load(vm, 0, l5, 80u32)?;
                                                                            l14 = s_i32_0;
                                                                            let __t28 = l0;
                                                                            let __t29 = l3;
                                                                            let __t30 = l14;
                                                                            let __t31 = 1i32;
                                                                            let __t32 = 0i32;
                                                                            let __t33 = l2;
                                                                            return dispatch.tail_step_p_i32_i64_i32_i32_i32_i32_ret_i32(c_map, 9usize, __t28, __t29, __t30, __t31, __t32, __t33);
                                                                        } else {
                                                                            s_i32_0 = ops::i32_load(vm, 0, l5, 0u32)?;
                                                                            'blk_10: {
                                                                                if ops::i32_eq(s_i32_0, 5i32) != 0 {
                                                                                    s_i32_0 = ops::i32_load(vm, 0, l5, 16u32)?;
                                                                                    l15 = s_i32_0;
                                                                                    l16 = 0i32;
                                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, 16i32, host)?;
                                                                                    l17 = s_i32_0;
                                                                                    ops::i32_store(vm, 0, l17, 0u32, ops::i32_add(l17, 16i32))?;
                                                                                    ops::i32_store(vm, 0, l17, 4u32, 0i32)?;
                                                                                    ops::i32_store(vm, 0, l17, 8u32, 0i32)?;
                                                                                    ops::i32_store(vm, 0, l17, 12u32, 1i32)?;
                                                                                    l18 = l17;
                                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, 8i32, host)?;
                                                                                    l19 = s_i32_0;
                                                                                    ops::i32_store8(vm, 0, l19, 0u32, l16)?;
                                                                                    ops::i32_store(vm, 0, l19, 4u32, l18)?;
                                                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l19, l15, host)?;
                                                                                    let __t34 = s_i32_0;
                                                                                    let __t35 = l4;
                                                                                    return dispatch.tail_step_p_i32_i64_ret_i32(c_map, 4usize, __t34, __t35);
                                                                                } else {
                                                                                    s_i32_0 = ops::i32_load(vm, 0, l5, 0u32)?;
                                                                                    'blk_11: {
                                                                                        if ops::i32_eq(s_i32_0, 6i32) != 0 {
                                                                                            s_i32_0 = ops::i32_load(vm, 0, l5, 20u32)?;
                                                                                            l20 = s_i32_0;
                                                                                            l21 = 0i32;
                                                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, 16i32, host)?;
                                                                                            l22 = s_i32_0;
                                                                                            ops::i32_store(vm, 0, l22, 0u32, ops::i32_add(l22, 16i32))?;
                                                                                            ops::i32_store(vm, 0, l22, 4u32, 0i32)?;
                                                                                            ops::i32_store(vm, 0, l22, 8u32, 0i32)?;
                                                                                            ops::i32_store(vm, 0, l22, 12u32, 1i32)?;
                                                                                            l23 = l22;
                                                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, 8i32, host)?;
                                                                                            l24 = s_i32_0;
                                                                                            ops::i32_store8(vm, 0, l24, 0u32, l21)?;
                                                                                            ops::i32_store(vm, 0, l24, 4u32, l23)?;
                                                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l24, l20, host)?;
                                                                                            let __t36 = s_i32_0;
                                                                                            let __t37 = l4;
                                                                                            return dispatch.tail_step_p_i32_i64_ret_i32(c_map, 4usize, __t36, __t37);
                                                                                        } else {
                                                                                            s_i32_0 = ops::i32_load(vm, 0, l5, 0u32)?;
                                                                                            'blk_12: {
                                                                                                if ops::i32_eq(s_i32_0, 8i32) != 0 {
                                                                                                    s_i32_0 = ops::i32_load(vm, 0, l5, 28u32)?;
                                                                                                    l25 = s_i32_0;
                                                                                                    l26 = 0i32;
                                                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, 16i32, host)?;
                                                                                                    l27 = s_i32_0;
                                                                                                    ops::i32_store(vm, 0, l27, 0u32, ops::i32_add(l27, 16i32))?;
                                                                                                    ops::i32_store(vm, 0, l27, 4u32, 0i32)?;
                                                                                                    ops::i32_store(vm, 0, l27, 8u32, 0i32)?;
                                                                                                    ops::i32_store(vm, 0, l27, 12u32, 1i32)?;
                                                                                                    l28 = l27;
                                                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, 8i32, host)?;
                                                                                                    l29 = s_i32_0;
                                                                                                    ops::i32_store8(vm, 0, l29, 0u32, l26)?;
                                                                                                    ops::i32_store(vm, 0, l29, 4u32, l28)?;
                                                                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l29, l25, host)?;
                                                                                                    let __t38 = s_i32_0;
                                                                                                    let __t39 = l4;
                                                                                                    return dispatch.tail_step_p_i32_i64_ret_i32(c_map, 4usize, __t38, __t39);
                                                                                                } else {
                                                                                                    s_i32_0 = ops::i32_load(vm, 0, l5, 0u32)?;
                                                                                                    'blk_13: {
                                                                                                        if ops::i32_eq(s_i32_0, 10i32) != 0 {
                                                                                                            s_i32_0 = ops::i32_load(vm, 0, l5, 36u32)?;
                                                                                                            l30 = s_i32_0;
                                                                                                            l31 = 0i32;
                                                                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, 16i32, host)?;
                                                                                                            l32 = s_i32_0;
                                                                                                            ops::i32_store(vm, 0, l32, 0u32, ops::i32_add(l32, 16i32))?;
                                                                                                            ops::i32_store(vm, 0, l32, 4u32, 0i32)?;
                                                                                                            ops::i32_store(vm, 0, l32, 8u32, 0i32)?;
                                                                                                            ops::i32_store(vm, 0, l32, 12u32, 1i32)?;
                                                                                                            l33 = l32;
                                                                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, 8i32, host)?;
                                                                                                            l34 = s_i32_0;
                                                                                                            ops::i32_store8(vm, 0, l34, 0u32, l31)?;
                                                                                                            ops::i32_store(vm, 0, l34, 4u32, l33)?;
                                                                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l34, l30, host)?;
                                                                                                            let __t40 = s_i32_0;
                                                                                                            let __t41 = l4;
                                                                                                            return dispatch.tail_step_p_i32_i64_ret_i32(c_map, 4usize, __t40, __t41);
                                                                                                        } else {
                                                                                                            s_i32_0 = ops::i32_load(vm, 0, l5, 0u32)?;
                                                                                                            'blk_14: {
                                                                                                                if ops::i32_eq(s_i32_0, 22i32) != 0 {
                                                                                                                    let __t42 = l0;
                                                                                                                    let __t43 = l3;
                                                                                                                    let __t44 = 1i32;
                                                                                                                    let __t45 = l2;
                                                                                                                    return dispatch.tail_step_p_i32_i64_i32_i32_ret_i32(c_map, 12usize, __t42, __t43, __t44, __t45);
                                                                                                                } else {
                                                                                                                    s_i32_0 = ops::i32_load(vm, 0, l5, 0u32)?;
                                                                                                                    'blk_15: {
                                                                                                                        if ops::i32_eq(s_i32_0, 24i32) != 0 {
                                                                                                                            s_i32_2 = vm.get_mapped_i32(g_map, 0usize)?;
                                                                                                                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, s_i32_2, host)?;
                                                                                                                            let __t46 = l0;
                                                                                                                            let __t47 = l3;
                                                                                                                            let __t48 = s_i32_2;
                                                                                                                            let __t49 = l2;
                                                                                                                            return dispatch.tail_step_p_i32_i64_i32_i32_ret_i32(c_map, 14usize, __t46, __t47, __t48, __t49);
                                                                                                                        } else {
                                                                                                                            s_i32_0 = ops::i32_load(vm, 0, l5, 0u32)?;
                                                                                                                            'blk_16: {
                                                                                                                                if ops::i32_eq(s_i32_0, 26i32) != 0 {
                                                                                                                                    let __t50 = l0;
                                                                                                                                    let __t51 = l4;
                                                                                                                                    let __t52 = 1i32;
                                                                                                                                    let __t53 = l2;
                                                                                                                                    return dispatch.tail_step_p_i32_i64_i32_i32_ret_i32(c_map, 15usize, __t50, __t51, __t52, __t53);
                                                                                                                                } else {
                                                                                                                                    s_i32_0 = ops::i32_load(vm, 0, l5, 0u32)?;
                                                                                                                                    'blk_17: {
                                                                                                                                        if ops::i32_eq(s_i32_0, 4i32) != 0 {
                                                                                                                                            s_i32_0 = ops::i32_load(vm, 0, l5, 12u32)?;
                                                                                                                                            l35 = s_i32_0;
                                                                                                                                            let __t54 = l0;
                                                                                                                                            let __t55 = l3;
                                                                                                                                            let __t56 = l35;
                                                                                                                                            let __t57 = l2;
                                                                                                                                            return dispatch.tail_step_p_i32_i64_i32_i32_ret_i32(c_map, 16usize, __t54, __t55, __t56, __t57);
                                                                                                                                        } else {
                                                                                                                                            l36 = 14i32;
                                                                                                                                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, 4i32, host)?;
                                                                                                                                            l37 = s_i32_2;
                                                                                                                                            ops::i32_store(vm, 0, l37, 0u32, l36)?;
                                                                                                                                            let __t58 = l0;
                                                                                                                                            let __t59 = l3;
                                                                                                                                            let __t60 = l37;
                                                                                                                                            return dispatch.tail_step_p_i32_i64_i32_ret_i32(c_map, 17usize, __t58, __t59, __t60);
                                                                                                                                        }
                                                                                                                                    }
                                                                                                                                    return Err(WasmTrap::Unreachable);
                                                                                                                                }
                                                                                                                            }
                                                                                                                            return Err(WasmTrap::Unreachable);
                                                                                                                        }
                                                                                                                    }
                                                                                                                    return Err(WasmTrap::Unreachable);
                                                                                                                }
                                                                                                            }
                                                                                                            return Err(WasmTrap::Unreachable);
                                                                                                        }
                                                                                                    }
                                                                                                    return Err(WasmTrap::Unreachable);
                                                                                                }
                                                                                            }
                                                                                            return Err(WasmTrap::Unreachable);
                                                                                        }
                                                                                    }
                                                                                    return Err(WasmTrap::Unreachable);
                                                                                }
                                                                            }
                                                                            return Err(WasmTrap::Unreachable);
                                                                        }
                                                                    }
                                                                    return Err(WasmTrap::Unreachable);
                                                                }
                                                            }
                                                            return Err(WasmTrap::Unreachable);
                                                        }
                                                    }
                                                    return Err(WasmTrap::Unreachable);
                                                }
                                            }
                                            return Err(WasmTrap::Unreachable);
                                        }
                                    }
                                    return Err(WasmTrap::Unreachable);
                                }
                            }
                            return Err(WasmTrap::Unreachable);
                        }
                    }
                    return Err(WasmTrap::Unreachable);
                }
            }
            return Err(WasmTrap::Unreachable);
        }
    }
    return Err(WasmTrap::Unreachable);
    }

    #[inline(never)]
    pub fn f_590566a7b05b(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_590566a7b05b_step(vm, dispatch, g_map, c_map, p0, p1, p2, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_ab5dc81b3571(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = p3;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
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
    let mut l17: i32 = 0i32;
    let mut l18: i32 = 0i32;
    let mut l19: i32 = 0i32;
    let mut l20: i64 = 0i64;
    let mut l21: i32 = 0i32;
    let mut l22: i32 = 0i32;
    let mut l23: i32 = 0i32;
    let mut l24: i32 = 0i32;
    let mut l25: i32 = 0i32;
    let mut l26: i64 = 0i64;
    let mut l27: i32 = 0i32;
    let mut l28: i32 = 0i32;
    let mut l29: i32 = 0i32;
    let mut l30: i32 = 0i32;
    let mut l31: i32 = 0i32;
    let mut l32: i64 = 0i64;
    let mut l33: i64 = 0i64;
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
    let mut l61: i64 = 0i64;
    let mut l62: i64 = 0i64;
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
    let mut l76: i32 = 0i32;
    let mut l77: i32 = 0i32;
    let mut l78: i64 = 0i64;
    let mut l79: i32 = 0i32;
    let mut l80: i32 = 0i32;
    let mut l81: i32 = 0i32;
    let mut l82: i32 = 0i32;
    let mut l83: i32 = 0i32;
    let mut l84: i64 = 0i64;
    let mut l85: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 1usize, l0, ops::i64_add(l1, 1i64), l3, host)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l4, 0u32)?;
    'blk_1: {
        if ops::i32_eq(s_i32_0, 1i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l4, 8u32)?;
            l5 = s_i32_0;
            l6 = 1i32;
            l7 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l8 = s_i32_0;
            ops::i32_store(vm, 0, l8, 0u32, ops::i32_add(l8, 16i32))?;
            ops::i32_store(vm, 0, l8, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l8, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l8, 12u32, 1i32)?;
            l9 = l8;
            l10 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l11 = s_i32_0;
            ops::i32_store(vm, 0, l11, 0u32, l9)?;
            ops::i64_store(vm, 0, l11, 8u32, l10)?;
            l12 = l11;
            l13 = l5;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l14 = s_i32_0;
            ops::i32_store(vm, 0, l14, 0u32, l7)?;
            ops::i32_store(vm, 0, l14, 4u32, l12)?;
            ops::i32_store(vm, 0, l14, 8u32, l13)?;
            l15 = l14;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l16 = s_i32_0;
            ops::i32_store8(vm, 0, l16, 0u32, l6)?;
            ops::i32_store(vm, 0, l16, 4u32, l15)?;
            l17 = l16;
            return Ok(l17);
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l4, 4u32)?;
            l18 = s_i32_0;
            s_i32_0 = l18;
        }
    }
    l19 = s_i32_0;
    s_i64_1 = ops::i64_load(vm, 0, l19, 8u32)?;
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 3usize, l0, s_i64_1, host)?;
    l20 = s_i64_0;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l0, l20, host)?;
    l21 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l21, 0u32)?;
    'blk_2: {
        if ops::i32_eq(s_i32_0, 47i32) != 0 {
        } else {
            l22 = 0i32;
            l23 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l24 = s_i32_0;
            ops::i32_store(vm, 0, l24, 0u32, ops::i32_add(l24, 16i32))?;
            ops::i32_store(vm, 0, l24, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l24, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l24, 12u32, 1i32)?;
            l25 = l24;
            l26 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l27 = s_i32_0;
            ops::i32_store(vm, 0, l27, 0u32, l25)?;
            ops::i64_store(vm, 0, l27, 8u32, l26)?;
            l28 = l27;
            l29 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
            l30 = s_i32_0;
            ops::i32_store(vm, 0, l30, 0u32, l29)?;
            l31 = l30;
            l32 = 0i64;
            l33 = 0i64;
            l34 = 0i32;
            l35 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
            l36 = s_i32_0;
            ops::i64_store(vm, 0, l36, 0u32, l32)?;
            ops::i64_store(vm, 0, l36, 8u32, l33)?;
            ops::i32_store(vm, 0, l36, 16u32, l34)?;
            ops::i32_store(vm, 0, l36, 20u32, l35)?;
            l37 = l36;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l38 = s_i32_0;
            ops::i32_store(vm, 0, l38, 0u32, ops::i32_add(l38, 16i32))?;
            ops::i32_store(vm, 0, l38, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l38, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l38, 12u32, 1i32)?;
            l39 = l38;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l40 = s_i32_0;
            ops::i32_store(vm, 0, l40, 0u32, l31)?;
            ops::i32_store(vm, 0, l40, 4u32, l37)?;
            ops::i32_store(vm, 0, l40, 8u32, l39)?;
            l41 = l40;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l42 = s_i32_0;
            ops::i32_store(vm, 0, l42, 0u32, l23)?;
            ops::i32_store(vm, 0, l42, 4u32, l28)?;
            ops::i32_store(vm, 0, l42, 8u32, l41)?;
            l43 = l42;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l44 = s_i32_0;
            ops::i32_store8(vm, 0, l44, 0u32, l22)?;
            ops::i32_store(vm, 0, l44, 4u32, l43)?;
            l45 = l44;
            return Ok(l45);
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l0, ops::i64_add(l20, 1i64), host)?;
    l46 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l46, 0u32)?;
    'blk_3: {
        if ops::i32_eq(s_i32_0, 22i32) != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l0, ops::i64_add(l20, 2i64), host)?;
            l47 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l47, 0u32)?;
            'blk_4: {
                if ops::i32_eq(s_i32_0, 23i32) != 0 {
                    l48 = 1i32;
                    s_i32_1 = ops::i32_load(vm, 0, l19, 0u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l2, s_i32_1, host)?;
                    vm.deduct_1(host)?;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, s_i32_0, ops::i64_add(l20, 3i64), host)?;
                    l49 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                    l50 = s_i32_0;
                    ops::i32_store8(vm, 0, l50, 0u32, l48)?;
                    ops::i32_store(vm, 0, l50, 4u32, l49)?;
                    s_i32_0 = l50;
                } else {
                    l51 = 0i32;
                    l52 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l53 = s_i32_0;
                    vm.deduct_1(host)?;
                    ops::i32_store(vm, 0, l53, 0u32, ops::i32_add(l53, 16i32))?;
                    ops::i32_store(vm, 0, l53, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l53, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l53, 12u32, 1i32)?;
                    l54 = l53;
                    l55 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l56 = s_i32_0;
                    ops::i32_store(vm, 0, l56, 0u32, l54)?;
                    ops::i64_store(vm, 0, l56, 8u32, l55)?;
                    l57 = l56;
                    l58 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                    l59 = s_i32_0;
                    ops::i32_store(vm, 0, l59, 0u32, l58)?;
                    l60 = l59;
                    l61 = 0i64;
                    l62 = 0i64;
                    l63 = 0i32;
                    l64 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
                    l65 = s_i32_0;
                    ops::i64_store(vm, 0, l65, 0u32, l61)?;
                    ops::i64_store(vm, 0, l65, 8u32, l62)?;
                    ops::i32_store(vm, 0, l65, 16u32, l63)?;
                    ops::i32_store(vm, 0, l65, 20u32, l64)?;
                    l66 = l65;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l67 = s_i32_0;
                    ops::i32_store(vm, 0, l67, 0u32, ops::i32_add(l67, 16i32))?;
                    ops::i32_store(vm, 0, l67, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l67, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l67, 12u32, 1i32)?;
                    l68 = l67;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                    l69 = s_i32_0;
                    ops::i32_store(vm, 0, l69, 0u32, l60)?;
                    ops::i32_store(vm, 0, l69, 4u32, l66)?;
                    ops::i32_store(vm, 0, l69, 8u32, l68)?;
                    l70 = l69;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                    l71 = s_i32_0;
                    ops::i32_store(vm, 0, l71, 0u32, l52)?;
                    ops::i32_store(vm, 0, l71, 4u32, l57)?;
                    ops::i32_store(vm, 0, l71, 8u32, l70)?;
                    l72 = l71;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                    l73 = s_i32_0;
                    ops::i32_store8(vm, 0, l73, 0u32, l51)?;
                    ops::i32_store(vm, 0, l73, 4u32, l72)?;
                    s_i32_0 = l73;
                }
            }
        } else {
            l74 = 0i32;
            l75 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l76 = s_i32_0;
            ops::i32_store(vm, 0, l76, 0u32, ops::i32_add(l76, 16i32))?;
            ops::i32_store(vm, 0, l76, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l76, 8u32, 0i32)?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l76, 12u32, 1i32)?;
            l77 = l76;
            l78 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l79 = s_i32_0;
            ops::i32_store(vm, 0, l79, 0u32, l77)?;
            ops::i64_store(vm, 0, l79, 8u32, l78)?;
            l80 = l79;
            l81 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
            l82 = s_i32_0;
            ops::i32_store(vm, 0, l82, 0u32, l81)?;
            l83 = l82;
            l84 = 0i64;
            l85 = 0i64;
            l86 = 0i32;
            l87 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
            l88 = s_i32_0;
            ops::i64_store(vm, 0, l88, 0u32, l84)?;
            ops::i64_store(vm, 0, l88, 8u32, l85)?;
            ops::i32_store(vm, 0, l88, 16u32, l86)?;
            ops::i32_store(vm, 0, l88, 20u32, l87)?;
            l89 = l88;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l90 = s_i32_0;
            ops::i32_store(vm, 0, l90, 0u32, ops::i32_add(l90, 16i32))?;
            ops::i32_store(vm, 0, l90, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l90, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l90, 12u32, 1i32)?;
            l91 = l90;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l92 = s_i32_0;
            ops::i32_store(vm, 0, l92, 0u32, l83)?;
            ops::i32_store(vm, 0, l92, 4u32, l89)?;
            ops::i32_store(vm, 0, l92, 8u32, l91)?;
            l93 = l92;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l94 = s_i32_0;
            ops::i32_store(vm, 0, l94, 0u32, l75)?;
            ops::i32_store(vm, 0, l94, 4u32, l80)?;
            ops::i32_store(vm, 0, l94, 8u32, l93)?;
            l95 = l94;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l96 = s_i32_0;
            ops::i32_store8(vm, 0, l96, 0u32, l74)?;
            ops::i32_store(vm, 0, l96, 4u32, l95)?;
            s_i32_0 = l96;
        }
    }
    l97 = s_i32_0;
    return Ok(l97);
    }

    #[inline(never)]
    pub fn f_beb3b915d4be_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = p3;
    let mut l4: i64 = 0i64;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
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
    let mut l32: i32 = 0i32;
    let mut l33: i32 = 0i32;
    let mut l34: i32 = 0i32;
    let mut l35: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l4 = ops::i64_add(l1, 1i64);
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, l4, host)?;
    l5 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l5, 0u32)?;
    'blk_1: {
        if ops::i32_eq(s_i32_0, 4i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l5, 12u32)?;
            l6 = s_i32_0;
            s_i32_0 = l6;
        } else {
            l7 = 12i32;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
            l8 = s_i32_2;
            ops::i32_store(vm, 0, l8, 0u32, l7)?;
            let __t0 = l0;
            let __t1 = l4;
            let __t2 = l8;
            return dispatch.tail_step_p_i32_i64_i32_ret_i32(c_map, 3usize, __t0, __t1, __t2);
        }
    }
    l9 = s_i32_0;
    l10 = ops::i64_add(l4, 1i64);
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 18i32, host)?;
    l11 = s_i32_1;
    ops::i32_store(vm, 0, l11, 0u32, ops::i32_add(l11, 16i32))?;
    ops::i32_store(vm, 0, l11, 4u32, 2i32)?;
    ops::i32_store(vm, 0, l11, 8u32, 2i32)?;
    ops::i32_store(vm, 0, l11, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l11, 16u32, 116i32)?;
    ops::i32_store8(vm, 0, l11, 17u32, 111i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l9, l11, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, l10, host)?;
            l12 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l12, 0u32)?;
            'blk_3: {
                if ops::i32_eq(s_i32_0, 38i32) != 0 {
                    s_i32_0 = dispatch.call_p_i32_i64_i32_i32_ret_i32(vm, c_map, 5usize, l0, l10, l2, l3, host)?;
                    l13 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l13, 0u32)?;
                    'blk_4: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l13, 4u32)?;
                            l14 = s_i32_0;
                            l15 = l14;
                            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l15));
                        } else {
                        }
                    }
                } else {
                }
            }
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, l10, host)?;
    l16 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l16, 0u32)?;
    'blk_5: {
        if ops::i32_eq(s_i32_0, 22i32) != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 6usize, l0, l10, l3, host)?;
            l17 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l17, 0u32)?;
            'blk_6: {
                if ops::i32_eq(s_i32_0, 1i32) != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l17, 8u32)?;
                    l18 = s_i32_0;
                    l19 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l20 = s_i32_0;
                    ops::i32_store(vm, 0, l20, 0u32, ops::i32_add(l20, 16i32))?;
                    ops::i32_store(vm, 0, l20, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l20, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l20, 12u32, 1i32)?;
                    l21 = l20;
                    l22 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l23 = s_i32_0;
                    ops::i32_store(vm, 0, l23, 0u32, l21)?;
                    ops::i64_store(vm, 0, l23, 8u32, l22)?;
                    l24 = l23;
                    l25 = l18;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                    l26 = s_i32_0;
                    ops::i32_store(vm, 0, l26, 0u32, l19)?;
                    ops::i32_store(vm, 0, l26, 4u32, l24)?;
                    ops::i32_store(vm, 0, l26, 8u32, l25)?;
                    s_i32_0 = l26;
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l17, 4u32)?;
                    l27 = s_i32_0;
                    l28 = l2;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
                    l29 = s_i32_0;
                    ops::i32_store(vm, 0, l29, 0u32, ops::i32_add(l29, 16i32))?;
                    ops::i32_store(vm, 0, l29, 4u32, 1i32)?;
                    ops::i32_store(vm, 0, l29, 8u32, 1i32)?;
                    ops::i32_store(vm, 0, l29, 12u32, 1i32)?;
                    ops::i32_store(vm, 0, l29, 16u32, l28)?;
                    s_i32_1 = ops::i32_load(vm, 0, l27, 0u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l29, s_i32_1, host)?;
                    l30 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l9, l30, host)?;
                    s_i64_1 = ops::i64_load(vm, 0, l27, 8u32)?;
                    let __t3 = s_i32_0;
                    let __t4 = s_i64_1;
                    return dispatch.tail_step_p_i32_i64_ret_i32(c_map, 9usize, __t3, __t4);
                }
            }
        } else {
            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, s_i32_0, host)?;
            l31 = s_i32_0;
            l32 = l2;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l9, host)?;
            l33 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l34 = s_i32_0;
            ops::i32_store(vm, 0, l34, 0u32, ops::i32_add(l34, 16i32))?;
            ops::i32_store(vm, 0, l34, 4u32, 3i32)?;
            ops::i32_store(vm, 0, l34, 8u32, 3i32)?;
            ops::i32_store(vm, 0, l34, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l34, 16u32, l31)?;
            ops::i32_store(vm, 0, l34, 20u32, l32)?;
            ops::i32_store(vm, 0, l34, 24u32, l33)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, l34, host)?;
            let __t5 = s_i32_0;
            let __t6 = l10;
            return dispatch.tail_step_p_i32_i64_ret_i32(c_map, 9usize, __t5, __t6);
        }
    }
    l35 = s_i32_0;
    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l35));
    }

    #[inline(never)]
    pub fn f_beb3b915d4be(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_beb3b915d4be_step(vm, dispatch, g_map, c_map, p0, p1, p2, p3, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_65cfbb5d8644_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i64 = 0i64;
    let mut l9: i32 = 0i32;
    let mut l10: i32 = 0i32;
    let mut l11: i32 = 0i32;
    let mut l12: i32 = 0i32;
    let mut l13: i32 = 0i32;
    let mut l14: i32 = 0i32;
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
    let mut l25: i64 = 0i64;
    let mut l26: i32 = 0i32;
    let mut l27: i32 = 0i32;
    let mut l28: i32 = 0i32;
    let mut l29: i32 = 0i32;
    let mut l30: i32 = 0i32;
    let mut l31: i32 = 0i32;
    let mut l32: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 1usize, l0, l1, l2, host)?;
    l3 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l3, 0u32)?;
    'blk_1: {
        if ops::i32_eq(s_i32_0, 1i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l3, 8u32)?;
            l4 = s_i32_0;
            l5 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l6 = s_i32_0;
            ops::i32_store(vm, 0, l6, 0u32, ops::i32_add(l6, 16i32))?;
            ops::i32_store(vm, 0, l6, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l6, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l6, 12u32, 1i32)?;
            l7 = l6;
            l8 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l9 = s_i32_0;
            ops::i32_store(vm, 0, l9, 0u32, l7)?;
            ops::i64_store(vm, 0, l9, 8u32, l8)?;
            l10 = l9;
            l11 = l4;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l12 = s_i32_0;
            ops::i32_store(vm, 0, l12, 0u32, l5)?;
            ops::i32_store(vm, 0, l12, 4u32, l10)?;
            ops::i32_store(vm, 0, l12, 8u32, l11)?;
            l13 = l12;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l13));
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l3, 4u32)?;
            l14 = s_i32_0;
            s_i32_0 = l14;
        }
    }
    l15 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l15, 0u32)?;
    l16 = s_i32_0;
    s_i64_0 = ops::i64_load(vm, 0, l15, 8u32)?;
    l17 = s_i64_0;
    l18 = 1i32;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(l18) != 0 {
                break 'blk_2;
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, l17, host)?;
            l19 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l19, 0u32)?;
            'blk_4: {
                if ops::i32_eq(s_i32_0, 70i32) != 0 {
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l16, host)?;
                    l16 = s_i32_0;
                    l17 = ops::i64_add(l17, 1i64);
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l19, 0u32)?;
                    'blk_5: {
                        if ops::i32_eq(s_i32_0, 32i32) != 0 {
                            s_i32_0 = dispatch.call_p_i32_i64_i32_i32_ret_i32(vm, c_map, 5usize, l0, l17, l16, l2, host)?;
                            l20 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l20, 0u32)?;
                            'blk_6: {
                                if ops::i32_eq(s_i32_0, 1i32) != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l20, 8u32)?;
                                    l21 = s_i32_0;
                                    l22 = 1i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l23 = s_i32_0;
                                    ops::i32_store(vm, 0, l23, 0u32, ops::i32_add(l23, 16i32))?;
                                    ops::i32_store(vm, 0, l23, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l23, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l23, 12u32, 1i32)?;
                                    l24 = l23;
                                    l25 = 0i64;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l26 = s_i32_0;
                                    ops::i32_store(vm, 0, l26, 0u32, l24)?;
                                    ops::i64_store(vm, 0, l26, 8u32, l25)?;
                                    l27 = l26;
                                    l28 = l21;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                                    l29 = s_i32_0;
                                    ops::i32_store(vm, 0, l29, 0u32, l22)?;
                                    ops::i32_store(vm, 0, l29, 4u32, l27)?;
                                    ops::i32_store(vm, 0, l29, 8u32, l28)?;
                                    l30 = l29;
                                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l30));
                                } else {
                                    s_i32_0 = ops::i32_load(vm, 0, l20, 4u32)?;
                                    l31 = s_i32_0;
                                    s_i32_0 = l31;
                                }
                            }
                            l32 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l32, 0u32)?;
                            l16 = s_i32_0;
                            s_i64_0 = ops::i64_load(vm, 0, l32, 8u32)?;
                            l17 = s_i64_0;
                        } else {
                            l18 = 0i32;
                        }
                    }
                }
            }
            continue 'blk_3;
            break 'blk_3;
        }
    }
    let __t0 = l16;
    let __t1 = l17;
    return dispatch.tail_step_p_i32_i64_ret_i32(c_map, 6usize, __t0, __t1);
    }

    #[inline(never)]
    pub fn f_65cfbb5d8644(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_65cfbb5d8644_step(vm, dispatch, g_map, c_map, p0, p1, p2, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_021900e5fbe0_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = p2;
    let mut l3: i64 = 0i64;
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
    let mut l15: i64 = 0i64;
    let mut l16: i64 = 0i64;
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
    let mut l29: i32 = 0i32;
    let mut l30: i32 = 0i32;
    let mut l31: i32 = 0i32;
    let mut l32: i32 = 0i32;
    let mut l33: i32 = 0i32;
    let mut l34: i32 = 0i32;
    let mut l35: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, l1, host)?;
    l3 = s_i64_0;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l3, host)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l4, 0u32)?;
    'blk_1: {
        if ops::i32_eq(s_i32_0, 61i32) != 0 {
            l5 = 1i32;
            s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
            l6 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
            l7 = s_i32_0;
            ops::i32_store8(vm, 0, l7, 0u32, l5)?;
            ops::i32_store(vm, 0, l7, 4u32, l6)?;
            s_i32_0 = l7;
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l4, 0u32)?;
            'blk_2: {
                if ops::i32_eq(s_i32_0, 65i32) != 0 {
                    l8 = 1i32;
                    s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
                    l9 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                    l10 = s_i32_0;
                    ops::i32_store8(vm, 0, l10, 0u32, l8)?;
                    ops::i32_store(vm, 0, l10, 4u32, l9)?;
                    s_i32_0 = l10;
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l4, 0u32)?;
                    'blk_3: {
                        if ops::i32_eq(s_i32_0, 53i32) != 0 {
                            l11 = 1i32;
                            s_i32_0 = vm.get_mapped_i32(g_map, 2usize)?;
                            l12 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                            l13 = s_i32_0;
                            ops::i32_store8(vm, 0, l13, 0u32, l11)?;
                            ops::i32_store(vm, 0, l13, 4u32, l12)?;
                            s_i32_0 = l13;
                        } else {
                            l14 = 0i32;
                            l15 = 0i64;
                            l16 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l17 = s_i32_0;
                            ops::i64_store(vm, 0, l17, 0u32, l15)?;
                            ops::i64_store(vm, 0, l17, 8u32, l16)?;
                            l18 = l17;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                            l19 = s_i32_0;
                            ops::i32_store8(vm, 0, l19, 0u32, l14)?;
                            ops::i32_store(vm, 0, l19, 4u32, l18)?;
                            s_i32_0 = l19;
                        }
                    }
                }
            }
        }
    }
    l20 = s_i32_0;
    l21 = l20;
    s_i32_0 = ops::i32_load8_u(vm, 0, l21, 0u32)?;
    'blk_4: {
        if ops::i32_eqz(s_i32_0) != 0 {
            let __t0 = l0;
            let __t1 = l3;
            let __t2 = l2;
            return dispatch.tail_step_p_i32_i64_i32_ret_i32(c_map, 4usize, __t0, __t1, __t2);
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l21, 4u32)?;
            l22 = s_i32_0;
            vm.enter_call()?;
            let __call_res = Self::f_021900e5fbe0(vm, dispatch, g_map, c_map, l0, ops::i64_add(l3, 1i64), l2, host);
            vm.exit_call();
            s_i32_0 = __call_res?;
            l23 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l23, 0u32)?;
            'blk_5: {
                if ops::i32_eq(s_i32_0, 1i32) != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l23, 8u32)?;
                    l24 = s_i32_0;
                    l25 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l26 = s_i32_0;
                    ops::i32_store(vm, 0, l26, 0u32, ops::i32_add(l26, 16i32))?;
                    ops::i32_store(vm, 0, l26, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l26, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l26, 12u32, 1i32)?;
                    l27 = l26;
                    l28 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l29 = s_i32_0;
                    ops::i32_store(vm, 0, l29, 0u32, l27)?;
                    ops::i64_store(vm, 0, l29, 8u32, l28)?;
                    l30 = l29;
                    l31 = l24;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                    l32 = s_i32_0;
                    ops::i32_store(vm, 0, l32, 0u32, l25)?;
                    ops::i32_store(vm, 0, l32, 4u32, l30)?;
                    ops::i32_store(vm, 0, l32, 8u32, l31)?;
                    l33 = l32;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l33));
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l23, 4u32)?;
                    l34 = s_i32_0;
                    s_i32_0 = l34;
                }
            }
            l35 = s_i32_0;
            s_i32_1 = ops::i32_load(vm, 0, l35, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l22, s_i32_1, host)?;
            s_i64_1 = ops::i64_load(vm, 0, l35, 8u32)?;
            let __t3 = s_i32_0;
            let __t4 = s_i64_1;
            return dispatch.tail_step_p_i32_i64_ret_i32(c_map, 6usize, __t3, __t4);
        }
    }
    return Err(WasmTrap::Unreachable);
    }

    #[inline(never)]
    pub fn f_021900e5fbe0(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_021900e5fbe0_step(vm, dispatch, g_map, c_map, p0, p1, p2, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_07f4b8bb9e19_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = p3;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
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
    let mut l18: i64 = 0i64;
    let mut l19: i32 = 0i32;
    let mut l20: i64 = 0i64;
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
    let mut l32: i32 = 0i32;
    let mut l33: i32 = 0i32;
    let mut l34: i64 = 0i64;
    let mut l35: i32 = 0i32;
    let mut l36: i32 = 0i32;
    let mut l37: i32 = 0i32;
    let mut l38: i32 = 0i32;
    let mut l39: i32 = 0i32;
    let mut l40: i32 = 0i32;
    let mut l41: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 1usize, l0, l1, l3, host)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l4, 0u32)?;
    'blk_1: {
        if ops::i32_eq(s_i32_0, 1i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l4, 8u32)?;
            l5 = s_i32_0;
            l6 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l7 = s_i32_0;
            ops::i32_store(vm, 0, l7, 0u32, ops::i32_add(l7, 16i32))?;
            ops::i32_store(vm, 0, l7, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l7, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l7, 12u32, 1i32)?;
            l8 = l7;
            l9 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l10 = s_i32_0;
            ops::i32_store(vm, 0, l10, 0u32, l8)?;
            ops::i64_store(vm, 0, l10, 8u32, l9)?;
            l11 = l10;
            l12 = l5;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l13 = s_i32_0;
            ops::i32_store(vm, 0, l13, 0u32, l6)?;
            ops::i32_store(vm, 0, l13, 4u32, l11)?;
            ops::i32_store(vm, 0, l13, 8u32, l12)?;
            l14 = l13;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l14));
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l4, 4u32)?;
            l15 = s_i32_0;
            s_i32_0 = l15;
        }
    }
    l16 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l16, 0u32)?;
    l17 = s_i32_0;
    s_i64_0 = ops::i64_load(vm, 0, l16, 8u32)?;
    l18 = s_i64_0;
    l19 = 1i32;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(l19) != 0 {
                break 'blk_2;
            }
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 3usize, l0, l18, host)?;
            l20 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l0, l20, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_0, host)?;
            l21 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l21, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, s_i32_0, 0i32, host)?;
            'blk_4: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = ops::i32_load8_u(vm, 0, l21, 0u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, l2, host)?;
                }
            }
            'blk_5: {
                if s_i32_0 != 0 {
                    l19 = 0i32;
                } else {
                    s_i32_0 = ops::i32_load8_u(vm, 0, l21, 9u32)?;
                    'blk_6: {
                        if s_i32_0 != 0 {
                            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 8usize, l0, ops::i64_add(l20, 1i64), host)?;
                            l22 = s_i64_0;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l0, l22, host)?;
                            l23 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l23, 0u32)?;
                            'blk_7: {
                                if ops::i32_eq(s_i32_0, 4i32) != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l23, 12u32)?;
                                    l24 = s_i32_0;
                                    l25 = l17;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
                                    l26 = s_i32_1;
                                    ops::i32_store(vm, 0, l26, 0u32, ops::i32_add(l26, 16i32))?;
                                    ops::i32_store(vm, 0, l26, 4u32, 1i32)?;
                                    ops::i32_store(vm, 0, l26, 8u32, 1i32)?;
                                    ops::i32_store(vm, 0, l26, 12u32, 1i32)?;
                                    ops::i32_store(vm, 0, l26, 16u32, l25)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l24, l26, host)?;
                                    l17 = s_i32_0;
                                    l18 = ops::i64_add(l22, 1i64);
                                } else {
                                    l27 = 12i32;
                                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                    l28 = s_i32_2;
                                    ops::i32_store(vm, 0, l28, 0u32, l27)?;
                                    let __t0 = l0;
                                    let __t1 = l22;
                                    let __t2 = l28;
                                    return dispatch.tail_step_p_i32_i64_i32_ret_i32(c_map, 10usize, __t0, __t1, __t2);
                                }
                            }
                        } else {
                            s_i32_2 = ops::i32_load8_u(vm, 0, l21, 0u32)?;
                            vm.enter_call()?;
                            let __call_res = Self::f_07f4b8bb9e19(vm, dispatch, g_map, c_map, l0, ops::i64_add(l20, 1i64), ops::i32_and(ops::i32_add(s_i32_2, 1i32), 255i32), l3, host);
                            vm.exit_call();
                            s_i32_0 = __call_res?;
                            l29 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l29, 0u32)?;
                            'blk_8: {
                                if ops::i32_eq(s_i32_0, 1i32) != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l29, 8u32)?;
                                    l30 = s_i32_0;
                                    l31 = 1i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l32 = s_i32_0;
                                    ops::i32_store(vm, 0, l32, 0u32, ops::i32_add(l32, 16i32))?;
                                    ops::i32_store(vm, 0, l32, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l32, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l32, 12u32, 1i32)?;
                                    l33 = l32;
                                    l34 = 0i64;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l35 = s_i32_0;
                                    ops::i32_store(vm, 0, l35, 0u32, l33)?;
                                    ops::i64_store(vm, 0, l35, 8u32, l34)?;
                                    l36 = l35;
                                    l37 = l30;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                                    l38 = s_i32_0;
                                    ops::i32_store(vm, 0, l38, 0u32, l31)?;
                                    ops::i32_store(vm, 0, l38, 4u32, l36)?;
                                    ops::i32_store(vm, 0, l38, 8u32, l37)?;
                                    l39 = l38;
                                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l39));
                                } else {
                                    s_i32_0 = ops::i32_load(vm, 0, l29, 4u32)?;
                                    l40 = s_i32_0;
                                    s_i32_0 = l40;
                                }
                            }
                            l41 = s_i32_0;
                            s_i32_2 = ops::i32_load(vm, 0, l41, 0u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 11usize, l21, l17, s_i32_2, host)?;
                            l17 = s_i32_0;
                            s_i64_0 = ops::i64_load(vm, 0, l41, 8u32)?;
                            l18 = s_i64_0;
                        }
                    }
                }
            }
            continue 'blk_3;
            break 'blk_3;
        }
    }
    let __t3 = l17;
    let __t4 = l18;
    return dispatch.tail_step_p_i32_i64_ret_i32(c_map, 12usize, __t3, __t4);
    }

    #[inline(never)]
    pub fn f_07f4b8bb9e19(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_07f4b8bb9e19_step(vm, dispatch, g_map, c_map, p0, p1, p2, p3, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_4cca385ceeb6_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = p2;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    let __t0 = l0;
    let __t1 = l1;
    let __t2 = 1i32;
    let __t3 = l2;
    return dispatch.tail_step_p_i32_i64_i32_i32_ret_i32(c_map, 1usize, __t0, __t1, __t2, __t3);
    }

    #[inline(never)]
    pub fn f_4cca385ceeb6(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_4cca385ceeb6_step(vm, dispatch, g_map, c_map, p0, p1, p2, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_d4026cda1470_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, p3: i32, p4: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = p3;
    let mut l4: i32 = p4;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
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
    let mut l17: i32 = 0i32;
    let mut l18: i64 = 0i64;
    let mut l19: i32 = 0i32;
    let mut l20: i32 = 0i32;
    let mut l21: i32 = 0i32;
    let mut l22: i32 = 0i32;
    let mut l23: i32 = 0i32;
    let mut l24: i32 = 0i32;
    let mut l25: i64 = 0i64;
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
    let mut l36: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i64_2: i64 = 0i64;
    let mut s_i32_3: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 1usize, l0, ops::i64_add(l1, 1i64), l4, host)?;
    l5 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l5, 0u32)?;
    'blk_1: {
        if ops::i32_eq(s_i32_0, 1i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l5, 8u32)?;
            l6 = s_i32_0;
            l7 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l8 = s_i32_0;
            ops::i32_store(vm, 0, l8, 0u32, ops::i32_add(l8, 16i32))?;
            ops::i32_store(vm, 0, l8, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l8, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l8, 12u32, 1i32)?;
            l9 = l8;
            l10 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l11 = s_i32_0;
            ops::i32_store(vm, 0, l11, 0u32, l9)?;
            ops::i64_store(vm, 0, l11, 8u32, l10)?;
            l12 = l11;
            l13 = l6;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l14 = s_i32_0;
            ops::i32_store(vm, 0, l14, 0u32, l7)?;
            ops::i32_store(vm, 0, l14, 4u32, l12)?;
            ops::i32_store(vm, 0, l14, 8u32, l13)?;
            l15 = l14;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l15));
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l5, 4u32)?;
            l16 = s_i32_0;
            s_i32_0 = l16;
        }
    }
    l17 = s_i32_0;
    s_i64_1 = ops::i64_load(vm, 0, l17, 8u32)?;
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 3usize, l0, s_i64_1, host)?;
    l18 = s_i64_0;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l0, l18, host)?;
    l19 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l19, 0u32)?;
    'blk_2: {
        if ops::i32_eq(s_i32_0, 4i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l19, 12u32)?;
            l20 = s_i32_0;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 19i32, host)?;
            l21 = s_i32_1;
            ops::i32_store(vm, 0, l21, 0u32, ops::i32_add(l21, 16i32))?;
            ops::i32_store(vm, 0, l21, 4u32, 3i32)?;
            ops::i32_store(vm, 0, l21, 8u32, 3i32)?;
            ops::i32_store(vm, 0, l21, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l21, 16u32, 118i32)?;
            ops::i32_store8(vm, 0, l21, 17u32, 97i32)?;
            ops::i32_store8(vm, 0, l21, 18u32, 114i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l20, l21, host)?;
        } else {
            s_i32_0 = 0i32;
        }
    }
    l22 = s_i32_0;
    'blk_3: {
        if ops::i32_eqz(l22) != 0 {
            l23 = 11i32;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
            l24 = s_i32_2;
            ops::i32_store(vm, 0, l24, 0u32, l23)?;
            let __t0 = l0;
            let __t1 = l18;
            let __t2 = l24;
            return dispatch.tail_step_p_i32_i64_i32_ret_i32(c_map, 6usize, __t0, __t1, __t2);
        } else {
        }
    }
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 3usize, l0, ops::i64_add(l18, 1i64), host)?;
    l25 = s_i64_0;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l0, l25, host)?;
    l26 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l26, 0u32)?;
    'blk_4: {
        if ops::i32_eq(s_i32_0, 4i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l26, 12u32)?;
            l27 = s_i32_0;
            s_i32_0 = l27;
        } else {
            l28 = 12i32;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
            l29 = s_i32_2;
            ops::i32_store(vm, 0, l29, 0u32, l28)?;
            let __t3 = l0;
            let __t4 = l25;
            let __t5 = l29;
            return dispatch.tail_step_p_i32_i64_i32_ret_i32(c_map, 6usize, __t3, __t4, __t5);
        }
    }
    l30 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 7usize, l0, ops::i64_add(l25, 1i64), l4, host)?;
    l31 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l31, 0u32)?;
    'blk_5: {
        if ops::i32_eq(s_i32_0, 1i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l31, 8u32)?;
            l32 = s_i32_0;
            l33 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l34 = s_i32_0;
            ops::i32_store(vm, 0, l34, 0u32, ops::i32_add(l34, 16i32))?;
            ops::i32_store(vm, 0, l34, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l34, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l34, 12u32, 1i32)?;
            l35 = l34;
            l36 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l37 = s_i32_0;
            ops::i32_store(vm, 0, l37, 0u32, l35)?;
            ops::i64_store(vm, 0, l37, 8u32, l36)?;
            l38 = l37;
            l39 = l32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l40 = s_i32_0;
            ops::i32_store(vm, 0, l40, 0u32, l33)?;
            ops::i32_store(vm, 0, l40, 4u32, l38)?;
            ops::i32_store(vm, 0, l40, 8u32, l39)?;
            l41 = l40;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l41));
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l31, 4u32)?;
            l42 = s_i32_0;
            s_i32_0 = l42;
        }
    }
    l43 = s_i32_0;
    'blk_6: {
        if l2 != 0 {
            s_i32_1 = ops::i32_load(vm, 0, l17, 0u32)?;
            s_i32_3 = ops::i32_load(vm, 0, l43, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 8usize, l3, s_i32_1, l30, s_i32_3, host)?;
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l17, 0u32)?;
            l44 = 1i32;
            s_i32_2 = ops::i32_load(vm, 0, l43, 0u32)?;
            l45 = s_i32_2;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l46 = s_i32_2;
            ops::i32_store8(vm, 0, l46, 0u32, l44)?;
            ops::i32_store(vm, 0, l46, 4u32, l45)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 9usize, s_i32_0, l30, l46, host)?;
        }
    }
    l47 = s_i32_0;
    s_i64_2 = ops::i64_load(vm, 0, l43, 8u32)?;
    s_i64_1 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 10usize, l0, s_i64_2, host)?;
    let __t6 = l47;
    let __t7 = s_i64_1;
    return dispatch.tail_step_p_i32_i64_ret_i32(c_map, 11usize, __t6, __t7);
    }

    #[inline(never)]
    pub fn f_d4026cda1470(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, p3: i32, p4: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_d4026cda1470_step(vm, dispatch, g_map, c_map, p0, p1, p2, p3, p4, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_3b09c21b1a8a_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, p3: i32, p4: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = p3;
    let mut l4: i32 = p4;
    let mut l5: i64 = 0i64;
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
    let mut l48: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i64_2: i64 = 0i64;
    let mut s_i32_3: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, ops::i64_add(l1, 1i64), host)?;
    l5 = s_i64_0;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l5, host)?;
    l6 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l6, 0u32)?;
    'blk_1: {
        if ops::i32_eq(s_i32_0, 4i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l6, 12u32)?;
            l7 = s_i32_0;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 19i32, host)?;
            l8 = s_i32_1;
            ops::i32_store(vm, 0, l8, 0u32, ops::i32_add(l8, 16i32))?;
            ops::i32_store(vm, 0, l8, 4u32, 3i32)?;
            ops::i32_store(vm, 0, l8, 8u32, 3i32)?;
            ops::i32_store(vm, 0, l8, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l8, 16u32, 118i32)?;
            ops::i32_store8(vm, 0, l8, 17u32, 97i32)?;
            ops::i32_store8(vm, 0, l8, 18u32, 114i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l7, l8, host)?;
        } else {
            s_i32_0 = 0i32;
        }
    }
    l9 = s_i32_0;
    'blk_2: {
        if l9 != 0 {
            let __t0 = l0;
            let __t1 = l5;
            let __t2 = l2;
            let __t3 = l3;
            let __t4 = l4;
            return dispatch.tail_step_p_i32_i64_i32_i32_i32_ret_i32(c_map, 5usize, __t0, __t1, __t2, __t3, __t4);
        } else {
        }
    }
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, s_i32_0, host)?;
    l10 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l5, host)?;
    l11 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l11, 0u32)?;
    'blk_3: {
        if ops::i32_eq(s_i32_0, 5i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l11, 16u32)?;
            l12 = s_i32_0;
            s_i32_0 = 0i32;
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l11, 0u32)?;
            'blk_4: {
                if ops::i32_eq(s_i32_0, 4i32) != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l11, 12u32)?;
                    l13 = s_i32_0;
                    s_i64_1 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 7usize, l0, ops::i64_add(l5, 1i64), host)?;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, s_i64_1, host)?;
                    l14 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l14, 0u32)?;
                    'blk_5: {
                        if ops::i32_eq(s_i32_0, 41i32) != 0 {
                            s_i32_0 = 0i32;
                        } else {
                            s_i32_0 = 1i32;
                        }
                    }
                } else {
                    s_i32_0 = 0i32;
                }
            }
        }
    }
    l15 = s_i32_0;
    'blk_6: {
        if l15 != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 8usize, l0, l5, l4, host)?;
            l16 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l16, 0u32)?;
            'blk_7: {
                if ops::i32_eq(s_i32_0, 1i32) != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l16, 8u32)?;
                    l17 = s_i32_0;
                    l18 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l19 = s_i32_0;
                    ops::i32_store(vm, 0, l19, 0u32, ops::i32_add(l19, 16i32))?;
                    ops::i32_store(vm, 0, l19, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l19, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l19, 12u32, 1i32)?;
                    l20 = l19;
                    l21 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l22 = s_i32_0;
                    ops::i32_store(vm, 0, l22, 0u32, l20)?;
                    ops::i64_store(vm, 0, l22, 8u32, l21)?;
                    l23 = l22;
                    l24 = l17;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                    l25 = s_i32_0;
                    ops::i32_store(vm, 0, l25, 0u32, l18)?;
                    ops::i32_store(vm, 0, l25, 4u32, l23)?;
                    ops::i32_store(vm, 0, l25, 8u32, l24)?;
                    l26 = l25;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l26));
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l16, 4u32)?;
                    l27 = s_i32_0;
                    s_i32_0 = l27;
                }
            }
            l28 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l28, 0u32)?;
            l10 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l28, 8u32)?;
            l5 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l5, host)?;
            l29 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l29, 0u32)?;
            'blk_8: {
                if ops::i32_eq(s_i32_0, 37i32) != 0 {
                    l5 = ops::i64_add(l5, 1i64);
                } else {
                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, l5, host)?;
                    l5 = s_i64_0;
                }
            }
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l5, host)?;
    l30 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l30, 0u32)?;
    'blk_9: {
        if ops::i32_eq(s_i32_0, 5i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l30, 16u32)?;
            l31 = s_i32_0;
            s_i32_0 = l31;
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l30, 0u32)?;
            'blk_10: {
                if ops::i32_eq(s_i32_0, 4i32) != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l30, 12u32)?;
                    l32 = s_i32_0;
                    s_i32_0 = l32;
                } else {
                    l33 = 12i32;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 4i32, host)?;
                    l34 = s_i32_2;
                    ops::i32_store(vm, 0, l34, 0u32, l33)?;
                    let __t5 = l0;
                    let __t6 = l5;
                    let __t7 = l34;
                    return dispatch.tail_step_p_i32_i64_i32_ret_i32(c_map, 9usize, __t5, __t6, __t7);
                }
            }
        }
    }
    l35 = s_i32_0;
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 7usize, l0, ops::i64_add(l5, 1i64), host)?;
    l5 = s_i64_0;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l5, host)?;
    l36 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l36, 0u32)?;
    'blk_11: {
        if ops::i32_eq(s_i32_0, 30i32) != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l36, 0u32)?;
            'blk_12: {
                if ops::i32_eq(s_i32_0, 31i32) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = 0i32;
                }
            }
        }
    }
    l37 = s_i32_0;
    'blk_13: {
        if ops::i32_eqz(l2) != 0 {
            s_i32_0 = l37;
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_14: {
        if s_i32_0 != 0 {
            l38 = 0i32;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l39 = s_i32_2;
            ops::i32_store(vm, 0, l39, 0u32, ops::i32_add(l39, 16i32))?;
            ops::i32_store(vm, 0, l39, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l39, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l39, 12u32, 1i32)?;
            l40 = l39;
            vm.deduct_1(host)?;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
            l41 = s_i32_2;
            ops::i32_store8(vm, 0, l41, 0u32, l38)?;
            ops::i32_store(vm, 0, l41, 4u32, l40)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 10usize, l10, l35, l41, host)?;
            let __t8 = s_i32_0;
            let __t9 = ops::i64_add(l5, 1i64);
            return dispatch.tail_step_p_i32_i64_ret_i32(c_map, 11usize, __t8, __t9);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l5, host)?;
    l42 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l42, 0u32)?;
    'blk_15: {
        if ops::i32_eq(s_i32_0, 41i32) != 0 {
            l5 = ops::i64_add(l5, 1i64);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 12usize, l0, l5, l4, host)?;
    l43 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l43, 0u32)?;
    'blk_16: {
        if ops::i32_eq(s_i32_0, 1i32) != 0 {
            vm.deduct_1(host)?;
            s_i32_0 = ops::i32_load(vm, 0, l43, 8u32)?;
            l44 = s_i32_0;
            l45 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l46 = s_i32_0;
            ops::i32_store(vm, 0, l46, 0u32, ops::i32_add(l46, 16i32))?;
            ops::i32_store(vm, 0, l46, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l46, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l46, 12u32, 1i32)?;
            l47 = l46;
            l48 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l49 = s_i32_0;
            ops::i32_store(vm, 0, l49, 0u32, l47)?;
            ops::i64_store(vm, 0, l49, 8u32, l48)?;
            l50 = l49;
            l51 = l44;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l52 = s_i32_0;
            ops::i32_store(vm, 0, l52, 0u32, l45)?;
            ops::i32_store(vm, 0, l52, 4u32, l50)?;
            ops::i32_store(vm, 0, l52, 8u32, l51)?;
            l53 = l52;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l53));
        } else {
            vm.deduct_1(host)?;
            s_i32_0 = ops::i32_load(vm, 0, l43, 4u32)?;
            l54 = s_i32_0;
            s_i32_0 = l54;
        }
    }
    l55 = s_i32_0;
    'blk_17: {
        if l2 != 0 {
            s_i32_3 = ops::i32_load(vm, 0, l55, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 13usize, l3, l10, l35, s_i32_3, host)?;
        } else {
            l56 = 1i32;
            s_i32_2 = ops::i32_load(vm, 0, l55, 0u32)?;
            l57 = s_i32_2;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
            l58 = s_i32_2;
            ops::i32_store8(vm, 0, l58, 0u32, l56)?;
            ops::i32_store(vm, 0, l58, 4u32, l57)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 10usize, l10, l35, l58, host)?;
        }
    }
    l59 = s_i32_0;
    s_i64_2 = ops::i64_load(vm, 0, l55, 8u32)?;
    s_i64_1 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 14usize, l0, s_i64_2, host)?;
    let __t10 = l59;
    let __t11 = s_i64_1;
    return dispatch.tail_step_p_i32_i64_ret_i32(c_map, 11usize, __t10, __t11);
    }

    #[inline(never)]
    pub fn f_3b09c21b1a8a(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, p3: i32, p4: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_3b09c21b1a8a_step(vm, dispatch, g_map, c_map, p0, p1, p2, p3, p4, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_3258ae9b8831_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = p2;
    let mut l3: i64 = 0i64;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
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
    let mut l20: i32 = 0i32;
    let mut l21: i32 = 0i32;
    let mut l22: i32 = 0i32;
    let mut l23: i32 = 0i32;
    let mut l24: i32 = 0i32;
    let mut l25: i32 = 0i32;
    let mut l26: i32 = 0i32;
    let mut l27: i32 = 0i32;
    let mut l28: i64 = 0i64;
    let mut l29: i32 = 0i32;
    let mut l30: i32 = 0i32;
    let mut l31: i32 = 0i32;
    let mut l32: i32 = 0i32;
    let mut l33: i32 = 0i32;
    let mut l34: i32 = 0i32;
    let mut l35: i32 = 0i32;
    let mut l36: i64 = 0i64;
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
    let mut l50: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i64_2: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, ops::i64_add(l1, 1i64), host)?;
    l3 = s_i64_0;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l3, host)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l4, 0u32)?;
    'blk_1: {
        if ops::i32_eq(s_i32_0, 10i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l4, 36u32)?;
            l5 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l0, ops::i64_add(l3, 1i64), l2, host)?;
            l6 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l6, 0u32)?;
            'blk_2: {
                if ops::i32_eq(s_i32_0, 1i32) != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l6, 8u32)?;
                    l7 = s_i32_0;
                    l8 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l9 = s_i32_0;
                    ops::i32_store(vm, 0, l9, 0u32, ops::i32_add(l9, 16i32))?;
                    ops::i32_store(vm, 0, l9, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l9, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l9, 12u32, 1i32)?;
                    l10 = l9;
                    l11 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l12 = s_i32_0;
                    ops::i32_store(vm, 0, l12, 0u32, l10)?;
                    ops::i64_store(vm, 0, l12, 8u32, l11)?;
                    l13 = l12;
                    l14 = l7;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
                    l15 = s_i32_0;
                    ops::i32_store(vm, 0, l15, 0u32, l8)?;
                    ops::i32_store(vm, 0, l15, 4u32, l13)?;
                    ops::i32_store(vm, 0, l15, 8u32, l14)?;
                    l16 = l15;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l16));
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l6, 4u32)?;
                    l17 = s_i32_0;
                    s_i32_0 = l17;
                }
            }
            l18 = s_i32_0;
            l19 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l20 = s_i32_0;
            ops::i32_store(vm, 0, l20, 0u32, ops::i32_add(l20, 16i32))?;
            ops::i32_store(vm, 0, l20, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l20, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l20, 12u32, 1i32)?;
            l21 = l20;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 8i32, host)?;
            l22 = s_i32_0;
            ops::i32_store8(vm, 0, l22, 0u32, l19)?;
            ops::i32_store(vm, 0, l22, 4u32, l21)?;
            s_i32_2 = ops::i32_load(vm, 0, l18, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 5usize, l22, l5, s_i32_2, host)?;
            s_i64_2 = ops::i64_load(vm, 0, l18, 8u32)?;
            s_i64_1 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 6usize, l0, s_i64_2, host)?;
            let __t0 = s_i32_0;
            let __t1 = s_i64_1;
            return dispatch.tail_step_p_i32_i64_ret_i32(c_map, 7usize, __t0, __t1);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 8usize, l0, l3, l2, host)?;
    l23 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l23, 0u32)?;
    'blk_3: {
        if ops::i32_eq(s_i32_0, 1i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l23, 8u32)?;
            l24 = s_i32_0;
            l25 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l26 = s_i32_0;
            ops::i32_store(vm, 0, l26, 0u32, ops::i32_add(l26, 16i32))?;
            ops::i32_store(vm, 0, l26, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l26, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l26, 12u32, 1i32)?;
            l27 = l26;
            l28 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l29 = s_i32_0;
            ops::i32_store(vm, 0, l29, 0u32, l27)?;
            ops::i64_store(vm, 0, l29, 8u32, l28)?;
            l30 = l29;
            l31 = l24;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
            l32 = s_i32_0;
            ops::i32_store(vm, 0, l32, 0u32, l25)?;
            ops::i32_store(vm, 0, l32, 4u32, l30)?;
            ops::i32_store(vm, 0, l32, 8u32, l31)?;
            l33 = l32;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l33));
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l23, 4u32)?;
            l34 = s_i32_0;
            s_i32_0 = l34;
        }
    }
    l35 = s_i32_0;
    s_i64_0 = ops::i64_load(vm, 0, l35, 8u32)?;
    l36 = s_i64_0;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l36, host)?;
    l37 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l37, 0u32)?;
    'blk_4: {
        if ops::i32_eq(s_i32_0, 37i32) != 0 {
        } else {
            l38 = 11i32;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 4i32, host)?;
            l39 = s_i32_2;
            ops::i32_store(vm, 0, l39, 0u32, l38)?;
            let __t2 = l0;
            let __t3 = l36;
            let __t4 = l39;
            return dispatch.tail_step_p_i32_i64_i32_ret_i32(c_map, 9usize, __t2, __t3, __t4);
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, ops::i64_add(l36, 1i64), host)?;
    l40 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l40, 0u32)?;
    'blk_5: {
        if ops::i32_eq(s_i32_0, 4i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l40, 12u32)?;
            l41 = s_i32_0;
            s_i32_0 = l41;
        } else {
            l42 = 12i32;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 4i32, host)?;
            l43 = s_i32_2;
            ops::i32_store(vm, 0, l43, 0u32, l42)?;
            let __t5 = l0;
            let __t6 = ops::i64_add(l36, 1i64);
            let __t7 = l43;
            return dispatch.tail_step_p_i32_i64_i32_ret_i32(c_map, 9usize, __t5, __t6, __t7);
        }
    }
    l44 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l0, ops::i64_add(l36, 2i64), l2, host)?;
    l45 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l45, 0u32)?;
    'blk_6: {
        if ops::i32_eq(s_i32_0, 1i32) != 0 {
            vm.deduct_1(host)?;
            s_i32_0 = ops::i32_load(vm, 0, l45, 8u32)?;
            l46 = s_i32_0;
            l47 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l48 = s_i32_0;
            ops::i32_store(vm, 0, l48, 0u32, ops::i32_add(l48, 16i32))?;
            ops::i32_store(vm, 0, l48, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l48, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l48, 12u32, 1i32)?;
            l49 = l48;
            l50 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l51 = s_i32_0;
            ops::i32_store(vm, 0, l51, 0u32, l49)?;
            ops::i64_store(vm, 0, l51, 8u32, l50)?;
            l52 = l51;
            l53 = l46;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
            l54 = s_i32_0;
            ops::i32_store(vm, 0, l54, 0u32, l47)?;
            ops::i32_store(vm, 0, l54, 4u32, l52)?;
            ops::i32_store(vm, 0, l54, 8u32, l53)?;
            l55 = l54;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l55));
        } else {
            vm.deduct_1(host)?;
            s_i32_0 = ops::i32_load(vm, 0, l45, 4u32)?;
            l56 = s_i32_0;
            s_i32_0 = l56;
        }
    }
    l57 = s_i32_0;
    l58 = 1i32;
    s_i32_0 = ops::i32_load(vm, 0, l35, 0u32)?;
    l59 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 8i32, host)?;
    l60 = s_i32_0;
    ops::i32_store8(vm, 0, l60, 0u32, l58)?;
    ops::i32_store(vm, 0, l60, 4u32, l59)?;
    s_i32_2 = ops::i32_load(vm, 0, l57, 0u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 5usize, l60, l44, s_i32_2, host)?;
    s_i64_2 = ops::i64_load(vm, 0, l57, 8u32)?;
    s_i64_1 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 6usize, l0, s_i64_2, host)?;
    let __t8 = s_i32_0;
    let __t9 = s_i64_1;
    return dispatch.tail_step_p_i32_i64_ret_i32(c_map, 7usize, __t8, __t9);
    }

    #[inline(never)]
    pub fn f_3258ae9b8831(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_3258ae9b8831_step(vm, dispatch, g_map, c_map, p0, p1, p2, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_28b15533ce33_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = p2;
    let mut l3: i64 = 0i64;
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
    let mut l26: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i64_2: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, ops::i64_add(l1, 1i64), host)?;
    l3 = s_i64_0;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l3, host)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l4, 0u32)?;
    'blk_1: {
        if ops::i32_eq(s_i32_0, 30i32) != 0 {
            l5 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l6 = s_i32_0;
            ops::i32_store(vm, 0, l6, 0u32, ops::i32_add(l6, 16i32))?;
            ops::i32_store(vm, 0, l6, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l6, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l6, 12u32, 1i32)?;
            l7 = l6;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
            l8 = s_i32_0;
            ops::i32_store8(vm, 0, l8, 0u32, l5)?;
            ops::i32_store(vm, 0, l8, 4u32, l7)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l8, host)?;
            let __t0 = s_i32_0;
            let __t1 = ops::i64_add(l3, 1i64);
            return dispatch.tail_step_p_i32_i64_ret_i32(c_map, 5usize, __t0, __t1);
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l4, 0u32)?;
            'blk_2: {
                if ops::i32_eq(s_i32_0, 31i32) != 0 {
                    l9 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l10 = s_i32_0;
                    ops::i32_store(vm, 0, l10, 0u32, ops::i32_add(l10, 16i32))?;
                    ops::i32_store(vm, 0, l10, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l10, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l10, 12u32, 1i32)?;
                    l11 = l10;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                    l12 = s_i32_0;
                    ops::i32_store8(vm, 0, l12, 0u32, l9)?;
                    ops::i32_store(vm, 0, l12, 4u32, l11)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l12, host)?;
                    let __t2 = s_i32_0;
                    let __t3 = ops::i64_add(l3, 1i64);
                    return dispatch.tail_step_p_i32_i64_ret_i32(c_map, 5usize, __t2, __t3);
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l4, 0u32)?;
                    'blk_3: {
                        if ops::i32_eq(s_i32_0, 1i32) != 0 {
                            l13 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l14 = s_i32_0;
                            ops::i32_store(vm, 0, l14, 0u32, ops::i32_add(l14, 16i32))?;
                            ops::i32_store(vm, 0, l14, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l14, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l14, 12u32, 1i32)?;
                            l15 = l14;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                            l16 = s_i32_0;
                            ops::i32_store8(vm, 0, l16, 0u32, l13)?;
                            ops::i32_store(vm, 0, l16, 4u32, l15)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l16, host)?;
                            let __t4 = s_i32_0;
                            let __t5 = l3;
                            return dispatch.tail_step_p_i32_i64_ret_i32(c_map, 5usize, __t4, __t5);
                        } else {
                            s_i32_0 = ops::i32_load(vm, 0, l4, 0u32)?;
                            'blk_4: {
                                if ops::i32_eq(s_i32_0, 27i32) != 0 {
                                    l17 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l18 = s_i32_0;
                                    ops::i32_store(vm, 0, l18, 0u32, ops::i32_add(l18, 16i32))?;
                                    ops::i32_store(vm, 0, l18, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l18, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l18, 12u32, 1i32)?;
                                    l19 = l18;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                                    l20 = s_i32_0;
                                    ops::i32_store8(vm, 0, l20, 0u32, l17)?;
                                    ops::i32_store(vm, 0, l20, 4u32, l19)?;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l20, host)?;
                                    let __t6 = s_i32_0;
                                    let __t7 = l3;
                                    return dispatch.tail_step_p_i32_i64_ret_i32(c_map, 5usize, __t6, __t7);
                                } else {
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 6usize, l0, l3, l2, host)?;
    l21 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l21, 0u32)?;
    'blk_5: {
        if ops::i32_eq(s_i32_0, 1i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l21, 8u32)?;
            l22 = s_i32_0;
            l23 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l24 = s_i32_0;
            ops::i32_store(vm, 0, l24, 0u32, ops::i32_add(l24, 16i32))?;
            ops::i32_store(vm, 0, l24, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l24, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l24, 12u32, 1i32)?;
            l25 = l24;
            l26 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l27 = s_i32_0;
            ops::i32_store(vm, 0, l27, 0u32, l25)?;
            ops::i64_store(vm, 0, l27, 8u32, l26)?;
            l28 = l27;
            l29 = l22;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l30 = s_i32_0;
            ops::i32_store(vm, 0, l30, 0u32, l23)?;
            ops::i32_store(vm, 0, l30, 4u32, l28)?;
            ops::i32_store(vm, 0, l30, 8u32, l29)?;
            l31 = l30;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l31));
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l21, 4u32)?;
            l32 = s_i32_0;
            s_i32_0 = l32;
        }
    }
    l33 = s_i32_0;
    l34 = 1i32;
    s_i32_0 = ops::i32_load(vm, 0, l33, 0u32)?;
    l35 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
    l36 = s_i32_0;
    ops::i32_store8(vm, 0, l36, 0u32, l34)?;
    ops::i32_store(vm, 0, l36, 4u32, l35)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l36, host)?;
    s_i64_2 = ops::i64_load(vm, 0, l33, 8u32)?;
    s_i64_1 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 7usize, l0, s_i64_2, host)?;
    let __t8 = s_i32_0;
    let __t9 = s_i64_1;
    return dispatch.tail_step_p_i32_i64_ret_i32(c_map, 5usize, __t8, __t9);
    }

    #[inline(never)]
    pub fn f_28b15533ce33(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_28b15533ce33_step(vm, dispatch, g_map, c_map, p0, p1, p2, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_50d32aa6b8a6_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = p2;
    let mut l3: i64 = 0i64;
    let mut l4: i64 = 0i64;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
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
    let mut l37: i64 = 0i64;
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
    let mut l50: i64 = 0i64;
    let mut l51: i32 = 0i32;
    let mut l52: i32 = 0i32;
    let mut l53: i32 = 0i32;
    let mut l54: i32 = 0i32;
    let mut l55: i32 = 0i32;
    let mut l56: i32 = 0i32;
    let mut l57: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i64_2: i64 = 0i64;
    let mut s_i32_3: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, l1, host)?;
    l3 = s_i64_0;
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 2usize, l0, ops::i64_add(l3, 1i64), host)?;
    l4 = s_i64_0;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, l3, host)?;
    l5 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l5, 0u32)?;
    'blk_1: {
        if ops::i32_eq(s_i32_0, 5i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l5, 16u32)?;
            l6 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, l4, host)?;
            l7 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l7, 0u32)?;
            'blk_2: {
                if ops::i32_eq(s_i32_0, 41i32) != 0 {
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l0, ops::i64_add(l4, 1i64), l2, host)?;
                    l8 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l8, 0u32)?;
                    'blk_3: {
                        if ops::i32_eq(s_i32_0, 1i32) != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l8, 8u32)?;
                            l9 = s_i32_0;
                            l10 = 1i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                            l11 = s_i32_0;
                            ops::i32_store(vm, 0, l11, 0u32, ops::i32_add(l11, 16i32))?;
                            ops::i32_store(vm, 0, l11, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l11, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l11, 12u32, 1i32)?;
                            l12 = l11;
                            l13 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                            l14 = s_i32_0;
                            ops::i32_store(vm, 0, l14, 0u32, l12)?;
                            ops::i64_store(vm, 0, l14, 8u32, l13)?;
                            l15 = l14;
                            l16 = l9;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 12i32, host)?;
                            l17 = s_i32_0;
                            ops::i32_store(vm, 0, l17, 0u32, l10)?;
                            ops::i32_store(vm, 0, l17, 4u32, l15)?;
                            ops::i32_store(vm, 0, l17, 8u32, l16)?;
                            l18 = l17;
                            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l18));
                        } else {
                            s_i32_0 = ops::i32_load(vm, 0, l8, 4u32)?;
                            l19 = s_i32_0;
                            s_i32_0 = l19;
                        }
                    }
                    l20 = s_i32_0;
                    l21 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l22 = s_i32_0;
                    ops::i32_store(vm, 0, l22, 0u32, ops::i32_add(l22, 16i32))?;
                    ops::i32_store(vm, 0, l22, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l22, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l22, 12u32, 1i32)?;
                    l23 = l22;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 8i32, host)?;
                    l24 = s_i32_0;
                    ops::i32_store8(vm, 0, l24, 0u32, l21)?;
                    ops::i32_store(vm, 0, l24, 4u32, l23)?;
                    s_i32_2 = ops::i32_load(vm, 0, l20, 0u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 6usize, l24, l6, s_i32_2, host)?;
                    s_i64_2 = ops::i64_load(vm, 0, l20, 8u32)?;
                    s_i64_1 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 7usize, l0, s_i64_2, host)?;
                    let __t0 = s_i32_0;
                    let __t1 = s_i64_1;
                    return dispatch.tail_step_p_i32_i64_ret_i32(c_map, 8usize, __t0, __t1);
                } else {
                }
            }
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l5, 0u32)?;
            'blk_4: {
                if ops::i32_eq(s_i32_0, 4i32) != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l5, 12u32)?;
                    l25 = s_i32_0;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 19i32, host)?;
                    l26 = s_i32_1;
                    ops::i32_store(vm, 0, l26, 0u32, ops::i32_add(l26, 16i32))?;
                    ops::i32_store(vm, 0, l26, 4u32, 3i32)?;
                    ops::i32_store(vm, 0, l26, 8u32, 3i32)?;
                    ops::i32_store(vm, 0, l26, 12u32, 1i32)?;
                    ops::i32_store8(vm, 0, l26, 16u32, 108i32)?;
                    ops::i32_store8(vm, 0, l26, 17u32, 101i32)?;
                    ops::i32_store8(vm, 0, l26, 18u32, 116i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l25, l26, host)?;
                    'blk_5: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 19i32, host)?;
                            l27 = s_i32_1;
                            ops::i32_store(vm, 0, l27, 0u32, ops::i32_add(l27, 16i32))?;
                            ops::i32_store(vm, 0, l27, 4u32, 3i32)?;
                            ops::i32_store(vm, 0, l27, 8u32, 3i32)?;
                            ops::i32_store(vm, 0, l27, 12u32, 1i32)?;
                            ops::i32_store8(vm, 0, l27, 16u32, 100i32)?;
                            ops::i32_store8(vm, 0, l27, 17u32, 105i32)?;
                            ops::i32_store8(vm, 0, l27, 18u32, 109i32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l25, l27, host)?;
                        }
                    }
                    'blk_6: {
                        if s_i32_0 != 0 {
                            let __t2 = l0;
                            let __t3 = l3;
                            let __t4 = 0i32;
                            let __t5 = 0i32;
                            let __t6 = l2;
                            return dispatch.tail_step_p_i32_i64_i32_i32_i32_ret_i32(c_map, 10usize, __t2, __t3, __t4, __t5, __t6);
                        } else {
                        }
                    }
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 21i32, host)?;
                    l28 = s_i32_1;
                    ops::i32_store(vm, 0, l28, 0u32, ops::i32_add(l28, 16i32))?;
                    ops::i32_store(vm, 0, l28, 4u32, 5i32)?;
                    ops::i32_store(vm, 0, l28, 8u32, 5i32)?;
                    ops::i32_store(vm, 0, l28, 12u32, 1i32)?;
                    ops::i32_store8(vm, 0, l28, 16u32, 99i32)?;
                    ops::i32_store8(vm, 0, l28, 17u32, 111i32)?;
                    ops::i32_store8(vm, 0, l28, 18u32, 110i32)?;
                    ops::i32_store8(vm, 0, l28, 19u32, 115i32)?;
                    ops::i32_store8(vm, 0, l28, 20u32, 116i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l25, l28, host)?;
                    'blk_7: {
                        if s_i32_0 != 0 {
                            let __t7 = l0;
                            let __t8 = l3;
                            let __t9 = 1i32;
                            let __t10 = 0i32;
                            let __t11 = l2;
                            return dispatch.tail_step_p_i32_i64_i32_i32_i32_ret_i32(c_map, 10usize, __t7, __t8, __t9, __t10, __t11);
                        } else {
                        }
                    }
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 19i32, host)?;
                    l29 = s_i32_1;
                    ops::i32_store(vm, 0, l29, 0u32, ops::i32_add(l29, 16i32))?;
                    ops::i32_store(vm, 0, l29, 4u32, 3i32)?;
                    ops::i32_store(vm, 0, l29, 8u32, 3i32)?;
                    ops::i32_store(vm, 0, l29, 12u32, 1i32)?;
                    ops::i32_store8(vm, 0, l29, 16u32, 115i32)?;
                    ops::i32_store8(vm, 0, l29, 17u32, 101i32)?;
                    ops::i32_store8(vm, 0, l29, 18u32, 116i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l25, l29, host)?;
                    'blk_8: {
                        if s_i32_0 != 0 {
                            let __t12 = l0;
                            let __t13 = l3;
                            let __t14 = l2;
                            return dispatch.tail_step_p_i32_i64_i32_ret_i32(c_map, 11usize, __t12, __t13, __t14);
                        } else {
                        }
                    }
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 22i32, host)?;
                    l30 = s_i32_1;
                    ops::i32_store(vm, 0, l30, 0u32, ops::i32_add(l30, 16i32))?;
                    ops::i32_store(vm, 0, l30, 4u32, 6i32)?;
                    ops::i32_store(vm, 0, l30, 8u32, 6i32)?;
                    ops::i32_store(vm, 0, l30, 12u32, 1i32)?;
                    ops::i32_store8(vm, 0, l30, 16u32, 114i32)?;
                    ops::i32_store8(vm, 0, l30, 17u32, 101i32)?;
                    ops::i32_store8(vm, 0, l30, 18u32, 116i32)?;
                    ops::i32_store8(vm, 0, l30, 19u32, 117i32)?;
                    ops::i32_store8(vm, 0, l30, 20u32, 114i32)?;
                    ops::i32_store8(vm, 0, l30, 21u32, 110i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l25, l30, host)?;
                    'blk_9: {
                        if s_i32_0 != 0 {
                            let __t15 = l0;
                            let __t16 = l3;
                            let __t17 = l2;
                            return dispatch.tail_step_p_i32_i64_i32_ret_i32(c_map, 12usize, __t15, __t16, __t17);
                        } else {
                        }
                    }
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, l4, host)?;
                    l31 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l31, 0u32)?;
                    'blk_10: {
                        if ops::i32_eq(s_i32_0, 41i32) != 0 {
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l0, ops::i64_add(l4, 1i64), l2, host)?;
                            l32 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l32, 0u32)?;
                            'blk_11: {
                                if ops::i32_eq(s_i32_0, 1i32) != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l32, 8u32)?;
                                    l33 = s_i32_0;
                                    l34 = 1i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                    l35 = s_i32_0;
                                    ops::i32_store(vm, 0, l35, 0u32, ops::i32_add(l35, 16i32))?;
                                    ops::i32_store(vm, 0, l35, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l35, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l35, 12u32, 1i32)?;
                                    vm.deduct_1(host)?;
                                    l36 = l35;
                                    l37 = 0i64;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                    l38 = s_i32_0;
                                    ops::i32_store(vm, 0, l38, 0u32, l36)?;
                                    ops::i64_store(vm, 0, l38, 8u32, l37)?;
                                    l39 = l38;
                                    l40 = l33;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 12i32, host)?;
                                    l41 = s_i32_0;
                                    ops::i32_store(vm, 0, l41, 0u32, l34)?;
                                    ops::i32_store(vm, 0, l41, 4u32, l39)?;
                                    ops::i32_store(vm, 0, l41, 8u32, l40)?;
                                    l42 = l41;
                                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l42));
                                } else {
                                    s_i32_0 = ops::i32_load(vm, 0, l32, 4u32)?;
                                    l43 = s_i32_0;
                                    s_i32_0 = l43;
                                }
                            }
                            l44 = s_i32_0;
                            s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, s_i32_1, host)?;
                            s_i32_3 = ops::i32_load(vm, 0, l44, 0u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 14usize, 0i32, s_i32_1, l25, s_i32_3, host)?;
                            s_i64_2 = ops::i64_load(vm, 0, l44, 8u32)?;
                            s_i64_1 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 7usize, l0, s_i64_2, host)?;
                            let __t18 = s_i32_0;
                            let __t19 = s_i64_1;
                            return dispatch.tail_step_p_i32_i64_ret_i32(c_map, 8usize, __t18, __t19);
                        } else {
                        }
                    }
                } else {
                }
            }
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l0, l3, l2, host)?;
    l45 = s_i32_0;
    vm.deduct_1(host)?;
    s_i32_0 = ops::i32_load(vm, 0, l45, 0u32)?;
    'blk_12: {
        if ops::i32_eq(s_i32_0, 1i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l45, 8u32)?;
            l46 = s_i32_0;
            l47 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l48 = s_i32_0;
            ops::i32_store(vm, 0, l48, 0u32, ops::i32_add(l48, 16i32))?;
            ops::i32_store(vm, 0, l48, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l48, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l48, 12u32, 1i32)?;
            l49 = l48;
            l50 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l51 = s_i32_0;
            ops::i32_store(vm, 0, l51, 0u32, l49)?;
            ops::i64_store(vm, 0, l51, 8u32, l50)?;
            l52 = l51;
            l53 = l46;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 12i32, host)?;
            l54 = s_i32_0;
            ops::i32_store(vm, 0, l54, 0u32, l47)?;
            ops::i32_store(vm, 0, l54, 4u32, l52)?;
            ops::i32_store(vm, 0, l54, 8u32, l53)?;
            l55 = l54;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l55));
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l45, 4u32)?;
            l56 = s_i32_0;
            s_i32_0 = l56;
        }
    }
    l57 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l57, 0u32)?;
    s_i64_2 = ops::i64_load(vm, 0, l57, 8u32)?;
    s_i64_1 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 7usize, l0, s_i64_2, host)?;
    let __t20 = s_i32_0;
    let __t21 = s_i64_1;
    return dispatch.tail_step_p_i32_i64_ret_i32(c_map, 8usize, __t20, __t21);
    }

    #[inline(never)]
    pub fn f_50d32aa6b8a6(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_50d32aa6b8a6_step(vm, dispatch, g_map, c_map, p0, p1, p2, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_dcfd2a40fa54(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, l1, host)?;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 20u32)?;
    l2 = s_i32_0;
    return Ok(l2);
    }

    #[inline(never)]
    pub fn f_673ed8b1c607(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = 0i64;
    let mut l2: i32 = 0i32;
    let mut l3: i64 = 0i64;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i64 = 0i64;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut l10: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l1 = ops::i64_extend_i32_u(s_i32_0);
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, 8i64, host)?;
    l2 = s_i32_0;
    l3 = 0i64;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l3, l1)) != 0 {
                break 'blk_1;
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l3, host)?;
            l4 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l4, 0u32)?;
            'blk_3: {
                if ops::i32_eq(s_i32_0, 4i32) != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l4, 12u32)?;
                    l5 = s_i32_0;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 22i32, host)?;
                    l6 = s_i32_1;
                    ops::i32_store(vm, 0, l6, 0u32, ops::i32_add(l6, 16i32))?;
                    ops::i32_store(vm, 0, l6, 4u32, 6i32)?;
                    ops::i32_store(vm, 0, l6, 8u32, 6i32)?;
                    ops::i32_store(vm, 0, l6, 12u32, 1i32)?;
                    ops::i32_store8(vm, 0, l6, 16u32, 115i32)?;
                    ops::i32_store8(vm, 0, l6, 17u32, 116i32)?;
                    ops::i32_store8(vm, 0, l6, 18u32, 114i32)?;
                    ops::i32_store8(vm, 0, l6, 19u32, 117i32)?;
                    ops::i32_store8(vm, 0, l6, 20u32, 99i32)?;
                    ops::i32_store8(vm, 0, l6, 21u32, 116i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l5, l6, host)?;
                    'blk_4: {
                        if s_i32_0 != 0 {
                            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 5usize, l0, ops::i64_add(l3, 1i64), host)?;
                            l7 = s_i64_0;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l7, host)?;
                            l8 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l8, 0u32)?;
                            'blk_5: {
                                if ops::i32_eq(s_i32_0, 4i32) != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l8, 12u32)?;
                                    l9 = s_i32_0;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l2, l9, host)?;
                                } else {
                                }
                            }
                        } else {
                        }
                    }
                } else {
                }
            }
            l3 = ops::i64_add(l3, 1i64);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l2, host)?;
    l10 = s_i32_0;
    return Ok(l10);
    }

    #[inline(never)]
    pub fn f_9c206dea8961(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = 0i64;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i64 = 0i64;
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
    let mut l26: i64 = 0i64;
    let mut l27: i32 = 0i32;
    let mut l28: i32 = 0i32;
    let mut l29: i32 = 0i32;
    let mut l30: i32 = 0i32;
    let mut l31: i32 = 0i32;
    let mut l32: i32 = 0i32;
    let mut l33: i32 = 0i32;
    let mut l34: i32 = 0i32;
    let mut l35: i32 = 0i32;
    let mut l36: i64 = 0i64;
    let mut l37: i32 = 0i32;
    let mut l38: i32 = 0i32;
    let mut l39: i32 = 0i32;
    let mut l40: i32 = 0i32;
    let mut l41: i32 = 0i32;
    let mut l42: i64 = 0i64;
    let mut l43: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, l1, host)?;
    l2 = s_i64_0;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l2, host)?;
    l3 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l3, 0u32)?;
    'blk_1: {
        if ops::i32_eq(s_i32_0, 4i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l3, 12u32)?;
            l4 = s_i32_0;
            s_i32_0 = l4;
        } else {
            l5 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l6 = s_i32_0;
            ops::i32_store(vm, 0, l6, 0u32, ops::i32_add(l6, 16i32))?;
            ops::i32_store(vm, 0, l6, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l6, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l6, 12u32, 1i32)?;
            l7 = l6;
            l8 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l9 = s_i32_0;
            ops::i32_store(vm, 0, l9, 0u32, l7)?;
            ops::i64_store(vm, 0, l9, 8u32, l8)?;
            l10 = l9;
            l11 = 12i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 4i32, host)?;
            l12 = s_i32_0;
            ops::i32_store(vm, 0, l12, 0u32, l11)?;
            s_i32_1 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l0, l2, host)?;
            s_i32_1 = ops::i32_load(vm, 0, s_i32_1, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l12, s_i32_1, host)?;
            l13 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l14 = s_i32_0;
            ops::i32_store(vm, 0, l14, 0u32, l5)?;
            ops::i32_store(vm, 0, l14, 4u32, l10)?;
            ops::i32_store(vm, 0, l14, 8u32, l13)?;
            l15 = l14;
            return Ok(l15);
        }
    }
    l16 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 6usize, 4i64, host)?;
    l17 = s_i32_0;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l17, l16, host)?;
    l18 = ops::i64_add(l2, 1i64);
    l19 = 1i32;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(l19) != 0 {
                break 'blk_2;
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l18, host)?;
            l20 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l20, 0u32)?;
            'blk_4: {
                if ops::i32_eq(s_i32_0, 37i32) != 0 {
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, ops::i64_add(l18, 1i64), host)?;
                    l21 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l21, 0u32)?;
                    'blk_5: {
                        if ops::i32_eq(s_i32_0, 4i32) != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l21, 12u32)?;
                            l22 = s_i32_0;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l17, l22, host)?;
                            l18 = ops::i64_add(l18, 2i64);
                        } else {
                            l23 = 1i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l24 = s_i32_0;
                            ops::i32_store(vm, 0, l24, 0u32, ops::i32_add(l24, 16i32))?;
                            ops::i32_store(vm, 0, l24, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l24, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l24, 12u32, 1i32)?;
                            l25 = l24;
                            l26 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l27 = s_i32_0;
                            ops::i32_store(vm, 0, l27, 0u32, l25)?;
                            ops::i64_store(vm, 0, l27, 8u32, l26)?;
                            l28 = l27;
                            l29 = 12i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 4i32, host)?;
                            l30 = s_i32_0;
                            ops::i32_store(vm, 0, l30, 0u32, l29)?;
                            s_i32_1 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l0, ops::i64_add(l18, 1i64), host)?;
                            s_i32_1 = ops::i32_load(vm, 0, s_i32_1, 4u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l30, s_i32_1, host)?;
                            l31 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                            l32 = s_i32_0;
                            ops::i32_store(vm, 0, l32, 0u32, l23)?;
                            ops::i32_store(vm, 0, l32, 4u32, l28)?;
                            ops::i32_store(vm, 0, l32, 8u32, l31)?;
                            l33 = l32;
                            return Ok(l33);
                        }
                    }
                } else {
                    l19 = 0i32;
                }
            }
            continue 'blk_3;
            break 'blk_3;
        }
    }
    l34 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l17, host)?;
    l35 = s_i32_0;
    l36 = l18;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l37 = s_i32_0;
    ops::i32_store(vm, 0, l37, 0u32, l35)?;
    ops::i64_store(vm, 0, l37, 8u32, l36)?;
    l38 = l37;
    l39 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 4i32, host)?;
    l40 = s_i32_0;
    ops::i32_store(vm, 0, l40, 0u32, l39)?;
    l41 = l40;
    l42 = 0i64;
    l43 = 0i64;
    l44 = 0i32;
    l45 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 24i32, host)?;
    l46 = s_i32_0;
    ops::i64_store(vm, 0, l46, 0u32, l42)?;
    ops::i64_store(vm, 0, l46, 8u32, l43)?;
    ops::i32_store(vm, 0, l46, 16u32, l44)?;
    ops::i32_store(vm, 0, l46, 20u32, l45)?;
    l47 = l46;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l48 = s_i32_0;
    ops::i32_store(vm, 0, l48, 0u32, ops::i32_add(l48, 16i32))?;
    ops::i32_store(vm, 0, l48, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l48, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l48, 12u32, 1i32)?;
    l49 = l48;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
    l50 = s_i32_0;
    ops::i32_store(vm, 0, l50, 0u32, l41)?;
    ops::i32_store(vm, 0, l50, 4u32, l47)?;
    ops::i32_store(vm, 0, l50, 8u32, l49)?;
    l51 = l50;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
    l52 = s_i32_0;
    ops::i32_store(vm, 0, l52, 0u32, l34)?;
    ops::i32_store(vm, 0, l52, 4u32, l38)?;
    ops::i32_store(vm, 0, l52, 8u32, l51)?;
    l53 = l52;
    return Ok(l53);
    }

    #[inline(never)]
    pub fn f_c7c0dc65ed5c_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = p2;
    let mut l3: i64 = 0i64;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i64 = 0i64;
    let mut l10: i32 = 0i32;
    let mut l11: i32 = 0i32;
    let mut l12: i32 = 0i32;
    let mut l13: i32 = 0i32;
    let mut l14: i64 = 0i64;
    let mut l15: i32 = 0i32;
    let mut l16: i32 = 0i32;
    let mut l17: i32 = 0i32;
    let mut l18: i32 = 0i32;
    let mut l19: i32 = 0i32;
    let mut l20: i32 = 0i32;
    let mut l21: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l3 = ops::i64_add(l1, 1i64);
    l5 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l6 = s_i32_0;
    ops::i32_store(vm, 0, l6, 0u32, ops::i32_add(l6, 16i32))?;
    ops::i32_store(vm, 0, l6, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l6, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l6, 12u32, 1i32)?;
    l7 = l6;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
    l8 = s_i32_0;
    ops::i32_store8(vm, 0, l8, 0u32, l5)?;
    ops::i32_store(vm, 0, l8, 4u32, l7)?;
    l4 = l8;
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 2usize, l0, l3, host)?;
    l9 = s_i64_0;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, l9, host)?;
    l10 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l10, 0u32)?;
    'blk_1: {
        if ops::i32_eq(s_i32_0, 4i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l10, 12u32)?;
            l11 = s_i32_0;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 18i32, host)?;
            l12 = s_i32_1;
            ops::i32_store(vm, 0, l12, 0u32, ops::i32_add(l12, 16i32))?;
            ops::i32_store(vm, 0, l12, 4u32, 2i32)?;
            ops::i32_store(vm, 0, l12, 8u32, 2i32)?;
            ops::i32_store(vm, 0, l12, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l12, 16u32, 97i32)?;
            ops::i32_store8(vm, 0, l12, 17u32, 115i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l11, l12, host)?;
        } else {
            s_i32_0 = 0i32;
        }
    }
    l13 = s_i32_0;
    'blk_2: {
        if l13 != 0 {
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 5usize, l0, ops::i64_add(l9, 1i64), host)?;
            l14 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, l14, host)?;
            l15 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l15, 0u32)?;
            'blk_3: {
                if ops::i32_eq(s_i32_0, 4i32) != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l15, 12u32)?;
                    l16 = s_i32_0;
                    l17 = 1i32;
                    l18 = l16;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                    l19 = s_i32_0;
                    ops::i32_store8(vm, 0, l19, 0u32, l17)?;
                    ops::i32_store(vm, 0, l19, 4u32, l18)?;
                    l4 = l19;
                    l3 = ops::i64_add(l14, 1i64);
                } else {
                    l20 = 12i32;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 4i32, host)?;
                    l21 = s_i32_2;
                    ops::i32_store(vm, 0, l21, 0u32, l20)?;
                    let __t0 = l0;
                    let __t1 = l14;
                    let __t2 = l21;
                    return dispatch.tail_step_p_i32_i64_i32_ret_i32(c_map, 6usize, __t0, __t1, __t2);
                }
            }
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l2, l4, host)?;
    let __t3 = s_i32_0;
    let __t4 = l3;
    return dispatch.tail_step_p_i32_i64_ret_i32(c_map, 8usize, __t3, __t4);
    }

    #[inline(never)]
    pub fn f_c7c0dc65ed5c(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_c7c0dc65ed5c_step(vm, dispatch, g_map, c_map, p0, p1, p2, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_2a772fe8762b_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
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
    let mut l17: i32 = 0i32;
    let mut l18: i32 = 0i32;
    let mut l19: i32 = 0i32;
    let mut l20: i32 = 0i32;
    let mut l21: i64 = 0i64;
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
    let mut l48: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, ops::i64_add(l1, 1i64), host)?;
    l3 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l3, 0u32)?;
    'blk_1: {
        if ops::i32_eq(s_i32_0, 1i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l3, 8u32)?;
            l4 = s_i32_0;
            l5 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l6 = s_i32_0;
            ops::i32_store(vm, 0, l6, 0u32, ops::i32_add(l6, 16i32))?;
            ops::i32_store(vm, 0, l6, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l6, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l6, 12u32, 1i32)?;
            l7 = l6;
            l8 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l9 = s_i32_0;
            ops::i32_store(vm, 0, l9, 0u32, l7)?;
            ops::i64_store(vm, 0, l9, 8u32, l8)?;
            l10 = l9;
            l11 = l4;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l12 = s_i32_0;
            ops::i32_store(vm, 0, l12, 0u32, l5)?;
            ops::i32_store(vm, 0, l12, 4u32, l10)?;
            ops::i32_store(vm, 0, l12, 8u32, l11)?;
            l13 = l12;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l13));
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l3, 4u32)?;
            l14 = s_i32_0;
            s_i32_0 = l14;
        }
    }
    l15 = s_i32_0;
    s_i64_1 = ops::i64_load(vm, 0, l15, 8u32)?;
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 3usize, l0, s_i64_1, host)?;
    l16 = s_i64_0;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l0, l16, host)?;
    l17 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l17, 0u32)?;
    'blk_2: {
        if ops::i32_eq(s_i32_0, 34i32) != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l17, 0u32)?;
            'blk_3: {
                if ops::i32_eq(s_i32_0, 35i32) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = 0i32;
                }
            }
        }
    }
    l18 = s_i32_0;
    'blk_4: {
        if ops::i32_eqz(l18) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l15, 0u32)?;
            l19 = s_i32_0;
            l20 = l19;
            s_i32_0 = ops::i32_load(vm, 0, l19, 4u32)?;
            l21 = ops::i64_sub(ops::i64_extend_i32_u(s_i32_0), 1i64);
            s_i32_1 = ops::i32_load(vm, 0, l20, 4u32)?;
            'blk_5: {
                if ops::i64_lt_u(l21, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    l22 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l20, l21, host)?;
                    l23 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                    l24 = s_i32_0;
                    ops::i32_store8(vm, 0, l24, 0u32, l22)?;
                    ops::i32_store(vm, 0, l24, 4u32, l23)?;
                    s_i32_0 = l24;
                } else {
                    l25 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l26 = s_i32_0;
                    ops::i32_store(vm, 0, l26, 0u32, ops::i32_add(l26, 16i32))?;
                    ops::i32_store(vm, 0, l26, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l26, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l26, 12u32, 1i32)?;
                    l27 = l26;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                    l28 = s_i32_0;
                    ops::i32_store8(vm, 0, l28, 0u32, l25)?;
                    ops::i32_store(vm, 0, l28, 4u32, l27)?;
                    s_i32_0 = l28;
                }
            }
            l29 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l29, 0u32)?;
            'blk_6: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l29, 4u32)?;
                    l30 = s_i32_0;
                    s_i32_0 = l30;
                } else {
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 19i32, host)?;
                    l31 = s_i32_0;
                    ops::i32_store(vm, 0, l31, 0u32, ops::i32_add(l31, 16i32))?;
                    ops::i32_store(vm, 0, l31, 4u32, 3i32)?;
                    ops::i32_store(vm, 0, l31, 8u32, 3i32)?;
                    ops::i32_store(vm, 0, l31, 12u32, 1i32)?;
                    ops::i32_store8(vm, 0, l31, 16u32, 109i32)?;
                    ops::i32_store8(vm, 0, l31, 17u32, 111i32)?;
                    ops::i32_store8(vm, 0, l31, 18u32, 100i32)?;
                    s_i32_0 = l31;
                }
            }
            l32 = s_i32_0;
            l33 = 0i32;
            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l34 = s_i32_3;
            ops::i32_store(vm, 0, l34, 0u32, ops::i32_add(l34, 16i32))?;
            ops::i32_store(vm, 0, l34, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l34, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l34, 12u32, 1i32)?;
            l35 = l34;
            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l36 = s_i32_3;
            ops::i32_store8(vm, 0, l36, 0u32, l33)?;
            ops::i32_store(vm, 0, l36, 4u32, l35)?;
            s_i32_2 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l32, l36, host)?;
            l37 = s_i32_2;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
            l38 = s_i32_2;
            ops::i32_store(vm, 0, l38, 0u32, ops::i32_add(l38, 16i32))?;
            ops::i32_store(vm, 0, l38, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l38, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l38, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l38, 16u32, l37)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 7usize, l2, l19, l38, host)?;
            s_i64_1 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 8usize, l0, l16, host)?;
            let __t0 = s_i32_0;
            let __t1 = s_i64_1;
            return dispatch.tail_step_p_i32_i64_ret_i32(c_map, 9usize, __t0, __t1);
        } else {
        }
    }
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 10usize, l0, ops::i64_add(l16, 1i64), host)?;
    l16 = s_i64_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 11usize, 4i64, host)?;
    l39 = s_i32_0;
    l40 = 0i32;
    'blk_7: {
        'blk_8: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i32_eqz(l40)) != 0 {
                break 'blk_7;
            }
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 10usize, l0, l16, host)?;
            l16 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l0, l16, host)?;
            l41 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l41, 0u32)?;
            'blk_9: {
                if ops::i32_eq(s_i32_0, 0i32) != 0 {
                    l40 = 1i32;
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l41, 0u32)?;
                    'blk_10: {
                        if ops::i32_eq(s_i32_0, 30i32) != 0 {
                            l16 = ops::i64_add(l16, 1i64);
                            l40 = 1i32;
                        } else {
                            s_i32_0 = ops::i32_load(vm, 0, l41, 0u32)?;
                            'blk_11: {
                                if ops::i32_eq(s_i32_0, 31i32) != 0 {
                                    l16 = ops::i64_add(l16, 1i64);
                                    l40 = 1i32;
                                } else {
                                    s_i32_0 = ops::i32_load(vm, 0, l41, 0u32)?;
                                    'blk_12: {
                                        if ops::i32_eq(s_i32_0, 36i32) != 0 {
                                            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 8usize, l0, ops::i64_add(l16, 1i64), host)?;
                                            l16 = s_i64_0;
                                            l40 = 1i32;
                                        } else {
                                            s_i32_0 = ops::i32_load(vm, 0, l41, 0u32)?;
                                            'blk_13: {
                                                if ops::i32_eq(s_i32_0, 4i32) != 0 {
                                                    s_i32_0 = ops::i32_load(vm, 0, l41, 12u32)?;
                                                    l42 = s_i32_0;
                                                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 12usize, l0, l16, l42, host)?;
                                                    l43 = s_i32_0;
                                                    s_i32_0 = ops::i32_load(vm, 0, l43, 0u32)?;
                                                    'blk_14: {
                                                        if ops::i32_eq(s_i32_0, 1i32) != 0 {
                                                            s_i32_0 = ops::i32_load(vm, 0, l43, 8u32)?;
                                                            l44 = s_i32_0;
                                                            l45 = 1i32;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                            l46 = s_i32_0;
                                                            ops::i32_store(vm, 0, l46, 0u32, ops::i32_add(l46, 16i32))?;
                                                            ops::i32_store(vm, 0, l46, 4u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l46, 8u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l46, 12u32, 1i32)?;
                                                            l47 = l46;
                                                            l48 = 0i64;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                            l49 = s_i32_0;
                                                            ops::i32_store(vm, 0, l49, 0u32, l47)?;
                                                            ops::i64_store(vm, 0, l49, 8u32, l48)?;
                                                            l50 = l49;
                                                            l51 = l44;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                                                            l52 = s_i32_0;
                                                            ops::i32_store(vm, 0, l52, 0u32, l45)?;
                                                            ops::i32_store(vm, 0, l52, 4u32, l50)?;
                                                            ops::i32_store(vm, 0, l52, 8u32, l51)?;
                                                            l53 = l52;
                                                            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l53));
                                                        } else {
                                                            s_i32_0 = ops::i32_load(vm, 0, l43, 4u32)?;
                                                            l54 = s_i32_0;
                                                            s_i32_0 = l54;
                                                        }
                                                    }
                                                    l55 = s_i32_0;
                                                    s_i32_1 = ops::i32_load(vm, 0, l55, 0u32)?;
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 13usize, l39, s_i32_1, host)?;
                                                    s_i64_1 = ops::i64_load(vm, 0, l55, 8u32)?;
                                                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 3usize, l0, s_i64_1, host)?;
                                                    l16 = s_i64_0;
                                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l0, l16, host)?;
                                                    l56 = s_i32_0;
                                                    s_i32_0 = ops::i32_load(vm, 0, l56, 0u32)?;
                                                    'blk_15: {
                                                        if ops::i32_eq(s_i32_0, 29i32) != 0 {
                                                            l16 = ops::i64_add(l16, 1i64);
                                                        } else {
                                                            s_i32_0 = ops::i32_load(vm, 0, l56, 0u32)?;
                                                            'blk_16: {
                                                                if ops::i32_eq(s_i32_0, 31i32) != 0 {
                                                                    l16 = ops::i64_add(l16, 1i64);
                                                                    l40 = 1i32;
                                                                } else {
                                                                    s_i32_0 = ops::i32_load(vm, 0, l56, 0u32)?;
                                                                    'blk_17: {
                                                                        if ops::i32_eq(s_i32_0, 30i32) != 0 {
                                                                            l16 = ops::i64_add(l16, 1i64);
                                                                            l40 = 1i32;
                                                                        } else {
                                                                        }
                                                                    }
                                                                }
                                                            }
                                                        }
                                                    }
                                                } else {
                                                    l57 = 11i32;
                                                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                                    l58 = s_i32_2;
                                                    ops::i32_store(vm, 0, l58, 0u32, l57)?;
                                                    let __t2 = l0;
                                                    let __t3 = l16;
                                                    let __t4 = l58;
                                                    return dispatch.tail_step_p_i32_i64_i32_ret_i32(c_map, 14usize, __t2, __t3, __t4);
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
            continue 'blk_8;
            break 'blk_8;
        }
    }
    s_i32_1 = ops::i32_load(vm, 0, l15, 0u32)?;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, l39, host)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 7usize, l2, s_i32_1, s_i32_2, host)?;
    let __t5 = s_i32_0;
    let __t6 = l16;
    return dispatch.tail_step_p_i32_i64_ret_i32(c_map, 9usize, __t5, __t6);
    }

    #[inline(never)]
    pub fn f_2a772fe8762b(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_2a772fe8762b_step(vm, dispatch, g_map, c_map, p0, p1, p2, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_427c74cb6d2d_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = p2;
    let mut l3: i64 = 0i64;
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
    let mut l15: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l3 = ops::i64_add(l1, 1i64);
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, 4i64, host)?;
    l4 = s_i32_0;
    l5 = 1i32;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(l5) != 0 {
                break 'blk_1;
            }
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 2usize, l0, l3, host)?;
            l3 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, l3, host)?;
            l6 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l6, 0u32)?;
            'blk_3: {
                if ops::i32_eq(s_i32_0, 1i32) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l6, 0u32)?;
                    'blk_4: {
                        if ops::i32_eq(s_i32_0, 0i32) != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_0 = ops::i32_load(vm, 0, l6, 0u32)?;
                            'blk_5: {
                                if ops::i32_eq(s_i32_0, 4i32) != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l6, 12u32)?;
                                    l7 = s_i32_0;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 19i32, host)?;
                                    l8 = s_i32_1;
                                    ops::i32_store(vm, 0, l8, 0u32, ops::i32_add(l8, 16i32))?;
                                    ops::i32_store(vm, 0, l8, 4u32, 3i32)?;
                                    ops::i32_store(vm, 0, l8, 8u32, 3i32)?;
                                    ops::i32_store(vm, 0, l8, 12u32, 1i32)?;
                                    ops::i32_store8(vm, 0, l8, 16u32, 111i32)?;
                                    ops::i32_store8(vm, 0, l8, 17u32, 117i32)?;
                                    ops::i32_store8(vm, 0, l8, 18u32, 116i32)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l7, l8, host)?;
                                } else {
                                    s_i32_0 = 0i32;
                                }
                            }
                        }
                    }
                }
            }
            l9 = s_i32_0;
            'blk_6: {
                if l9 != 0 {
                    l5 = 0i32;
                } else {
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 6usize, l0, l3, l2, host)?;
                    l10 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l10, 0u32)?;
                    'blk_7: {
                        if ops::i32_eq(s_i32_0, 1i32) != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l10, 8u32)?;
                            l11 = s_i32_0;
                            l12 = 1i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                            l13 = s_i32_0;
                            ops::i32_store(vm, 0, l13, 0u32, ops::i32_add(l13, 16i32))?;
                            ops::i32_store(vm, 0, l13, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l13, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l13, 12u32, 1i32)?;
                            l14 = l13;
                            l15 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                            l16 = s_i32_0;
                            ops::i32_store(vm, 0, l16, 0u32, l14)?;
                            ops::i64_store(vm, 0, l16, 8u32, l15)?;
                            l17 = l16;
                            l18 = l11;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
                            l19 = s_i32_0;
                            ops::i32_store(vm, 0, l19, 0u32, l12)?;
                            ops::i32_store(vm, 0, l19, 4u32, l17)?;
                            ops::i32_store(vm, 0, l19, 8u32, l18)?;
                            l20 = l19;
                            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l20));
                        } else {
                            s_i32_0 = ops::i32_load(vm, 0, l10, 4u32)?;
                            l21 = s_i32_0;
                            s_i32_0 = l21;
                        }
                    }
                    l22 = s_i32_0;
                    s_i32_1 = ops::i32_load(vm, 0, l22, 0u32)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l4, s_i32_1, host)?;
                    s_i64_0 = ops::i64_load(vm, 0, l22, 8u32)?;
                    l3 = s_i64_0;
                }
            }
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 8usize, l0, l3, host)?;
    l3 = s_i64_0;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, l3, host)?;
    l23 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l23, 0u32)?;
    'blk_8: {
        if ops::i32_eq(s_i32_0, 4i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l23, 12u32)?;
            l24 = s_i32_0;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 19i32, host)?;
            l25 = s_i32_1;
            ops::i32_store(vm, 0, l25, 0u32, ops::i32_add(l25, 16i32))?;
            ops::i32_store(vm, 0, l25, 4u32, 3i32)?;
            ops::i32_store(vm, 0, l25, 8u32, 3i32)?;
            ops::i32_store(vm, 0, l25, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l25, 16u32, 111i32)?;
            ops::i32_store8(vm, 0, l25, 17u32, 117i32)?;
            ops::i32_store8(vm, 0, l25, 18u32, 116i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l24, l25, host)?;
        } else {
            s_i32_0 = 0i32;
        }
    }
    l26 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l4, host)?;
    l27 = s_i32_0;
    'blk_9: {
        if ops::i32_eqz(l26) != 0 {
            l28 = 11i32;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 4i32, host)?;
            l29 = s_i32_2;
            ops::i32_store(vm, 0, l29, 0u32, l28)?;
            let __t0 = l0;
            let __t1 = l3;
            let __t2 = l29;
            return dispatch.tail_step_p_i32_i64_i32_ret_i32(c_map, 10usize, __t0, __t1, __t2);
        } else {
        }
    }
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 2usize, l0, ops::i64_add(l3, 1i64), host)?;
    l3 = s_i64_0;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, l3, host)?;
    l30 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l30, 0u32)?;
    'blk_10: {
        if ops::i32_eq(s_i32_0, 1i32) != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l30, 0u32)?;
            'blk_11: {
                if ops::i32_eq(s_i32_0, 0i32) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = 0i32;
                }
            }
        }
    }
    l31 = s_i32_0;
    'blk_12: {
        if l31 != 0 {
            l32 = 0i32;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l33 = s_i32_1;
            ops::i32_store(vm, 0, l33, 0u32, ops::i32_add(l33, 16i32))?;
            ops::i32_store(vm, 0, l33, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l33, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l33, 12u32, 1i32)?;
            l34 = l33;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 8i32, host)?;
            l35 = s_i32_1;
            ops::i32_store8(vm, 0, l35, 0u32, l32)?;
            ops::i32_store(vm, 0, l35, 4u32, l34)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l27, l35, host)?;
            let __t3 = s_i32_0;
            let __t4 = l3;
            return dispatch.tail_step_p_i32_i64_ret_i32(c_map, 12usize, __t3, __t4);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 6usize, l0, l3, l2, host)?;
    l36 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l36, 0u32)?;
    'blk_13: {
        if ops::i32_eq(s_i32_0, 1i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l36, 8u32)?;
            l37 = s_i32_0;
            l38 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l39 = s_i32_0;
            ops::i32_store(vm, 0, l39, 0u32, ops::i32_add(l39, 16i32))?;
            ops::i32_store(vm, 0, l39, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l39, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l39, 12u32, 1i32)?;
            l40 = l39;
            l41 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l42 = s_i32_0;
            ops::i32_store(vm, 0, l42, 0u32, l40)?;
            ops::i64_store(vm, 0, l42, 8u32, l41)?;
            l43 = l42;
            l44 = l37;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
            l45 = s_i32_0;
            ops::i32_store(vm, 0, l45, 0u32, l38)?;
            ops::i32_store(vm, 0, l45, 4u32, l43)?;
            ops::i32_store(vm, 0, l45, 8u32, l44)?;
            l46 = l45;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l46));
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l36, 4u32)?;
            l47 = s_i32_0;
            s_i32_0 = l47;
        }
    }
    l48 = s_i32_0;
    l49 = 1i32;
    s_i32_1 = ops::i32_load(vm, 0, l48, 0u32)?;
    l50 = s_i32_1;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 8i32, host)?;
    l51 = s_i32_1;
    ops::i32_store8(vm, 0, l51, 0u32, l49)?;
    ops::i32_store(vm, 0, l51, 4u32, l50)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l27, l51, host)?;
    s_i64_1 = ops::i64_load(vm, 0, l48, 8u32)?;
    let __t5 = s_i32_0;
    let __t6 = s_i64_1;
    return dispatch.tail_step_p_i32_i64_ret_i32(c_map, 12usize, __t5, __t6);
    }

    #[inline(never)]
    pub fn f_427c74cb6d2d(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_427c74cb6d2d_step(vm, dispatch, g_map, c_map, p0, p1, p2, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_1ce524fa72e5(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = 0i64;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i64 = 0i64;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l2 = l1;
    l3 = 1i32;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(l3) != 0 {
                break 'blk_1;
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, l2, host)?;
            l4 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l4, 0u32)?;
            'blk_3: {
                if ops::i32_eq(s_i32_0, 1i32) != 0 {
                    l2 = ops::i64_add(l2, 1i64);
                    l3 = 0i32;
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l4, 0u32)?;
                    'blk_4: {
                        if ops::i32_eq(s_i32_0, 0i32) != 0 {
                            l3 = 0i32;
                        } else {
                            l2 = ops::i64_add(l2, 1i64);
                        }
                    }
                }
            }
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l5 = l2;
    return Ok(l5);
    }

    #[inline(never)]
    pub fn f_306903799b5e_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = p2;
    let mut l3: i64 = 0i64;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i64 = 0i64;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l3 = l1;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, 4i64, host)?;
    l4 = s_i32_0;
    l5 = 1i32;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(l5) != 0 {
                break 'blk_1;
            }
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 2usize, l0, l3, host)?;
            l6 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, l6, host)?;
            l7 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l7, 0u32)?;
            'blk_3: {
                if ops::i32_eq(s_i32_0, 4i32) != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l7, 12u32)?;
                    l8 = s_i32_0;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 20i32, host)?;
                    l9 = s_i32_1;
                    ops::i32_store(vm, 0, l9, 0u32, ops::i32_add(l9, 16i32))?;
                    ops::i32_store(vm, 0, l9, 4u32, 4i32)?;
                    ops::i32_store(vm, 0, l9, 8u32, 4i32)?;
                    ops::i32_store(vm, 0, l9, 12u32, 1i32)?;
                    ops::i32_store8(vm, 0, l9, 16u32, 116i32)?;
                    ops::i32_store8(vm, 0, l9, 17u32, 101i32)?;
                    ops::i32_store8(vm, 0, l9, 18u32, 115i32)?;
                    ops::i32_store8(vm, 0, l9, 19u32, 116i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l8, l9, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            l10 = s_i32_0;
            'blk_4: {
                if ops::i32_eqz(l10) != 0 {
                    l5 = 0i32;
                } else {
                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 6usize, l0, ops::i64_add(l6, 1i64), host)?;
                    l11 = s_i64_0;
                    l12 = 1i32;
                    'blk_5: {
                        'blk_6: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_eqz(l12) != 0 {
                                break 'blk_5;
                            }
                            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 2usize, l0, l11, host)?;
                            l11 = s_i64_0;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, l11, host)?;
                            l13 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l13, 0u32)?;
                            'blk_7: {
                                if ops::i32_eq(s_i32_0, 4i32) != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l13, 12u32)?;
                                    l14 = s_i32_0;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 18i32, host)?;
                                    l15 = s_i32_1;
                                    ops::i32_store(vm, 0, l15, 0u32, ops::i32_add(l15, 16i32))?;
                                    ops::i32_store(vm, 0, l15, 4u32, 2i32)?;
                                    ops::i32_store(vm, 0, l15, 8u32, 2i32)?;
                                    ops::i32_store(vm, 0, l15, 12u32, 1i32)?;
                                    ops::i32_store8(vm, 0, l15, 16u32, 105i32)?;
                                    ops::i32_store8(vm, 0, l15, 17u32, 110i32)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l14, l15, host)?;
                                } else {
                                    s_i32_0 = 0i32;
                                }
                            }
                            l16 = s_i32_0;
                            'blk_8: {
                                if ops::i32_eqz(l16) != 0 {
                                    l12 = 0i32;
                                } else {
                                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 7usize, l0, l11, l2, host)?;
                                    l17 = s_i32_0;
                                    s_i32_0 = ops::i32_load(vm, 0, l17, 0u32)?;
                                    'blk_9: {
                                        if ops::i32_eq(s_i32_0, 1i32) != 0 {
                                            s_i32_0 = ops::i32_load(vm, 0, l17, 8u32)?;
                                            l18 = s_i32_0;
                                            l19 = 1i32;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                                            l20 = s_i32_0;
                                            ops::i32_store(vm, 0, l20, 0u32, ops::i32_add(l20, 16i32))?;
                                            ops::i32_store(vm, 0, l20, 4u32, 0i32)?;
                                            ops::i32_store(vm, 0, l20, 8u32, 0i32)?;
                                            ops::i32_store(vm, 0, l20, 12u32, 1i32)?;
                                            l21 = l20;
                                            l22 = 0i64;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                                            l23 = s_i32_0;
                                            ops::i32_store(vm, 0, l23, 0u32, l21)?;
                                            ops::i64_store(vm, 0, l23, 8u32, l22)?;
                                            l24 = l23;
                                            l25 = l18;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
                                            l26 = s_i32_0;
                                            ops::i32_store(vm, 0, l26, 0u32, l19)?;
                                            ops::i32_store(vm, 0, l26, 4u32, l24)?;
                                            ops::i32_store(vm, 0, l26, 8u32, l25)?;
                                            l27 = l26;
                                            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l27));
                                        } else {
                                            s_i32_0 = ops::i32_load(vm, 0, l17, 4u32)?;
                                            l28 = s_i32_0;
                                            s_i32_0 = l28;
                                        }
                                    }
                                    l29 = s_i32_0;
                                    s_i32_1 = ops::i32_load(vm, 0, l29, 0u32)?;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l4, s_i32_1, host)?;
                                    s_i64_0 = ops::i64_load(vm, 0, l29, 8u32)?;
                                    l11 = s_i64_0;
                                }
                            }
                            continue 'blk_6;
                            break 'blk_6;
                        }
                    }
                    l3 = l11;
                }
            }
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l4, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, s_i32_0, host)?;
    let __t0 = s_i32_0;
    let __t1 = l3;
    return dispatch.tail_step_p_i32_i64_ret_i32(c_map, 11usize, __t0, __t1);
    }

    #[inline(never)]
    pub fn f_306903799b5e(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_306903799b5e_step(vm, dispatch, g_map, c_map, p0, p1, p2, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_a88efacf98ae_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = p2;
    let mut l3: i64 = 0i64;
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
    let mut l32: i32 = 0i32;
    let mut l33: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, ops::i64_add(l1, 1i64), host)?;
    l3 = s_i64_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, 4i64, host)?;
    l4 = s_i32_0;
    l5 = 0i32;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i32_eqz(l5)) != 0 {
                break 'blk_1;
            }
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, l3, host)?;
            l3 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, l3, host)?;
            l6 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l6, 0u32)?;
            'blk_3: {
                if ops::i32_eq(s_i32_0, 0i32) != 0 {
                    l7 = 15i32;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 4i32, host)?;
                    l8 = s_i32_2;
                    ops::i32_store(vm, 0, l8, 0u32, l7)?;
                    let __t0 = l0;
                    let __t1 = l3;
                    let __t2 = l8;
                    return dispatch.tail_step_p_i32_i64_i32_ret_i32(c_map, 5usize, __t0, __t1, __t2);
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l6, 0u32)?;
                    'blk_4: {
                        if ops::i32_eq(s_i32_0, 23i32) != 0 {
                            l5 = 1i32;
                            l3 = ops::i64_add(l3, 1i64);
                        } else {
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 6usize, l0, l3, l2, host)?;
                            l9 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l9, 0u32)?;
                            'blk_5: {
                                if ops::i32_eq(s_i32_0, 1i32) != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l9, 8u32)?;
                                    l10 = s_i32_0;
                                    l11 = 1i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                                    l12 = s_i32_0;
                                    ops::i32_store(vm, 0, l12, 0u32, ops::i32_add(l12, 16i32))?;
                                    ops::i32_store(vm, 0, l12, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l12, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l12, 12u32, 1i32)?;
                                    l13 = l12;
                                    l14 = 0i64;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                                    l15 = s_i32_0;
                                    ops::i32_store(vm, 0, l15, 0u32, l13)?;
                                    ops::i64_store(vm, 0, l15, 8u32, l14)?;
                                    l16 = l15;
                                    l17 = l10;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
                                    l18 = s_i32_0;
                                    ops::i32_store(vm, 0, l18, 0u32, l11)?;
                                    ops::i32_store(vm, 0, l18, 4u32, l16)?;
                                    ops::i32_store(vm, 0, l18, 8u32, l17)?;
                                    l19 = l18;
                                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l19));
                                } else {
                                    s_i32_0 = ops::i32_load(vm, 0, l9, 4u32)?;
                                    l20 = s_i32_0;
                                    s_i32_0 = l20;
                                }
                            }
                            l21 = s_i32_0;
                            s_i64_1 = ops::i64_load(vm, 0, l21, 8u32)?;
                            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, s_i64_1, host)?;
                            l22 = s_i64_0;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, l22, host)?;
                            l23 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l23, 0u32)?;
                            'blk_6: {
                                if ops::i32_eq(s_i32_0, 5i32) != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l23, 16u32)?;
                                    l24 = s_i32_0;
                                    s_i32_0 = l24;
                                } else {
                                    s_i32_0 = ops::i32_load(vm, 0, l23, 0u32)?;
                                    'blk_7: {
                                        if ops::i32_eq(s_i32_0, 6i32) != 0 {
                                            s_i32_0 = ops::i32_load(vm, 0, l23, 20u32)?;
                                            l25 = s_i32_0;
                                            s_i32_0 = l25;
                                        } else {
                                            s_i32_0 = ops::i32_load(vm, 0, l23, 0u32)?;
                                            'blk_8: {
                                                if ops::i32_eq(s_i32_0, 7i32) != 0 {
                                                    s_i32_0 = ops::i32_load(vm, 0, l23, 24u32)?;
                                                    l26 = s_i32_0;
                                                    s_i32_0 = l26;
                                                } else {
                                                    s_i32_0 = ops::i32_load(vm, 0, l23, 0u32)?;
                                                    'blk_9: {
                                                        if ops::i32_eq(s_i32_0, 8i32) != 0 {
                                                            s_i32_0 = ops::i32_load(vm, 0, l23, 28u32)?;
                                                            l27 = s_i32_0;
                                                            s_i32_0 = l27;
                                                        } else {
                                                            s_i32_0 = ops::i32_load(vm, 0, l23, 0u32)?;
                                                            'blk_10: {
                                                                if ops::i32_eq(s_i32_0, 9i32) != 0 {
                                                                    s_i32_0 = ops::i32_load(vm, 0, l23, 32u32)?;
                                                                    l28 = s_i32_0;
                                                                    s_i32_0 = l28;
                                                                } else {
                                                                    s_i32_0 = ops::i32_load(vm, 0, l23, 0u32)?;
                                                                    'blk_11: {
                                                                        if ops::i32_eq(s_i32_0, 4i32) != 0 {
                                                                            s_i32_0 = ops::i32_load(vm, 0, l23, 12u32)?;
                                                                            l29 = s_i32_0;
                                                                            s_i32_0 = l29;
                                                                        } else {
                                                                            l30 = 12i32;
                                                                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 4i32, host)?;
                                                                            l31 = s_i32_2;
                                                                            ops::i32_store(vm, 0, l31, 0u32, l30)?;
                                                                            let __t3 = l0;
                                                                            let __t4 = l22;
                                                                            let __t5 = l31;
                                                                            return dispatch.tail_step_p_i32_i64_i32_ret_i32(c_map, 5usize, __t3, __t4, __t5);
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
                            l32 = s_i32_0;
                            s_i32_1 = ops::i32_load(vm, 0, l21, 0u32)?;
                            s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_1, l32, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l4, s_i32_1, host)?;
                            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 9usize, l0, ops::i64_add(l22, 1i64), host)?;
                            l3 = s_i64_0;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, l3, host)?;
                            l33 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l33, 0u32)?;
                            'blk_12: {
                                if ops::i32_eq(s_i32_0, 29i32) != 0 {
                                    l3 = ops::i64_add(l3, 1i64);
                                } else {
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
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l4, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, s_i32_0, host)?;
    let __t6 = s_i32_0;
    let __t7 = l3;
    return dispatch.tail_step_p_i32_i64_ret_i32(c_map, 12usize, __t6, __t7);
    }

    #[inline(never)]
    pub fn f_a88efacf98ae(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_a88efacf98ae_step(vm, dispatch, g_map, c_map, p0, p1, p2, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_cbfc47807c8e_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, p3: i32, p4: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = p3;
    let mut l4: i32 = p4;
    let mut l5: i64 = 0i64;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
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
    let mut l21: i32 = 0i32;
    let mut l22: i32 = 0i32;
    let mut l23: i32 = 0i32;
    let mut l24: i32 = 0i32;
    let mut l25: i32 = 0i32;
    let mut l26: i32 = 0i32;
    let mut l27: i32 = 0i32;
    let mut l28: i64 = 0i64;
    let mut l29: i32 = 0i32;
    let mut l30: i32 = 0i32;
    let mut l31: i32 = 0i32;
    let mut l32: i32 = 0i32;
    let mut l33: i32 = 0i32;
    let mut l34: i32 = 0i32;
    let mut l35: i32 = 0i32;
    let mut l36: i32 = 0i32;
    let mut l37: i64 = 0i64;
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
    let mut l50: i64 = 0i64;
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
    let mut l62: i32 = 0i32;
    let mut l63: i32 = 0i32;
    let mut l64: i32 = 0i32;
    let mut l65: i32 = 0i32;
    let mut l66: i64 = 0i64;
    let mut l67: i32 = 0i32;
    let mut l68: i32 = 0i32;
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
    let mut l79: i64 = 0i64;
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
    let mut l90: i32 = 0i32;
    let mut l91: i32 = 0i32;
    let mut l92: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i64_2: i64 = 0i64;
    let mut s_i32_4: i32 = 0i32;
    let mut s_i32_6: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, ops::i64_add(l1, 1i64), host)?;
    l5 = s_i64_0;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l5, host)?;
    l6 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l6, 0u32)?;
    'blk_1: {
        if ops::i32_eq(s_i32_0, 4i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l6, 12u32)?;
            l7 = s_i32_0;
            s_i32_0 = l7;
        } else {
            l8 = 12i32;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 4i32, host)?;
            l9 = s_i32_2;
            ops::i32_store(vm, 0, l9, 0u32, l8)?;
            let __t0 = l0;
            let __t1 = l5;
            let __t2 = l9;
            return dispatch.tail_step_p_i32_i64_i32_ret_i32(c_map, 4usize, __t0, __t1, __t2);
        }
    }
    l10 = s_i32_0;
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, ops::i64_add(l5, 1i64), host)?;
    l11 = s_i64_0;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l11, host)?;
    l12 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l12, 0u32)?;
    'blk_2: {
        if ops::i32_eq(s_i32_0, 22i32) != 0 {
        } else {
            l13 = 11i32;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 4i32, host)?;
            l14 = s_i32_2;
            ops::i32_store(vm, 0, l14, 0u32, l13)?;
            let __t3 = l0;
            let __t4 = l11;
            let __t5 = l14;
            return dispatch.tail_step_p_i32_i64_i32_ret_i32(c_map, 4usize, __t3, __t4, __t5);
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 5usize, l0, l11, l4, host)?;
    l15 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l15, 0u32)?;
    'blk_3: {
        if ops::i32_eq(s_i32_0, 1i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l15, 8u32)?;
            l16 = s_i32_0;
            l17 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l18 = s_i32_0;
            ops::i32_store(vm, 0, l18, 0u32, ops::i32_add(l18, 16i32))?;
            ops::i32_store(vm, 0, l18, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l18, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l18, 12u32, 1i32)?;
            l19 = l18;
            l20 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l21 = s_i32_0;
            ops::i32_store(vm, 0, l21, 0u32, l19)?;
            ops::i64_store(vm, 0, l21, 8u32, l20)?;
            l22 = l21;
            l23 = l16;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l24 = s_i32_0;
            ops::i32_store(vm, 0, l24, 0u32, l17)?;
            ops::i32_store(vm, 0, l24, 4u32, l22)?;
            ops::i32_store(vm, 0, l24, 8u32, l23)?;
            l25 = l24;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l25));
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l15, 4u32)?;
            l26 = s_i32_0;
            s_i32_0 = l26;
        }
    }
    l27 = s_i32_0;
    s_i64_1 = ops::i64_load(vm, 0, l27, 8u32)?;
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, s_i64_1, host)?;
    l28 = s_i64_0;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, s_i32_0, host)?;
    l29 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l28, host)?;
    l30 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l30, 0u32)?;
    'blk_4: {
        if ops::i32_eq(s_i32_0, 34i32) != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l30, 0u32)?;
            'blk_5: {
                if ops::i32_eq(s_i32_0, 35i32) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = 0i32;
                }
            }
        }
    }
    l31 = s_i32_0;
    'blk_6: {
        if l31 != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 7usize, l0, ops::i64_add(l28, 1i64), l4, host)?;
            l32 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l32, 0u32)?;
            'blk_7: {
                if ops::i32_eq(s_i32_0, 1i32) != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l32, 8u32)?;
                    l33 = s_i32_0;
                    l34 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l35 = s_i32_0;
                    ops::i32_store(vm, 0, l35, 0u32, ops::i32_add(l35, 16i32))?;
                    ops::i32_store(vm, 0, l35, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l35, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l35, 12u32, 1i32)?;
                    l36 = l35;
                    l37 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l38 = s_i32_0;
                    ops::i32_store(vm, 0, l38, 0u32, l36)?;
                    ops::i64_store(vm, 0, l38, 8u32, l37)?;
                    l39 = l38;
                    l40 = l33;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                    l41 = s_i32_0;
                    ops::i32_store(vm, 0, l41, 0u32, l34)?;
                    ops::i32_store(vm, 0, l41, 4u32, l39)?;
                    ops::i32_store(vm, 0, l41, 8u32, l40)?;
                    l42 = l41;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l42));
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l32, 4u32)?;
                    l43 = s_i32_0;
                    s_i32_0 = l43;
                }
            }
            l44 = s_i32_0;
            s_i64_1 = ops::i64_load(vm, 0, l44, 8u32)?;
            s_i32_2 = ops::i32_load(vm, 0, l44, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_i32_ret_i32(vm, c_map, 8usize, l0, s_i64_1, s_i32_2, l4, host)?;
            l45 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l45, 0u32)?;
            'blk_8: {
                if ops::i32_eq(s_i32_0, 1i32) != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l45, 8u32)?;
                    l46 = s_i32_0;
                    l47 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l48 = s_i32_0;
                    ops::i32_store(vm, 0, l48, 0u32, ops::i32_add(l48, 16i32))?;
                    ops::i32_store(vm, 0, l48, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l48, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l48, 12u32, 1i32)?;
                    l49 = l48;
                    l50 = 0i64;
                    vm.deduct_1(host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l51 = s_i32_0;
                    ops::i32_store(vm, 0, l51, 0u32, l49)?;
                    ops::i64_store(vm, 0, l51, 8u32, l50)?;
                    l52 = l51;
                    l53 = l46;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                    l54 = s_i32_0;
                    ops::i32_store(vm, 0, l54, 0u32, l47)?;
                    ops::i32_store(vm, 0, l54, 4u32, l52)?;
                    ops::i32_store(vm, 0, l54, 8u32, l53)?;
                    l55 = l54;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l55));
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l45, 4u32)?;
                    l56 = s_i32_0;
                    s_i32_0 = l56;
                }
            }
            l57 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l57, 0u32)?;
            l29 = s_i32_0;
            s_i64_1 = ops::i64_load(vm, 0, l57, 8u32)?;
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, s_i64_1, host)?;
            l28 = s_i64_0;
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l28, host)?;
    l58 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l58, 0u32)?;
    'blk_9: {
        if ops::i32_eq(s_i32_0, 26i32) != 0 {
        } else {
            l59 = 11i32;
            vm.deduct_1(host)?;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 4i32, host)?;
            l60 = s_i32_2;
            ops::i32_store(vm, 0, l60, 0u32, l59)?;
            let __t6 = l0;
            let __t7 = l28;
            let __t8 = l60;
            return dispatch.tail_step_p_i32_i64_i32_ret_i32(c_map, 4usize, __t6, __t7, __t8);
        }
    }
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 9usize, l0, ops::i64_add(l28, 1i64), l4, host)?;
    l61 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l61, 0u32)?;
    'blk_10: {
        if ops::i32_eq(s_i32_0, 1i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l61, 8u32)?;
            l62 = s_i32_0;
            l63 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l64 = s_i32_0;
            ops::i32_store(vm, 0, l64, 0u32, ops::i32_add(l64, 16i32))?;
            ops::i32_store(vm, 0, l64, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l64, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l64, 12u32, 1i32)?;
            l65 = l64;
            l66 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l67 = s_i32_0;
            ops::i32_store(vm, 0, l67, 0u32, l65)?;
            ops::i64_store(vm, 0, l67, 8u32, l66)?;
            l68 = l67;
            l69 = l62;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l70 = s_i32_0;
            ops::i32_store(vm, 0, l70, 0u32, l63)?;
            ops::i32_store(vm, 0, l70, 4u32, l68)?;
            ops::i32_store(vm, 0, l70, 8u32, l69)?;
            l71 = l70;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l71));
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l61, 4u32)?;
            l72 = s_i32_0;
            s_i32_0 = l72;
        }
    }
    l73 = s_i32_0;
    s_i64_1 = ops::i64_load(vm, 0, l73, 8u32)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_i32_ret_i32(vm, c_map, 10usize, l0, s_i64_1, 1i32, l4, host)?;
    l74 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l74, 0u32)?;
    'blk_11: {
        if ops::i32_eq(s_i32_0, 1i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l74, 8u32)?;
            l75 = s_i32_0;
            l76 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l77 = s_i32_0;
            ops::i32_store(vm, 0, l77, 0u32, ops::i32_add(l77, 16i32))?;
            ops::i32_store(vm, 0, l77, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l77, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l77, 12u32, 1i32)?;
            l78 = l77;
            l79 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l80 = s_i32_0;
            ops::i32_store(vm, 0, l80, 0u32, l78)?;
            ops::i64_store(vm, 0, l80, 8u32, l79)?;
            l81 = l80;
            l82 = l75;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l83 = s_i32_0;
            ops::i32_store(vm, 0, l83, 0u32, l76)?;
            ops::i32_store(vm, 0, l83, 4u32, l81)?;
            ops::i32_store(vm, 0, l83, 8u32, l82)?;
            l84 = l83;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l84));
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l74, 4u32)?;
            l85 = s_i32_0;
            s_i32_0 = l85;
        }
    }
    l86 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l73, 0u32)?;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
    'blk_12: {
        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l87 = s_i32_0;
            ops::i32_store(vm, 0, l87, 0u32, ops::i32_add(l87, 16i32))?;
            ops::i32_store(vm, 0, l87, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l87, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l87, 12u32, 1i32)?;
            s_i32_0 = l87;
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l73, 0u32)?;
            l88 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 20i32, host)?;
            l89 = s_i32_0;
            ops::i32_store(vm, 0, l89, 0u32, ops::i32_add(l89, 16i32))?;
            ops::i32_store(vm, 0, l89, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l89, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l89, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l89, 16u32, l88)?;
            s_i32_0 = l89;
        }
    }
    l90 = s_i32_0;
    s_i32_4 = ops::i32_load(vm, 0, l27, 0u32)?;
    l91 = s_i32_4;
    s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 20i32, host)?;
    l92 = s_i32_4;
    ops::i32_store(vm, 0, l92, 0u32, ops::i32_add(l92, 16i32))?;
    ops::i32_store(vm, 0, l92, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l92, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l92, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l92, 16u32, l91)?;
    s_i32_6 = ops::i32_load(vm, 0, l86, 0u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 11usize, l2, l3, l29, l10, l92, l90, s_i32_6, host)?;
    s_i64_2 = ops::i64_load(vm, 0, l86, 8u32)?;
    s_i64_1 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 12usize, l0, s_i64_2, host)?;
    let __t9 = s_i32_0;
    let __t10 = s_i64_1;
    return dispatch.tail_step_p_i32_i64_ret_i32(c_map, 13usize, __t9, __t10);
    }

    #[inline(never)]
    pub fn f_cbfc47807c8e(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, p3: i32, p4: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_cbfc47807c8e_step(vm, dispatch, g_map, c_map, p0, p1, p2, p3, p4, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_12ca234374fc_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, p3: i32, p4: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = p3;
    let mut l4: i32 = p4;
    let mut l5: i64 = 0i64;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut l10: i32 = 0i32;
    let mut l11: i32 = 0i32;
    let mut l12: i32 = 0i32;
    let mut l13: i32 = 0i32;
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
    let mut l31: i64 = 0i64;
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
    let mut l48: i64 = 0i64;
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
    let mut l62: i32 = 0i32;
    let mut l63: i32 = 0i32;
    let mut l64: i64 = 0i64;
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
    let mut l76: i32 = 0i32;
    let mut l77: i32 = 0i32;
    let mut l78: i64 = 0i64;
    let mut l79: i32 = 0i32;
    let mut l80: i32 = 0i32;
    let mut l81: i32 = 0i32;
    let mut l82: i32 = 0i32;
    let mut l83: i32 = 0i32;
    let mut l84: i32 = 0i32;
    let mut l85: i32 = 0i32;
    let mut l86: i64 = 0i64;
    let mut l87: i32 = 0i32;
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
    let mut l102: i64 = 0i64;
    let mut l103: i32 = 0i32;
    let mut l104: i32 = 0i32;
    let mut l105: i32 = 0i32;
    let mut l106: i32 = 0i32;
    let mut l107: i32 = 0i32;
    let mut l108: i32 = 0i32;
    let mut l109: i64 = 0i64;
    let mut l110: i32 = 0i32;
    let mut l111: i32 = 0i32;
    let mut l112: i32 = 0i32;
    let mut l113: i32 = 0i32;
    let mut l114: i32 = 0i32;
    let mut l115: i32 = 0i32;
    let mut l116: i32 = 0i32;
    let mut l117: i32 = 0i32;
    let mut l118: i32 = 0i32;
    let mut l119: i64 = 0i64;
    let mut l120: i32 = 0i32;
    let mut l121: i32 = 0i32;
    let mut l122: i32 = 0i32;
    let mut l123: i32 = 0i32;
    let mut l124: i32 = 0i32;
    let mut l125: i32 = 0i32;
    let mut l126: i32 = 0i32;
    let mut l127: i32 = 0i32;
    let mut l128: i32 = 0i32;
    let mut l129: i32 = 0i32;
    let mut l130: i32 = 0i32;
    let mut l131: i32 = 0i32;
    let mut l132: i32 = 0i32;
    let mut l133: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_5: i32 = 0i32;
    let mut s_i32_6: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l5 = ops::i64_add(l1, 1i64);
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, l5, host)?;
    l6 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l6, 0u32)?;
    'blk_1: {
        if ops::i32_eq(s_i32_0, 37i32) != 0 {
        } else {
            l7 = 11i32;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
            l8 = s_i32_2;
            ops::i32_store(vm, 0, l8, 0u32, l7)?;
            let __t0 = l0;
            let __t1 = l5;
            let __t2 = l8;
            return dispatch.tail_step_p_i32_i64_i32_ret_i32(c_map, 3usize, __t0, __t1, __t2);
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l0, ops::i64_add(l5, 1i64), l4, host)?;
    l9 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l9, 0u32)?;
    'blk_2: {
        if ops::i32_eq(s_i32_0, 1i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l9, 8u32)?;
            l10 = s_i32_0;
            l11 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l12 = s_i32_0;
            ops::i32_store(vm, 0, l12, 0u32, ops::i32_add(l12, 16i32))?;
            ops::i32_store(vm, 0, l12, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l12, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l12, 12u32, 1i32)?;
            l13 = l12;
            l14 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l15 = s_i32_0;
            ops::i32_store(vm, 0, l15, 0u32, l13)?;
            ops::i64_store(vm, 0, l15, 8u32, l14)?;
            l16 = l15;
            l17 = l10;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l18 = s_i32_0;
            ops::i32_store(vm, 0, l18, 0u32, l11)?;
            ops::i32_store(vm, 0, l18, 4u32, l16)?;
            ops::i32_store(vm, 0, l18, 8u32, l17)?;
            l19 = l18;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l19));
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l9, 4u32)?;
            l20 = s_i32_0;
            s_i32_0 = l20;
        }
    }
    l21 = s_i32_0;
    s_i64_0 = ops::i64_load(vm, 0, l21, 8u32)?;
    l22 = s_i64_0;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, l22, host)?;
    l23 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l23, 0u32)?;
    'blk_3: {
        if ops::i32_eq(s_i32_0, 37i32) != 0 {
        } else {
            l24 = 11i32;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
            l25 = s_i32_2;
            ops::i32_store(vm, 0, l25, 0u32, l24)?;
            let __t3 = l0;
            let __t4 = l22;
            let __t5 = l25;
            return dispatch.tail_step_p_i32_i64_i32_ret_i32(c_map, 3usize, __t3, __t4, __t5);
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, ops::i64_add(l22, 1i64), host)?;
    l26 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l26, 0u32)?;
    'blk_4: {
        if ops::i32_eq(s_i32_0, 4i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l26, 12u32)?;
            l27 = s_i32_0;
            s_i32_0 = l27;
        } else {
            l28 = 12i32;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
            l29 = s_i32_2;
            ops::i32_store(vm, 0, l29, 0u32, l28)?;
            let __t6 = l0;
            let __t7 = ops::i64_add(l22, 1i64);
            let __t8 = l29;
            return dispatch.tail_step_p_i32_i64_i32_ret_i32(c_map, 3usize, __t6, __t7, __t8);
        }
    }
    l30 = s_i32_0;
    l31 = ops::i64_add(l22, 2i64);
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 5usize, 4i64, host)?;
    l32 = s_i32_0;
    l33 = 1i32;
    'blk_5: {
        'blk_6: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(l33) != 0 {
                break 'blk_5;
            }
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 6usize, l0, l31, host)?;
            l31 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, l31, host)?;
            l34 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l34, 0u32)?;
            'blk_7: {
                if ops::i32_eq(s_i32_0, 1i32) != 0 {
                    l33 = 0i32;
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l34, 0u32)?;
                    'blk_8: {
                        if ops::i32_eq(s_i32_0, 36i32) != 0 {
                            l33 = 0i32;
                        } else {
                            s_i32_0 = ops::i32_load(vm, 0, l34, 0u32)?;
                            'blk_9: {
                                if ops::i32_eq(s_i32_0, 41i32) != 0 {
                                    l33 = 0i32;
                                } else {
                                    s_i32_0 = ops::i32_load(vm, 0, l34, 0u32)?;
                                    'blk_10: {
                                        if ops::i32_eq(s_i32_0, 0i32) != 0 {
                                            l33 = 0i32;
                                        } else {
                                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l0, l31, l4, host)?;
                                            l35 = s_i32_0;
                                            s_i32_0 = ops::i32_load(vm, 0, l35, 0u32)?;
                                            'blk_11: {
                                                if ops::i32_eq(s_i32_0, 1i32) != 0 {
                                                    s_i32_0 = ops::i32_load(vm, 0, l35, 8u32)?;
                                                    l36 = s_i32_0;
                                                    l37 = 1i32;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                    l38 = s_i32_0;
                                                    ops::i32_store(vm, 0, l38, 0u32, ops::i32_add(l38, 16i32))?;
                                                    ops::i32_store(vm, 0, l38, 4u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l38, 8u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l38, 12u32, 1i32)?;
                                                    l39 = l38;
                                                    l40 = 0i64;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                    l41 = s_i32_0;
                                                    ops::i32_store(vm, 0, l41, 0u32, l39)?;
                                                    ops::i64_store(vm, 0, l41, 8u32, l40)?;
                                                    l42 = l41;
                                                    l43 = l36;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                                                    l44 = s_i32_0;
                                                    ops::i32_store(vm, 0, l44, 0u32, l37)?;
                                                    ops::i32_store(vm, 0, l44, 4u32, l42)?;
                                                    ops::i32_store(vm, 0, l44, 8u32, l43)?;
                                                    l45 = l44;
                                                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l45));
                                                } else {
                                                    s_i32_0 = ops::i32_load(vm, 0, l35, 4u32)?;
                                                    l46 = s_i32_0;
                                                    s_i32_0 = l46;
                                                }
                                            }
                                            l47 = s_i32_0;
                                            s_i64_0 = ops::i64_load(vm, 0, l47, 8u32)?;
                                            l48 = s_i64_0;
                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, l48, host)?;
                                            l49 = s_i32_0;
                                            s_i32_0 = ops::i32_load(vm, 0, l49, 0u32)?;
                                            'blk_12: {
                                                if ops::i32_eq(s_i32_0, 37i32) != 0 {
                                                } else {
                                                    l50 = 11i32;
                                                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                                    l51 = s_i32_2;
                                                    ops::i32_store(vm, 0, l51, 0u32, l50)?;
                                                    let __t9 = l0;
                                                    let __t10 = l48;
                                                    let __t11 = l51;
                                                    return dispatch.tail_step_p_i32_i64_i32_ret_i32(c_map, 3usize, __t9, __t10, __t11);
                                                }
                                            }
                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, ops::i64_add(l48, 1i64), host)?;
                                            l52 = s_i32_0;
                                            s_i32_0 = ops::i32_load(vm, 0, l52, 0u32)?;
                                            'blk_13: {
                                                if ops::i32_eq(s_i32_0, 4i32) != 0 {
                                                    s_i32_0 = ops::i32_load(vm, 0, l52, 12u32)?;
                                                    l53 = s_i32_0;
                                                    s_i32_0 = l53;
                                                } else {
                                                    l54 = 12i32;
                                                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                                    l55 = s_i32_2;
                                                    ops::i32_store(vm, 0, l55, 0u32, l54)?;
                                                    let __t12 = l0;
                                                    let __t13 = ops::i64_add(l48, 1i64);
                                                    let __t14 = l55;
                                                    return dispatch.tail_step_p_i32_i64_i32_ret_i32(c_map, 3usize, __t12, __t13, __t14);
                                                }
                                            }
                                            l56 = s_i32_0;
                                            s_i32_1 = ops::i32_load(vm, 0, l47, 0u32)?;
                                            s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_1, l56, host)?;
                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l32, s_i32_1, host)?;
                                            l31 = ops::i64_add(l48, 2i64);
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            continue 'blk_6;
            break 'blk_6;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l32, host)?;
    l57 = s_i32_0;
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 10usize, l0, l31, host)?;
    l31 = s_i64_0;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, l31, host)?;
    l58 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l58, 0u32)?;
    'blk_14: {
        if ops::i32_eq(s_i32_0, 36i32) != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 11usize, l0, ops::i64_add(l31, 1i64), l4, host)?;
            l59 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l59, 0u32)?;
            'blk_15: {
                if ops::i32_eq(s_i32_0, 1i32) != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l59, 8u32)?;
                    l60 = s_i32_0;
                    l61 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l62 = s_i32_0;
                    ops::i32_store(vm, 0, l62, 0u32, ops::i32_add(l62, 16i32))?;
                    ops::i32_store(vm, 0, l62, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l62, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l62, 12u32, 1i32)?;
                    l63 = l62;
                    l64 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l65 = s_i32_0;
                    ops::i32_store(vm, 0, l65, 0u32, l63)?;
                    ops::i64_store(vm, 0, l65, 8u32, l64)?;
                    l66 = l65;
                    l67 = l60;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                    l68 = s_i32_0;
                    ops::i32_store(vm, 0, l68, 0u32, l61)?;
                    ops::i32_store(vm, 0, l68, 4u32, l66)?;
                    ops::i32_store(vm, 0, l68, 8u32, l67)?;
                    l69 = l68;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l69));
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l59, 4u32)?;
                    l70 = s_i32_0;
                    s_i32_0 = l70;
                }
            }
            l71 = s_i32_0;
            s_i32_2 = ops::i32_load(vm, 0, l21, 0u32)?;
            s_i32_5 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l72 = s_i32_5;
            ops::i32_store(vm, 0, l72, 0u32, ops::i32_add(l72, 16i32))?;
            ops::i32_store(vm, 0, l72, 4u32, 0i32)?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l72, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l72, 12u32, 1i32)?;
            s_i32_6 = ops::i32_load(vm, 0, l71, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 12usize, l2, l3, s_i32_2, l30, l57, l72, s_i32_6, host)?;
            s_i64_1 = ops::i64_load(vm, 0, l71, 8u32)?;
            let __t15 = s_i32_0;
            let __t16 = s_i64_1;
            return dispatch.tail_step_p_i32_i64_ret_i32(c_map, 13usize, __t15, __t16);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 14usize, l0, l31, l4, host)?;
    l73 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l73, 0u32)?;
    'blk_16: {
        if ops::i32_eq(s_i32_0, 1i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l73, 8u32)?;
            l74 = s_i32_0;
            l75 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l76 = s_i32_0;
            ops::i32_store(vm, 0, l76, 0u32, ops::i32_add(l76, 16i32))?;
            ops::i32_store(vm, 0, l76, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l76, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l76, 12u32, 1i32)?;
            l77 = l76;
            l78 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l79 = s_i32_0;
            ops::i32_store(vm, 0, l79, 0u32, l77)?;
            ops::i64_store(vm, 0, l79, 8u32, l78)?;
            l80 = l79;
            l81 = l74;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l82 = s_i32_0;
            ops::i32_store(vm, 0, l82, 0u32, l75)?;
            ops::i32_store(vm, 0, l82, 4u32, l80)?;
            ops::i32_store(vm, 0, l82, 8u32, l81)?;
            l83 = l82;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l83));
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l73, 4u32)?;
            l84 = s_i32_0;
            s_i32_0 = l84;
        }
    }
    l85 = s_i32_0;
    s_i64_0 = ops::i64_load(vm, 0, l85, 8u32)?;
    l86 = s_i64_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 5usize, 8i64, host)?;
    l87 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 11usize, l0, l86, l4, host)?;
    l88 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l88, 0u32)?;
    'blk_17: {
        if ops::i32_eq(s_i32_0, 1i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l88, 8u32)?;
            l89 = s_i32_0;
            vm.deduct_1(host)?;
            l90 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l91 = s_i32_0;
            ops::i32_store(vm, 0, l91, 0u32, ops::i32_add(l91, 16i32))?;
            ops::i32_store(vm, 0, l91, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l91, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l91, 12u32, 1i32)?;
            l92 = l91;
            l93 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l94 = s_i32_0;
            ops::i32_store(vm, 0, l94, 0u32, l92)?;
            ops::i64_store(vm, 0, l94, 8u32, l93)?;
            l95 = l94;
            l96 = l89;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l97 = s_i32_0;
            ops::i32_store(vm, 0, l97, 0u32, l90)?;
            ops::i32_store(vm, 0, l97, 4u32, l95)?;
            ops::i32_store(vm, 0, l97, 8u32, l96)?;
            l98 = l97;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l98));
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l88, 4u32)?;
            l99 = s_i32_0;
            s_i32_0 = l99;
        }
    }
    vm.deduct_1(host)?;
    l100 = s_i32_0;
    s_i32_1 = ops::i32_load(vm, 0, l100, 0u32)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l87, s_i32_1, host)?;
    s_i64_0 = ops::i64_load(vm, 0, l100, 8u32)?;
    l86 = s_i64_0;
    l101 = 1i32;
    'blk_18: {
        'blk_19: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(l101) != 0 {
                break 'blk_18;
            }
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 10usize, l0, l86, host)?;
            l102 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l0, l102, host)?;
            l103 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l103, 0u32)?;
            'blk_20: {
                if ops::i32_eq(s_i32_0, 0i32) != 0 {
                    l101 = 0i32;
                } else {
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 15usize, l0, l102, host)?;
                    'blk_21: {
                        if ops::i32_eq(s_i32_0, 1i32) != 0 {
                            l101 = 0i32;
                        } else {
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 11usize, l0, l102, l4, host)?;
                            l104 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l104, 0u32)?;
                            'blk_22: {
                                if ops::i32_eq(s_i32_0, 1i32) != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l104, 8u32)?;
                                    l105 = s_i32_0;
                                    l106 = 1i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l107 = s_i32_0;
                                    ops::i32_store(vm, 0, l107, 0u32, ops::i32_add(l107, 16i32))?;
                                    ops::i32_store(vm, 0, l107, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l107, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l107, 12u32, 1i32)?;
                                    l108 = l107;
                                    l109 = 0i64;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l110 = s_i32_0;
                                    ops::i32_store(vm, 0, l110, 0u32, l108)?;
                                    ops::i64_store(vm, 0, l110, 8u32, l109)?;
                                    l111 = l110;
                                    l112 = l105;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                                    l113 = s_i32_0;
                                    ops::i32_store(vm, 0, l113, 0u32, l106)?;
                                    ops::i32_store(vm, 0, l113, 4u32, l111)?;
                                    ops::i32_store(vm, 0, l113, 8u32, l112)?;
                                    l114 = l113;
                                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l114));
                                } else {
                                    s_i32_0 = ops::i32_load(vm, 0, l104, 4u32)?;
                                    l115 = s_i32_0;
                                    s_i32_0 = l115;
                                }
                            }
                            l116 = s_i32_0;
                            s_i32_1 = ops::i32_load(vm, 0, l116, 0u32)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l87, s_i32_1, host)?;
                            s_i64_0 = ops::i64_load(vm, 0, l116, 8u32)?;
                            l86 = s_i64_0;
                        }
                    }
                }
            }
            continue 'blk_19;
            break 'blk_19;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l87, host)?;
    l117 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l117, 4u32)?;
    'blk_23: {
        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 1i64) != 0 {
            l118 = l117;
            l119 = 0i64;
            s_i32_1 = ops::i32_load(vm, 0, l118, 4u32)?;
            'blk_24: {
                if ops::i64_lt_u(l119, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    l120 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 16usize, l118, l119, host)?;
                    l121 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                    l122 = s_i32_0;
                    ops::i32_store8(vm, 0, l122, 0u32, l120)?;
                    ops::i32_store(vm, 0, l122, 4u32, l121)?;
                    s_i32_0 = l122;
                } else {
                    l123 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l124 = s_i32_0;
                    ops::i32_store(vm, 0, l124, 0u32, ops::i32_add(l124, 16i32))?;
                    ops::i32_store(vm, 0, l124, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l124, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l124, 12u32, 1i32)?;
                    l125 = l124;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                    l126 = s_i32_0;
                    ops::i32_store8(vm, 0, l126, 0u32, l123)?;
                    ops::i32_store(vm, 0, l126, 4u32, l125)?;
                    s_i32_0 = l126;
                }
            }
            l127 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l127, 0u32)?;
            'blk_25: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l127, 4u32)?;
                    l128 = s_i32_0;
                    s_i32_0 = l128;
                } else {
                    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 17usize, s_i32_0, host)?;
                }
            }
        } else {
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 18usize, 0i32, l117, host)?;
        }
    }
    l129 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l85, 0u32)?;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
    'blk_26: {
        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l130 = s_i32_0;
            ops::i32_store(vm, 0, l130, 0u32, ops::i32_add(l130, 16i32))?;
            ops::i32_store(vm, 0, l130, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l130, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l130, 12u32, 1i32)?;
            s_i32_0 = l130;
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l85, 0u32)?;
            l131 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
            l132 = s_i32_0;
            ops::i32_store(vm, 0, l132, 0u32, ops::i32_add(l132, 16i32))?;
            ops::i32_store(vm, 0, l132, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l132, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l132, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l132, 16u32, l131)?;
            s_i32_0 = l132;
        }
    }
    l133 = s_i32_0;
    s_i32_2 = ops::i32_load(vm, 0, l21, 0u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 12usize, l2, l3, s_i32_2, l30, l57, l133, l129, host)?;
    let __t17 = s_i32_0;
    let __t18 = l86;
    return dispatch.tail_step_p_i32_i64_ret_i32(c_map, 13usize, __t17, __t18);
    }

    #[inline(never)]
    pub fn f_12ca234374fc(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, p3: i32, p4: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_12ca234374fc_step(vm, dispatch, g_map, c_map, p0, p1, p2, p3, p4, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_188c4fd4a8a5_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, p3: i32, p4: i32, p5: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = p3;
    let mut l4: i32 = p4;
    let mut l5: i32 = p5;
    let mut l6: i64 = 0i64;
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
    let mut l18: i32 = 0i32;
    let mut l19: i32 = 0i32;
    let mut l20: i32 = 0i32;
    let mut l21: i64 = 0i64;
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
    let mut l34: i64 = 0i64;
    let mut l35: i32 = 0i32;
    let mut l36: i32 = 0i32;
    let mut l37: i32 = 0i32;
    let mut l38: i32 = 0i32;
    let mut l39: i32 = 0i32;
    let mut l40: i32 = 0i32;
    let mut l41: i32 = 0i32;
    let mut l42: i64 = 0i64;
    let mut l43: i32 = 0i32;
    let mut l44: i32 = 0i32;
    let mut l45: i32 = 0i32;
    let mut l46: i32 = 0i32;
    let mut l47: i32 = 0i32;
    let mut l48: i32 = 0i32;
    let mut l49: i32 = 0i32;
    let mut l50: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i64_2: i64 = 0i64;
    let mut s_i32_3: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, ops::i64_add(l1, 1i64), host)?;
    l6 = s_i64_0;
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 2usize, l0, ops::i64_add(l6, 1i64), host)?;
    l7 = s_i64_0;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, l6, host)?;
    l8 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l8, 0u32)?;
    'blk_1: {
        if ops::i32_eq(s_i32_0, 4i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l8, 12u32)?;
            l9 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, l7, host)?;
            l10 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l10, 0u32)?;
            'blk_2: {
                if ops::i32_eq(s_i32_0, 41i32) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = 0i32;
                }
            }
        } else {
            s_i32_0 = 0i32;
        }
    }
    l11 = s_i32_0;
    'blk_3: {
        if l11 != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, l6, host)?;
            l12 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l12, 0u32)?;
            'blk_4: {
                if ops::i32_eq(s_i32_0, 4i32) != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l12, 12u32)?;
                    l13 = s_i32_0;
                    s_i32_0 = l13;
                } else {
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l14 = s_i32_0;
                    ops::i32_store(vm, 0, l14, 0u32, ops::i32_add(l14, 16i32))?;
                    ops::i32_store(vm, 0, l14, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l14, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l14, 12u32, 1i32)?;
                    s_i32_0 = l14;
                }
            }
            l15 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 5usize, l0, ops::i64_add(l7, 1i64), l5, host)?;
            l16 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l16, 0u32)?;
            'blk_5: {
                if ops::i32_eq(s_i32_0, 1i32) != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l16, 8u32)?;
                    l17 = s_i32_0;
                    l18 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l19 = s_i32_0;
                    ops::i32_store(vm, 0, l19, 0u32, ops::i32_add(l19, 16i32))?;
                    ops::i32_store(vm, 0, l19, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l19, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l19, 12u32, 1i32)?;
                    l20 = l19;
                    l21 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                    l22 = s_i32_0;
                    ops::i32_store(vm, 0, l22, 0u32, l20)?;
                    ops::i64_store(vm, 0, l22, 8u32, l21)?;
                    l23 = l22;
                    l24 = l17;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
                    l25 = s_i32_0;
                    ops::i32_store(vm, 0, l25, 0u32, l18)?;
                    ops::i32_store(vm, 0, l25, 4u32, l23)?;
                    ops::i32_store(vm, 0, l25, 8u32, l24)?;
                    l26 = l25;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l26));
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l16, 4u32)?;
                    l27 = s_i32_0;
                    s_i32_0 = l27;
                }
            }
            l28 = s_i32_0;
            s_i32_3 = ops::i32_load(vm, 0, l28, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 6usize, l2, l3, l4, s_i32_3, l15, host)?;
            s_i64_2 = ops::i64_load(vm, 0, l28, 8u32)?;
            s_i64_1 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 7usize, l0, s_i64_2, host)?;
            let __t0 = s_i32_0;
            let __t1 = s_i64_1;
            return dispatch.tail_step_p_i32_i64_ret_i32(c_map, 8usize, __t0, __t1);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 5usize, l0, l6, l5, host)?;
    l29 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l29, 0u32)?;
    'blk_6: {
        if ops::i32_eq(s_i32_0, 1i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l29, 8u32)?;
            l30 = s_i32_0;
            l31 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l32 = s_i32_0;
            ops::i32_store(vm, 0, l32, 0u32, ops::i32_add(l32, 16i32))?;
            ops::i32_store(vm, 0, l32, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l32, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l32, 12u32, 1i32)?;
            l33 = l32;
            l34 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l35 = s_i32_0;
            ops::i32_store(vm, 0, l35, 0u32, l33)?;
            ops::i64_store(vm, 0, l35, 8u32, l34)?;
            l36 = l35;
            l37 = l30;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
            l38 = s_i32_0;
            ops::i32_store(vm, 0, l38, 0u32, l31)?;
            ops::i32_store(vm, 0, l38, 4u32, l36)?;
            ops::i32_store(vm, 0, l38, 8u32, l37)?;
            l39 = l38;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l39));
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l29, 4u32)?;
            l40 = s_i32_0;
            s_i32_0 = l40;
        }
    }
    l41 = s_i32_0;
    s_i64_0 = ops::i64_load(vm, 0, l41, 8u32)?;
    l42 = s_i64_0;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, l42, host)?;
    l43 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l43, 0u32)?;
    'blk_7: {
        if ops::i32_eq(s_i32_0, 37i32) != 0 {
        } else {
            l44 = 11i32;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 4i32, host)?;
            l45 = s_i32_2;
            ops::i32_store(vm, 0, l45, 0u32, l44)?;
            let __t2 = l0;
            let __t3 = l42;
            let __t4 = l45;
            return dispatch.tail_step_p_i32_i64_i32_ret_i32(c_map, 9usize, __t2, __t3, __t4);
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, ops::i64_add(l42, 1i64), host)?;
    l46 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l46, 0u32)?;
    'blk_8: {
        if ops::i32_eq(s_i32_0, 4i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l46, 12u32)?;
            l47 = s_i32_0;
            s_i32_0 = l47;
        } else {
            l48 = 12i32;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 4i32, host)?;
            l49 = s_i32_2;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l49, 0u32, l48)?;
            let __t5 = l0;
            let __t6 = ops::i64_add(l42, 1i64);
            let __t7 = l49;
            return dispatch.tail_step_p_i32_i64_i32_ret_i32(c_map, 9usize, __t5, __t6, __t7);
        }
    }
    l50 = s_i32_0;
    vm.deduct_1(host)?;
    s_i32_3 = ops::i32_load(vm, 0, l41, 0u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 6usize, l2, l3, l4, s_i32_3, l50, host)?;
    s_i64_1 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 7usize, l0, ops::i64_add(l42, 2i64), host)?;
    let __t8 = s_i32_0;
    let __t9 = s_i64_1;
    return dispatch.tail_step_p_i32_i64_ret_i32(c_map, 8usize, __t8, __t9);
    }

    #[inline(never)]
    pub fn f_188c4fd4a8a5(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, p3: i32, p4: i32, p5: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_188c4fd4a8a5_step(vm, dispatch, g_map, c_map, p0, p1, p2, p3, p4, p5, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

}
