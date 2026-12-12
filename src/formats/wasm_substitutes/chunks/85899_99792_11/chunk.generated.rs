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

//! Generated native Rust WebAssembly substitute chunk `85899_99792_11`.
//! Do not edit by hand; regenerate via `./scripts/generate-wasm-substitutes`.

use ctb_wasm_substitute_rt::{
    SubstituteVm, WasmSubstituteHost, WasmTrap, ops,
};

/// Signature-normalized deduplicated WebAssembly functions first defined in this `.ctbnodes` chunk.
pub struct ChunkFns;

impl ChunkFns {
    #[inline(never)]
    pub fn f_294f42e6d1f6(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i64, p3: i64, p4: i64, p5: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i64 = p2;
    let mut l3: i64 = p3;
    let mut l4: i64 = p4;
    let mut l5: i32 = p5;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i64 = 0i64;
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
    let mut l43: i64 = 0i64;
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
    let mut l55: i64 = 0i64;
    let mut l56: i64 = 0i64;
    let mut l57: i32 = 0i32;
    let mut l58: i32 = 0i32;
    let mut l59: i32 = 0i32;
    let mut l60: i32 = 0i32;
    let mut l61: i32 = 0i32;
    let mut l62: i32 = 0i32;
    let mut l63: i64 = 0i64;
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
    let mut l80: i64 = 0i64;
    let mut l81: i32 = 0i32;
    let mut l82: i32 = 0i32;
    let mut l83: i32 = 0i32;
    let mut l84: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l6 = s_i32_0;
    l7 = l0;
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l1, ops::i64_add(l2, 1i64), host)?;
    l8 = s_i64_0;
    l9 = 0i32;
    'blk_1: {
        if ops::i64_lt_u(l8, l3) != 0 {
            l10 = 1114112i64;
            l11 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l12 = s_i32_2;
            ops::i64_store(vm, 0, l12, 0u32, l10)?;
            ops::i64_store(vm, 0, l12, 8u32, l11)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l1, l8, l12, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
            s_i32_0 = ops::i32_eq(s_i32_0, 258i32);
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_2: {
        if s_i32_0 != 0 {
            l9 = 1i32;
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l1, ops::i64_add(l8, 1i64), host)?;
            l8 = s_i64_0;
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l1, l8, host)?;
    l13 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l13, 0u32)?;
    'blk_3: {
        if ops::i32_eq(s_i32_0, 0i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l13, 4u32)?;
            l14 = s_i32_0;
            s_i32_0 = l14;
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l13, 8u32)?;
            l15 = s_i32_0;
            l16 = l7;
            l17 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l18 = s_i32_0;
            ops::i32_store(vm, 0, l18, 0u32, ops::i32_add(l18, 16i32))?;
            ops::i32_store(vm, 0, l18, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l18, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l18, 12u32, 1i32)?;
            l19 = l18;
            l20 = l5;
            l21 = l2;
            l22 = l15;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l23 = s_i32_0;
            ops::i32_store(vm, 0, l23, 0u32, l16)?;
            ops::i32_store8(vm, 0, l23, 4u32, l17)?;
            ops::i32_store(vm, 0, l23, 8u32, l19)?;
            ops::i32_store(vm, 0, l23, 12u32, l20)?;
            ops::i64_store(vm, 0, l23, 16u32, l21)?;
            ops::i32_store(vm, 0, l23, 24u32, l22)?;
            l24 = l23;
            vm.set_mapped_i32(g_map, 0usize, l6)?;
            return Ok(l24);
        }
    }
    l25 = s_i32_0;
    s_i64_1 = ops::i64_load(vm, 0, l25, 8u32)?;
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l1, s_i64_1, host)?;
    l8 = s_i64_0;
    'blk_4: {
        if l9 != 0 {
            'blk_5: {
                if ops::i64_ge_u(l8, l3) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    l26 = 1114112i64;
                    l27 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l28 = s_i32_2;
                    ops::i64_store(vm, 0, l28, 0u32, l26)?;
                    ops::i64_store(vm, 0, l28, 8u32, l27)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l1, l8, l28, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
                    s_i32_0 = ops::i32_ne(s_i32_0, 259i32);
                }
            }
            'blk_6: {
                if s_i32_0 != 0 {
                    l29 = l7;
                    l30 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l31 = s_i32_0;
                    ops::i32_store(vm, 0, l31, 0u32, ops::i32_add(l31, 16i32))?;
                    ops::i32_store(vm, 0, l31, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l31, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l31, 12u32, 1i32)?;
                    l32 = l31;
                    l33 = l5;
                    l34 = l2;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 40i32, host)?;
                    l35 = s_i32_0;
                    ops::i32_store(vm, 0, l35, 0u32, ops::i32_add(l35, 16i32))?;
                    ops::i32_store(vm, 0, l35, 4u32, 24i32)?;
                    ops::i32_store(vm, 0, l35, 8u32, 24i32)?;
                    ops::i32_store(vm, 0, l35, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l35, 16u32, 7234315298837589589i64)?;
                    ops::i64_store(vm, 0, l35, 24u32, 3330470413848495136i64)?;
                    ops::i64_store(vm, 0, l35, 32u32, 2321945572294214702i64)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 29i32, host)?;
                    l36 = s_i32_1;
                    ops::i32_store(vm, 0, l36, 0u32, ops::i32_add(l36, 16i32))?;
                    ops::i32_store(vm, 0, l36, 4u32, 13i32)?;
                    ops::i32_store(vm, 0, l36, 8u32, 13i32)?;
                    ops::i32_store(vm, 0, l36, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l36, 16u32, 7021147503595776358i64)?;
                    ops::i32_store8(vm, 0, l36, 24u32, 114i32)?;
                    ops::i32_store8(vm, 0, l36, 25u32, 97i32)?;
                    ops::i32_store8(vm, 0, l36, 26u32, 109i32)?;
                    ops::i32_store8(vm, 0, l36, 27u32, 101i32)?;
                    ops::i32_store8(vm, 0, l36, 28u32, 116i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l35, l36, host)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 33i32, host)?;
                    l37 = s_i32_1;
                    ops::i32_store(vm, 0, l37, 0u32, ops::i32_add(l37, 16i32))?;
                    ops::i32_store(vm, 0, l37, 4u32, 17i32)?;
                    ops::i32_store(vm, 0, l37, 8u32, 17i32)?;
                    ops::i32_store(vm, 0, l37, 12u32, 1i32)?;
                    vm.deduct_1(host)?;
                    ops::i64_store(vm, 0, l37, 16u32, 7020021577745986149i64)?;
                    ops::i64_store(vm, 0, l37, 24u32, 7451613997850060654i64)?;
                    ops::i32_store8(vm, 0, l37, 32u32, 110i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, s_i32_0, l37, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, s_i32_0, host)?;
                    l38 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
                    l39 = s_i32_0;
                    ops::i32_store(vm, 0, l39, 0u32, l29)?;
                    ops::i32_store8(vm, 0, l39, 4u32, l30)?;
                    ops::i32_store(vm, 0, l39, 8u32, l32)?;
                    ops::i32_store(vm, 0, l39, 12u32, l33)?;
                    ops::i64_store(vm, 0, l39, 16u32, l34)?;
                    ops::i32_store(vm, 0, l39, 24u32, l38)?;
                    l40 = l39;
                    vm.set_mapped_i32(g_map, 0usize, l6)?;
                    return Ok(l40);
                } else {
                }
            }
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l1, ops::i64_add(l8, 1i64), host)?;
            l8 = s_i64_0;
        } else {
        }
    }
    l41 = 0i32;
    'blk_7: {
        if ops::i64_lt_u(l8, l3) != 0 {
            l42 = 1114112i64;
            l43 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l44 = s_i32_2;
            ops::i64_store(vm, 0, l44, 0u32, l42)?;
            ops::i64_store(vm, 0, l44, 8u32, l43)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l1, l8, l44, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
            s_i32_0 = ops::i32_eq(s_i32_0, 258i32);
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_8: {
        if s_i32_0 != 0 {
            l41 = 1i32;
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l1, ops::i64_add(l8, 1i64), host)?;
            l8 = s_i64_0;
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_i64_i32_i32_ret_i32(vm, c_map, 8usize, l7, l1, l8, l5, 0i32, host)?;
    l45 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l45, 0u32)?;
    l7 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l45, 4u32)?;
    'blk_9: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l46 = l7;
            l47 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l48 = s_i32_0;
            ops::i32_store(vm, 0, l48, 0u32, ops::i32_add(l48, 16i32))?;
            ops::i32_store(vm, 0, l48, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l48, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l48, 12u32, 1i32)?;
            l49 = l48;
            l50 = l5;
            l51 = l2;
            s_i32_0 = ops::i32_load(vm, 0, l45, 24u32)?;
            l52 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
            l53 = s_i32_0;
            ops::i32_store(vm, 0, l53, 0u32, l46)?;
            ops::i32_store8(vm, 0, l53, 4u32, l47)?;
            ops::i32_store(vm, 0, l53, 8u32, l49)?;
            ops::i32_store(vm, 0, l53, 12u32, l50)?;
            ops::i64_store(vm, 0, l53, 16u32, l51)?;
            ops::i32_store(vm, 0, l53, 24u32, l52)?;
            l54 = l53;
            vm.deduct_1(host)?;
            vm.set_mapped_i32(g_map, 0usize, l6)?;
            return Ok(l54);
        } else {
        }
    }
    s_i64_1 = ops::i64_load(vm, 0, l45, 16u32)?;
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l1, s_i64_1, host)?;
    l8 = s_i64_0;
    'blk_10: {
        if l41 != 0 {
            'blk_11: {
                if ops::i64_ge_u(l8, l3) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    l55 = 1114112i64;
                    l56 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l57 = s_i32_2;
                    ops::i64_store(vm, 0, l57, 0u32, l55)?;
                    ops::i64_store(vm, 0, l57, 8u32, l56)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l1, l8, l57, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
                    s_i32_0 = ops::i32_ne(s_i32_0, 259i32);
                }
            }
            'blk_12: {
                if s_i32_0 != 0 {
                    l58 = l7;
                    l59 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l60 = s_i32_0;
                    ops::i32_store(vm, 0, l60, 0u32, ops::i32_add(l60, 16i32))?;
                    ops::i32_store(vm, 0, l60, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l60, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l60, 12u32, 1i32)?;
                    vm.deduct_1(host)?;
                    l61 = l60;
                    l62 = l5;
                    l63 = l2;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 40i32, host)?;
                    l64 = s_i32_0;
                    ops::i32_store(vm, 0, l64, 0u32, ops::i32_add(l64, 16i32))?;
                    ops::i32_store(vm, 0, l64, 4u32, 24i32)?;
                    ops::i32_store(vm, 0, l64, 8u32, 24i32)?;
                    ops::i32_store(vm, 0, l64, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l64, 16u32, 7234315298837589589i64)?;
                    ops::i64_store(vm, 0, l64, 24u32, 3330470413848495136i64)?;
                    ops::i64_store(vm, 0, l64, 32u32, 2321945572294214702i64)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 29i32, host)?;
                    l65 = s_i32_1;
                    ops::i32_store(vm, 0, l65, 0u32, ops::i32_add(l65, 16i32))?;
                    ops::i32_store(vm, 0, l65, 4u32, 13i32)?;
                    ops::i32_store(vm, 0, l65, 8u32, 13i32)?;
                    ops::i32_store(vm, 0, l65, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l65, 16u32, 8079568156980634995i64)?;
                    ops::i32_store8(vm, 0, l65, 24u32, 97i32)?;
                    ops::i32_store8(vm, 0, l65, 25u32, 114i32)?;
                    ops::i32_store8(vm, 0, l65, 26u32, 97i32)?;
                    ops::i32_store8(vm, 0, l65, 27u32, 109i32)?;
                    ops::i32_store8(vm, 0, l65, 28u32, 101i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l64, l65, host)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 34i32, host)?;
                    l66 = s_i32_1;
                    ops::i32_store(vm, 0, l66, 0u32, ops::i32_add(l66, 16i32))?;
                    ops::i32_store(vm, 0, l66, 4u32, 18i32)?;
                    ops::i32_store(vm, 0, l66, 8u32, 18i32)?;
                    ops::i32_store(vm, 0, l66, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l66, 16u32, 7791348753145947508i64)?;
                    ops::i64_store(vm, 0, l66, 24u32, 7598543857531711073i64)?;
                    ops::i32_store8(vm, 0, l66, 32u32, 103i32)?;
                    ops::i32_store8(vm, 0, l66, 33u32, 110i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, s_i32_0, l66, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, s_i32_0, host)?;
                    l67 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
                    l68 = s_i32_0;
                    ops::i32_store(vm, 0, l68, 0u32, l58)?;
                    ops::i32_store8(vm, 0, l68, 4u32, l59)?;
                    ops::i32_store(vm, 0, l68, 8u32, l61)?;
                    ops::i32_store(vm, 0, l68, 12u32, l62)?;
                    ops::i64_store(vm, 0, l68, 16u32, l63)?;
                    ops::i32_store(vm, 0, l68, 24u32, l67)?;
                    l69 = l68;
                    vm.set_mapped_i32(g_map, 0usize, l6)?;
                    return Ok(l69);
                } else {
                }
            }
            l8 = ops::i64_add(l8, 1i64);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l5, 4u32)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 9usize, ops::i64_add(ops::i64_extend_i32_u(s_i32_0), 1i64), host)?;
    l70 = s_i32_0;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l70, l5, host)?;
    l71 = l4;
    s_i32_1 = ops::i32_load(vm, 0, l25, 0u32)?;
    l72 = s_i32_1;
    s_i32_1 = ops::i32_load(vm, 0, l45, 8u32)?;
    vm.deduct_1(host)?;
    l73 = s_i32_1;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l74 = s_i32_1;
    ops::i64_store(vm, 0, l74, 0u32, l71)?;
    ops::i32_store(vm, 0, l74, 8u32, l72)?;
    ops::i32_store(vm, 0, l74, 12u32, l73)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 11usize, l70, l74, host)?;
    l75 = l7;
    l76 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l77 = s_i32_0;
    ops::i32_store(vm, 0, l77, 0u32, ops::i32_add(l77, 16i32))?;
    ops::i32_store(vm, 0, l77, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l77, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l77, 12u32, 1i32)?;
    l78 = l77;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, l70, host)?;
    l79 = s_i32_0;
    l80 = l8;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l81 = s_i32_0;
    ops::i32_store(vm, 0, l81, 0u32, ops::i32_add(l81, 16i32))?;
    ops::i32_store(vm, 0, l81, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l81, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l81, 12u32, 1i32)?;
    l82 = l81;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 28i32, host)?;
    l83 = s_i32_0;
    ops::i32_store(vm, 0, l83, 0u32, l75)?;
    ops::i32_store8(vm, 0, l83, 4u32, l76)?;
    ops::i32_store(vm, 0, l83, 8u32, l78)?;
    ops::i32_store(vm, 0, l83, 12u32, l79)?;
    ops::i64_store(vm, 0, l83, 16u32, l80)?;
    ops::i32_store(vm, 0, l83, 24u32, l82)?;
    l84 = l83;
    vm.set_mapped_i32(g_map, 0usize, l6)?;
    return Ok(l84);
    }

    #[inline(never)]
    pub fn f_737a7159c669(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i64, p4: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i64 = p3;
    let mut l4: i32 = p4;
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
    let mut l23: i64 = 0i64;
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
    let mut l53: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l5 = s_i32_0;
    l6 = l0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l6, l2, host)?;
    l7 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l7, 0u32)?;
    l6 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l7, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_0, 2i32, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l8 = l6;
            l9 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l10 = s_i32_0;
            ops::i32_store(vm, 0, l10, 0u32, ops::i32_add(l10, 16i32))?;
            ops::i32_store(vm, 0, l10, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l10, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l10, 12u32, 1i32)?;
            l11 = l10;
            l12 = l4;
            l13 = l3;
            s_i32_0 = ops::i32_load(vm, 0, l7, 8u32)?;
            l14 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 28i32, host)?;
            l15 = s_i32_0;
            ops::i32_store(vm, 0, l15, 0u32, l8)?;
            ops::i32_store8(vm, 0, l15, 4u32, l9)?;
            ops::i32_store(vm, 0, l15, 8u32, l11)?;
            ops::i32_store(vm, 0, l15, 12u32, l12)?;
            ops::i64_store(vm, 0, l15, 16u32, l13)?;
            ops::i32_store(vm, 0, l15, 24u32, l14)?;
            l16 = l15;
            vm.set_mapped_i32(g_map, 0usize, l5)?;
            return Ok(l16);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_i64_i32_ret_i32(vm, c_map, 4usize, l6, l1, l3, l4, host)?;
    l17 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l17, 0u32)?;
    l6 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l17, 4u32)?;
    'blk_2: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l18 = l6;
            l19 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l20 = s_i32_0;
            ops::i32_store(vm, 0, l20, 0u32, ops::i32_add(l20, 16i32))?;
            ops::i32_store(vm, 0, l20, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l20, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l20, 12u32, 1i32)?;
            l21 = l20;
            l22 = l4;
            l23 = l3;
            s_i32_0 = ops::i32_load(vm, 0, l17, 24u32)?;
            l24 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 28i32, host)?;
            l25 = s_i32_0;
            ops::i32_store(vm, 0, l25, 0u32, l18)?;
            ops::i32_store8(vm, 0, l25, 4u32, l19)?;
            ops::i32_store(vm, 0, l25, 8u32, l21)?;
            ops::i32_store(vm, 0, l25, 12u32, l22)?;
            ops::i64_store(vm, 0, l25, 16u32, l23)?;
            ops::i32_store(vm, 0, l25, 24u32, l24)?;
            l26 = l25;
            vm.set_mapped_i32(g_map, 0usize, l5)?;
            return Ok(l26);
        } else {
        }
    }
    s_i32_0 = ops::i32_load8_u(vm, 0, l7, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_0, 1i32, host)?;
    'blk_3: {
        if s_i32_0 != 0 {
            l27 = l1;
            l28 = l3;
            s_i64_0 = ops::i64_load(vm, 0, l17, 16u32)?;
            l29 = s_i64_0;
            'blk_4: {
                if ops::i64_le_u(l28, l29) != 0 {
                    s_i32_1 = ops::i32_load(vm, 0, l27, 4u32)?;
                    s_i32_0 = ops::i64_le_u(l29, ops::i64_extend_i32_u(s_i32_1));
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_5: {
                if s_i32_0 != 0 {
                    l30 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 5usize, l27, l28, l29, host)?;
                    l31 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                    l32 = s_i32_0;
                    ops::i32_store8(vm, 0, l32, 0u32, l30)?;
                    ops::i32_store(vm, 0, l32, 4u32, l31)?;
                    s_i32_0 = l32;
                } else {
                    l33 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l34 = s_i32_0;
                    ops::i32_store(vm, 0, l34, 0u32, ops::i32_add(l34, 16i32))?;
                    ops::i32_store(vm, 0, l34, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l34, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l34, 12u32, 1i32)?;
                    l35 = l34;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                    l36 = s_i32_0;
                    ops::i32_store8(vm, 0, l36, 0u32, l33)?;
                    ops::i32_store(vm, 0, l36, 4u32, l35)?;
                    s_i32_0 = l36;
                }
            }
            l37 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l37, 0u32)?;
            'blk_6: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l37, 4u32)?;
                    l38 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l7, 5u32)?;
                    'blk_7: {
                        if s_i32_0 != 0 {
                            s_i32_1 = ops::i32_load(vm, 0, l7, 12u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 6usize, l6, s_i32_1, l38, host)?;
                        } else {
                            s_i32_1 = ops::i32_load(vm, 0, l7, 8u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 7usize, l6, s_i32_1, l38, host)?;
                        }
                    }
                    l39 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l39, 0u32)?;
                    l6 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l39, 4u32)?;
                    'blk_8: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l40 = l6;
                            l41 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l42 = s_i32_0;
                            ops::i32_store(vm, 0, l42, 0u32, ops::i32_add(l42, 16i32))?;
                            ops::i32_store(vm, 0, l42, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l42, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l42, 12u32, 1i32)?;
                            l43 = l42;
                            l44 = l4;
                            l45 = l3;
                            s_i32_0 = ops::i32_load(vm, 0, l39, 8u32)?;
                            l46 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 28i32, host)?;
                            l47 = s_i32_0;
                            ops::i32_store(vm, 0, l47, 0u32, l40)?;
                            vm.deduct_1(host)?;
                            ops::i32_store8(vm, 0, l47, 4u32, l41)?;
                            ops::i32_store(vm, 0, l47, 8u32, l43)?;
                            ops::i32_store(vm, 0, l47, 12u32, l44)?;
                            ops::i64_store(vm, 0, l47, 16u32, l45)?;
                            ops::i32_store(vm, 0, l47, 24u32, l46)?;
                            l48 = l47;
                            vm.set_mapped_i32(g_map, 0usize, l5)?;
                            return Ok(l48);
                        } else {
                        }
                    }
                    l49 = l6;
                    l50 = 1i32;
                    s_i32_0 = ops::i32_load(vm, 0, l39, 8u32)?;
                    l51 = s_i32_0;
                    l52 = l4;
                    s_i64_0 = ops::i64_load(vm, 0, l17, 16u32)?;
                    l53 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l54 = s_i32_0;
                    ops::i32_store(vm, 0, l54, 0u32, ops::i32_add(l54, 16i32))?;
                    ops::i32_store(vm, 0, l54, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l54, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l54, 12u32, 1i32)?;
                    l55 = l54;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 28i32, host)?;
                    l56 = s_i32_0;
                    vm.deduct_1(host)?;
                    ops::i32_store(vm, 0, l56, 0u32, l49)?;
                    ops::i32_store8(vm, 0, l56, 4u32, l50)?;
                    ops::i32_store(vm, 0, l56, 8u32, l51)?;
                    ops::i32_store(vm, 0, l56, 12u32, l52)?;
                    ops::i64_store(vm, 0, l56, 16u32, l53)?;
                    ops::i32_store(vm, 0, l56, 24u32, l55)?;
                    l57 = l56;
                    vm.set_mapped_i32(g_map, 0usize, l5)?;
                    return Ok(l57);
                } else {
                }
            }
        } else {
        }
    }
    l58 = l6;
    l59 = 1i32;
    s_i32_0 = ops::i32_load(vm, 0, l17, 8u32)?;
    l60 = s_i32_0;
    l61 = l4;
    s_i64_0 = ops::i64_load(vm, 0, l17, 16u32)?;
    l62 = s_i64_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l63 = s_i32_0;
    ops::i32_store(vm, 0, l63, 0u32, ops::i32_add(l63, 16i32))?;
    ops::i32_store(vm, 0, l63, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l63, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l63, 12u32, 1i32)?;
    l64 = l63;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 28i32, host)?;
    l65 = s_i32_0;
    ops::i32_store(vm, 0, l65, 0u32, l58)?;
    ops::i32_store8(vm, 0, l65, 4u32, l59)?;
    ops::i32_store(vm, 0, l65, 8u32, l60)?;
    ops::i32_store(vm, 0, l65, 12u32, l61)?;
    ops::i64_store(vm, 0, l65, 16u32, l62)?;
    ops::i32_store(vm, 0, l65, 24u32, l64)?;
    l66 = l65;
    vm.deduct_1(host)?;
    vm.set_mapped_i32(g_map, 0usize, l5)?;
    return Ok(l66);
    }

    #[inline(never)]
    pub fn f_ea3b99d488e3(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i64 = 0i64;
    let mut l5: i64 = 0i64;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i64 = 0i64;
    let mut l9: i64 = 0i64;
    let mut l10: i32 = 0i32;
    let mut l11: i32 = 0i32;
    let mut l12: i64 = 0i64;
    let mut l13: i64 = 0i64;
    let mut l14: i32 = 0i32;
    let mut l15: i32 = 0i32;
    let mut l16: i64 = 0i64;
    let mut l17: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    l3 = l0;
    l4 = 1114652i64;
    l5 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l6 = s_i32_0;
    ops::i64_store(vm, 0, l6, 0u32, l4)?;
    ops::i64_store(vm, 0, l6, 8u32, l5)?;
    l7 = l6;
    l8 = 1114388i64;
    l9 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l10 = s_i32_0;
    ops::i64_store(vm, 0, l10, 0u32, l8)?;
    ops::i64_store(vm, 0, l10, 8u32, l9)?;
    l11 = l10;
    l12 = 1114509i64;
    l13 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l14 = s_i32_0;
    ops::i64_store(vm, 0, l14, 0u32, l12)?;
    ops::i64_store(vm, 0, l14, 8u32, l13)?;
    l15 = l14;
    l16 = 1114673i64;
    l17 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l18 = s_i32_0;
    ops::i64_store(vm, 0, l18, 0u32, l16)?;
    ops::i64_store(vm, 0, l18, 8u32, l17)?;
    l19 = l18;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 32i32, host)?;
    l20 = s_i32_0;
    ops::i32_store(vm, 0, l20, 0u32, ops::i32_add(l20, 16i32))?;
    ops::i32_store(vm, 0, l20, 4u32, 4i32)?;
    ops::i32_store(vm, 0, l20, 8u32, 4i32)?;
    ops::i32_store(vm, 0, l20, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l20, 16u32, l7)?;
    ops::i32_store(vm, 0, l20, 20u32, l11)?;
    ops::i32_store(vm, 0, l20, 24u32, l15)?;
    ops::i32_store(vm, 0, l20, 28u32, l19)?;
    l21 = l20;
    l22 = l21;
    s_i32_0 = ops::i32_load(vm, 0, l22, 0u32)?;
    l23 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l22, 4u32)?;
    l24 = s_i32_0;
    l25 = 0i32;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l25, l24) != 0 {
                break 'blk_1;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l23, ops::i32_mul(l25, 4i32)), 0u32)?;
            l26 = s_i32_0;
            'blk_3: {
                s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 2usize, l3, l1, l26, host)?;
                l27 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l27, 0u32)?;
                l3 = s_i32_0;
                s_i32_0 = ops::i32_load8_u(vm, 0, l27, 4u32)?;
                'blk_4: {
                    if ops::i32_eqz(s_i32_0) != 0 {
                        s_i32_0 = 1i32;
                    } else {
                        s_i32_0 = ops::i32_load8_u(vm, 0, l27, 5u32)?;
                    }
                }
                'blk_5: {
                    if s_i32_0 != 0 {
                        l28 = l27;
                        vm.set_mapped_i32(g_map, 0usize, l2)?;
                        return Ok(l28);
                    } else {
                    }
                }
            }
            l25 = ops::i32_add(l25, 1i32);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l29 = l3;
    l30 = 1i32;
    l31 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l32 = s_i32_0;
    ops::i32_store(vm, 0, l32, 0u32, ops::i32_add(l32, 16i32))?;
    ops::i32_store(vm, 0, l32, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l32, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l32, 12u32, 1i32)?;
    l33 = l32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
    l34 = s_i32_0;
    ops::i32_store(vm, 0, l34, 0u32, l29)?;
    ops::i32_store8(vm, 0, l34, 4u32, l30)?;
    ops::i32_store8(vm, 0, l34, 5u32, l31)?;
    ops::i32_store(vm, 0, l34, 8u32, l33)?;
    l35 = l34;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l35);
    }

    #[inline(never)]
    pub fn f_5f823776b2e8(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i64, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i64 = p2;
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
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l4 = s_i32_0;
    l5 = l0;
    l6 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l7 = s_i32_0;
    ops::i32_store(vm, 0, l7, 0u32, ops::i32_add(l7, 16i32))?;
    ops::i32_store(vm, 0, l7, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l7, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l7, 12u32, 1i32)?;
    l8 = l7;
    l9 = l1;
    l10 = l2;
    l11 = l3;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 28i32, host)?;
    l12 = s_i32_0;
    ops::i32_store(vm, 0, l12, 0u32, l5)?;
    ops::i32_store8(vm, 0, l12, 4u32, l6)?;
    ops::i32_store(vm, 0, l12, 8u32, l8)?;
    ops::i32_store(vm, 0, l12, 12u32, l9)?;
    ops::i64_store(vm, 0, l12, 16u32, l10)?;
    ops::i32_store(vm, 0, l12, 24u32, l11)?;
    l13 = l12;
    vm.set_mapped_i32(g_map, 0usize, l4)?;
    return Ok(l13);
    }

    #[inline(never)]
    pub fn f_8790b17cbbe6_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i64, p4: i64, p5: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i64 = p3;
    let mut l4: i64 = p4;
    let mut l5: i32 = p5;
    let mut l6: i32 = 0i32;
    let mut l7: i64 = 0i64;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut l10: i64 = 0i64;
    let mut l11: i32 = 0i32;
    let mut l12: i32 = 0i32;
    let mut l13: i64 = 0i64;
    let mut l14: i64 = 0i64;
    let mut l15: i32 = 0i32;
    let mut l16: i32 = 0i32;
    let mut l17: i64 = 0i64;
    let mut l18: i32 = 0i32;
    let mut l19: i32 = 0i32;
    let mut l20: i64 = 0i64;
    let mut l21: i32 = 0i32;
    let mut l22: i32 = 0i32;
    let mut l23: i32 = 0i32;
    let mut l24: i32 = 0i32;
    let mut l25: i32 = 0i32;
    let mut l26: i64 = 0i64;
    let mut l27: i64 = 0i64;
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
    let mut l44: i64 = 0i64;
    let mut l45: i32 = 0i32;
    let mut l46: i32 = 0i32;
    let mut l47: i32 = 0i32;
    let mut l48: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l6 = s_i32_0;
    l7 = ops::i64_add(l3, 1i64);
    'blk_1: {
        if ops::i64_ge_u(l7, l4) != 0 {
            l8 = l0;
            l9 = l5;
            l10 = l3;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 52i32, host)?;
            l11 = s_i32_0;
            ops::i32_store(vm, 0, l11, 0u32, ops::i32_add(l11, 16i32))?;
            ops::i32_store(vm, 0, l11, 4u32, 36i32)?;
            ops::i32_store(vm, 0, l11, 8u32, 36i32)?;
            ops::i32_store(vm, 0, l11, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l11, 16u32, 7453010347657421124i64)?;
            ops::i64_store(vm, 0, l11, 24u32, 2334395545444115744i64)?;
            ops::i64_store(vm, 0, l11, 32u32, 7955925875246722932i64)?;
            ops::i64_store(vm, 0, l11, 40u32, 8458727000962712608i64)?;
            ops::i32_store8(vm, 0, l11, 48u32, 109i32)?;
            ops::i32_store8(vm, 0, l11, 49u32, 101i32)?;
            ops::i32_store8(vm, 0, l11, 50u32, 110i32)?;
            ops::i32_store8(vm, 0, l11, 51u32, 116i32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l11, host)?;
            l12 = s_i32_0;
            vm.set_mapped_i32(g_map, 0usize, l6)?;
            let __t0 = l8;
            let __t1 = l9;
            let __t2 = l10;
            let __t3 = l12;
            return dispatch.tail_step_p_i32_i32_i64_i32_ret_i32(c_map, 3usize, __t0, __t1, __t2, __t3);
        } else {
        }
    }
    l13 = 1114112i64;
    l14 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l15 = s_i32_2;
    ops::i64_store(vm, 0, l15, 0u32, l13)?;
    ops::i64_store(vm, 0, l15, 8u32, l14)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l1, l7, l15, host)?;
    l16 = s_i32_0;
    'blk_2: {
        if ops::i32_eq(l2, 2239i32) != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l16, host)?;
            s_i32_0 = ops::i32_eq(s_i32_0, 255i32);
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_3: {
        if s_i32_0 != 0 {
            l17 = ops::i64_add(l3, 2i64);
            'blk_4: {
                if ops::i64_ge_u(l17, l4) != 0 {
                    l18 = l0;
                    l19 = l5;
                    l20 = l3;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 48i32, host)?;
                    l21 = s_i32_0;
                    ops::i32_store(vm, 0, l21, 0u32, ops::i32_add(l21, 16i32))?;
                    ops::i32_store(vm, 0, l21, 4u32, 32i32)?;
                    ops::i32_store(vm, 0, l21, 8u32, 32i32)?;
                    ops::i32_store(vm, 0, l21, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l21, 16u32, 7453010347657421124i64)?;
                    ops::i64_store(vm, 0, l21, 24u32, 2320819672387372064i64)?;
                    ops::i64_store(vm, 0, l21, 32u32, 7152877783871678049i64)?;
                    ops::i64_store(vm, 0, l21, 40u32, 7955925646770844192i64)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 28i32, host)?;
                    l22 = s_i32_1;
                    ops::i32_store(vm, 0, l22, 0u32, ops::i32_add(l22, 16i32))?;
                    ops::i32_store(vm, 0, l22, 4u32, 12i32)?;
                    ops::i32_store(vm, 0, l22, 8u32, 12i32)?;
                    ops::i32_store(vm, 0, l22, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l22, 16u32, 8458727000962712608i64)?;
                    ops::i32_store8(vm, 0, l22, 24u32, 109i32)?;
                    ops::i32_store8(vm, 0, l22, 25u32, 101i32)?;
                    ops::i32_store8(vm, 0, l22, 26u32, 110i32)?;
                    ops::i32_store8(vm, 0, l22, 27u32, 116i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l21, l22, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
                    l23 = s_i32_0;
                    vm.set_mapped_i32(g_map, 0usize, l6)?;
                    let __t4 = l18;
                    let __t5 = l19;
                    let __t6 = l20;
                    let __t7 = l23;
                    return dispatch.tail_step_p_i32_i32_i64_i32_ret_i32(c_map, 3usize, __t4, __t5, __t6, __t7);
                } else {
                }
            }
            l24 = l0;
            l25 = 1i32;
            l26 = 1114112i64;
            l27 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l28 = s_i32_2;
            ops::i64_store(vm, 0, l28, 0u32, l26)?;
            ops::i64_store(vm, 0, l28, 8u32, l27)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l1, l17, l28, host)?;
            l29 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
            l30 = s_i32_0;
            ops::i32_store(vm, 0, l30, 0u32, ops::i32_add(l30, 16i32))?;
            ops::i32_store(vm, 0, l30, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l30, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l30, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l30, 16u32, l29)?;
            l31 = l30;
            l32 = l5;
            l33 = ops::i64_add(l17, 1i64);
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l34 = s_i32_0;
            ops::i32_store(vm, 0, l34, 0u32, ops::i32_add(l34, 16i32))?;
            ops::i32_store(vm, 0, l34, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l34, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l34, 12u32, 1i32)?;
            l35 = l34;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 28i32, host)?;
            l36 = s_i32_0;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l36, 0u32, l24)?;
            ops::i32_store8(vm, 0, l36, 4u32, l25)?;
            ops::i32_store(vm, 0, l36, 8u32, l31)?;
            ops::i32_store(vm, 0, l36, 12u32, l32)?;
            ops::i64_store(vm, 0, l36, 16u32, l33)?;
            ops::i32_store(vm, 0, l36, 24u32, l35)?;
            l37 = l36;
            vm.set_mapped_i32(g_map, 0usize, l6)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l37));
        } else {
        }
    }
    l38 = l0;
    l39 = 1i32;
    l40 = l16;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
    l41 = s_i32_0;
    ops::i32_store(vm, 0, l41, 0u32, ops::i32_add(l41, 16i32))?;
    ops::i32_store(vm, 0, l41, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l41, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l41, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l41, 16u32, l40)?;
    l42 = l41;
    l43 = l5;
    l44 = ops::i64_add(l7, 1i64);
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l45 = s_i32_0;
    ops::i32_store(vm, 0, l45, 0u32, ops::i32_add(l45, 16i32))?;
    ops::i32_store(vm, 0, l45, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l45, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l45, 12u32, 1i32)?;
    l46 = l45;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 28i32, host)?;
    l47 = s_i32_0;
    ops::i32_store(vm, 0, l47, 0u32, l38)?;
    ops::i32_store8(vm, 0, l47, 4u32, l39)?;
    ops::i32_store(vm, 0, l47, 8u32, l42)?;
    ops::i32_store(vm, 0, l47, 12u32, l43)?;
    ops::i64_store(vm, 0, l47, 16u32, l44)?;
    ops::i32_store(vm, 0, l47, 24u32, l46)?;
    l48 = l47;
    vm.set_mapped_i32(g_map, 0usize, l6)?;
    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l48));
    }

    #[inline(never)]
    pub fn f_8790b17cbbe6(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i64, p4: i64, p5: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_8790b17cbbe6_step(vm, dispatch, g_map, c_map, p0, p1, p2, p3, p4, p5, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_ea8e9527d6f7(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l11: i32 = 0i32;
    let mut l12: i32 = 0i32;
    let mut l13: i32 = 0i32;
    let mut l14: i32 = 0i32;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    l3 = l0;
    l4 = 1114348i64;
    l5 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l6 = s_i32_2;
    ops::i64_store(vm, 0, l6, 0u32, l4)?;
    ops::i64_store(vm, 0, l6, 8u32, l5)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 2usize, l3, l1, l6, host)?;
    l7 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l7, 0u32)?;
    l3 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l7, 4u32)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l8 = l7;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l8);
        } else {
        }
    }
    s_i32_0 = ops::i32_load8_u(vm, 0, l7, 5u32)?;
    'blk_2: {
        if s_i32_0 != 0 {
            l9 = l3;
            l10 = 0i32;
            l11 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 48i32, host)?;
            l12 = s_i32_0;
            ops::i32_store(vm, 0, l12, 0u32, ops::i32_add(l12, 16i32))?;
            ops::i32_store(vm, 0, l12, 4u32, 32i32)?;
            ops::i32_store(vm, 0, l12, 8u32, 32i32)?;
            ops::i32_store(vm, 0, l12, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l12, 16u32, 8386658464824651349i64)?;
            ops::i64_store(vm, 0, l12, 24u32, 3689046655486682213i64)?;
            ops::i64_store(vm, 0, l12, 32u32, 7214877027816972342i64)?;
            ops::i64_store(vm, 0, l12, 40u32, 2987133834760643439i64)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 30i32, host)?;
            l13 = s_i32_1;
            ops::i32_store(vm, 0, l13, 0u32, ops::i32_add(l13, 16i32))?;
            ops::i32_store(vm, 0, l13, 4u32, 14i32)?;
            ops::i32_store(vm, 0, l13, 8u32, 14i32)?;
            ops::i32_store(vm, 0, l13, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l13, 16u32, 8391735975095138080i64)?;
            ops::i32_store8(vm, 0, l13, 24u32, 32i32)?;
            ops::i32_store8(vm, 0, l13, 25u32, 109i32)?;
            ops::i32_store8(vm, 0, l13, 26u32, 97i32)?;
            ops::i32_store8(vm, 0, l13, 27u32, 116i32)?;
            ops::i32_store8(vm, 0, l13, 28u32, 99i32)?;
            ops::i32_store8(vm, 0, l13, 29u32, 104i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l12, l13, host)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 26i32, host)?;
            l14 = s_i32_1;
            ops::i32_store(vm, 0, l14, 0u32, ops::i32_add(l14, 16i32))?;
            ops::i32_store(vm, 0, l14, 4u32, 10i32)?;
            ops::i32_store(vm, 0, l14, 8u32, 10i32)?;
            ops::i32_store(vm, 0, l14, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l14, 16u32, 3611996045403713129i64)?;
            ops::i32_store8(vm, 0, l14, 24u32, 51i32)?;
            ops::i32_store8(vm, 0, l14, 25u32, 53i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, l14, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
            l15 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
            l16 = s_i32_0;
            ops::i32_store(vm, 0, l16, 0u32, l9)?;
            ops::i32_store8(vm, 0, l16, 4u32, l10)?;
            ops::i32_store8(vm, 0, l16, 5u32, l11)?;
            ops::i32_store(vm, 0, l16, 8u32, l15)?;
            l17 = l16;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l17);
        } else {
        }
    }
    l18 = 1114654i64;
    l19 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l20 = s_i32_2;
    ops::i64_store(vm, 0, l20, 0u32, l18)?;
    ops::i64_store(vm, 0, l20, 8u32, l19)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 2usize, l3, l1, l20, host)?;
    l21 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l21, 0u32)?;
    l3 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l21, 4u32)?;
    'blk_3: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l22 = l21;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l22);
        } else {
        }
    }
    s_i32_0 = ops::i32_load8_u(vm, 0, l21, 5u32)?;
    'blk_4: {
        if s_i32_0 != 0 {
            l23 = l3;
            l24 = 0i32;
            l25 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 48i32, host)?;
            l26 = s_i32_0;
            ops::i32_store(vm, 0, l26, 0u32, ops::i32_add(l26, 16i32))?;
            ops::i32_store(vm, 0, l26, 4u32, 32i32)?;
            ops::i32_store(vm, 0, l26, 8u32, 32i32)?;
            ops::i32_store(vm, 0, l26, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l26, 16u32, 8386658464824651349i64)?;
            ops::i64_store(vm, 0, l26, 24u32, 3761948674454742117i64)?;
            ops::i64_store(vm, 0, l26, 32u32, 2338610071789379634i64)?;
            ops::i64_store(vm, 0, l26, 40u32, 7594873770396181609i64)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 30i32, host)?;
            l27 = s_i32_1;
            ops::i32_store(vm, 0, l27, 0u32, ops::i32_add(l27, 16i32))?;
            ops::i32_store(vm, 0, l27, 4u32, 14i32)?;
            ops::i32_store(vm, 0, l27, 8u32, 14i32)?;
            ops::i32_store(vm, 0, l27, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l27, 16u32, 7309464668146266725i64)?;
            vm.deduct_1(host)?;
            ops::i32_store8(vm, 0, l27, 24u32, 41i32)?;
            ops::i32_store8(vm, 0, l27, 25u32, 32i32)?;
            ops::i32_store8(vm, 0, l27, 26u32, 119i32)?;
            ops::i32_store8(vm, 0, l27, 27u32, 105i32)?;
            ops::i32_store8(vm, 0, l27, 28u32, 116i32)?;
            ops::i32_store8(vm, 0, l27, 29u32, 104i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l26, l27, host)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 35i32, host)?;
            l28 = s_i32_1;
            ops::i32_store(vm, 0, l28, 0u32, ops::i32_add(l28, 16i32))?;
            ops::i32_store(vm, 0, l28, 4u32, 19i32)?;
            ops::i32_store(vm, 0, l28, 8u32, 19i32)?;
            ops::i32_store(vm, 0, l28, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l28, 16u32, 7166460028377134447i64)?;
            ops::i64_store(vm, 0, l28, 24u32, 2333783937872980328i64)?;
            ops::i32_store8(vm, 0, l28, 32u32, 53i32)?;
            ops::i32_store8(vm, 0, l28, 33u32, 52i32)?;
            ops::i32_store8(vm, 0, l28, 34u32, 49i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, l28, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
            l29 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
            l30 = s_i32_0;
            ops::i32_store(vm, 0, l30, 0u32, l23)?;
            ops::i32_store8(vm, 0, l30, 4u32, l24)?;
            ops::i32_store8(vm, 0, l30, 5u32, l25)?;
            ops::i32_store(vm, 0, l30, 8u32, l29)?;
            l31 = l30;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l31);
        } else {
        }
    }
    l32 = l3;
    l33 = 1i32;
    l34 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l35 = s_i32_0;
    ops::i32_store(vm, 0, l35, 0u32, ops::i32_add(l35, 16i32))?;
    ops::i32_store(vm, 0, l35, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l35, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l35, 12u32, 1i32)?;
    l36 = l35;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
    l37 = s_i32_0;
    ops::i32_store(vm, 0, l37, 0u32, l32)?;
    ops::i32_store8(vm, 0, l37, 4u32, l33)?;
    ops::i32_store8(vm, 0, l37, 5u32, l34)?;
    ops::i32_store(vm, 0, l37, 8u32, l36)?;
    l38 = l37;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l38);
    }

    #[inline(never)]
    pub fn f_0655e35bb51a(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i64 = 0i64;
    let mut l5: i64 = 0i64;
    let mut l6: i32 = 0i32;
    let mut l7: i64 = 0i64;
    let mut l8: i64 = 0i64;
    let mut l9: i32 = 0i32;
    let mut l10: i64 = 0i64;
    let mut l11: i64 = 0i64;
    let mut l12: i32 = 0i32;
    let mut l13: i64 = 0i64;
    let mut l14: i64 = 0i64;
    let mut l15: i32 = 0i32;
    let mut l16: i64 = 0i64;
    let mut l17: i64 = 0i64;
    let mut l18: i32 = 0i32;
    let mut l19: i64 = 0i64;
    let mut l20: i64 = 0i64;
    let mut l21: i32 = 0i32;
    let mut l22: i64 = 0i64;
    let mut l23: i64 = 0i64;
    let mut l24: i32 = 0i32;
    let mut l25: i64 = 0i64;
    let mut l26: i64 = 0i64;
    let mut l27: i32 = 0i32;
    let mut l28: i32 = 0i32;
    let mut l29: i64 = 0i64;
    let mut l30: i64 = 0i64;
    let mut l31: i32 = 0i32;
    let mut l32: i64 = 0i64;
    let mut l33: i64 = 0i64;
    let mut l34: i32 = 0i32;
    let mut l35: i64 = 0i64;
    let mut l36: i64 = 0i64;
    let mut l37: i32 = 0i32;
    let mut l38: i64 = 0i64;
    let mut l39: i64 = 0i64;
    let mut l40: i32 = 0i32;
    let mut l41: i64 = 0i64;
    let mut l42: i64 = 0i64;
    let mut l43: i32 = 0i32;
    let mut l44: i32 = 0i32;
    let mut l45: i64 = 0i64;
    let mut l46: i64 = 0i64;
    let mut l47: i32 = 0i32;
    let mut l48: i64 = 0i64;
    let mut l49: i64 = 0i64;
    let mut l50: i32 = 0i32;
    let mut l51: i64 = 0i64;
    let mut l52: i64 = 0i64;
    let mut l53: i32 = 0i32;
    let mut l54: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l0, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
    l2 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, ops::i64_add(ops::i64_extend_i32_u(s_i32_0), 32i64), host)?;
    l3 = s_i32_0;
    l4 = 1116333i64;
    l5 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
    l6 = s_i32_1;
    ops::i64_store(vm, 0, l6, 0u32, l4)?;
    ops::i64_store(vm, 0, l6, 8u32, l5)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l3, l6, host)?;
    l7 = 1114428i64;
    l8 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
    l9 = s_i32_1;
    ops::i64_store(vm, 0, l9, 0u32, l7)?;
    ops::i64_store(vm, 0, l9, 8u32, l8)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l3, l9, host)?;
    l10 = 1116315i64;
    l11 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
    l12 = s_i32_1;
    ops::i64_store(vm, 0, l12, 0u32, l10)?;
    ops::i64_store(vm, 0, l12, 8u32, l11)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l3, l12, host)?;
    l13 = 1114630i64;
    l14 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
    l15 = s_i32_1;
    ops::i64_store(vm, 0, l15, 0u32, l13)?;
    ops::i64_store(vm, 0, l15, 8u32, l14)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l3, l15, host)?;
    l16 = 1114428i64;
    l17 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
    l18 = s_i32_1;
    ops::i64_store(vm, 0, l18, 0u32, l16)?;
    ops::i64_store(vm, 0, l18, 8u32, l17)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l3, l18, host)?;
    l19 = 1116688i64;
    l20 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
    l21 = s_i32_1;
    ops::i64_store(vm, 0, l21, 0u32, l19)?;
    ops::i64_store(vm, 0, l21, 8u32, l20)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l3, l21, host)?;
    l22 = 2228427i64;
    l23 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
    l24 = s_i32_1;
    ops::i64_store(vm, 0, l24, 0u32, l22)?;
    ops::i64_store(vm, 0, l24, 8u32, l23)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l3, l24, host)?;
    l25 = 1114382i64;
    l26 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
    l27 = s_i32_1;
    ops::i64_store(vm, 0, l27, 0u32, l25)?;
    ops::i64_store(vm, 0, l27, 8u32, l26)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l3, l27, host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 20i32, host)?;
    l28 = s_i32_1;
    ops::i32_store(vm, 0, l28, 0u32, ops::i32_add(l28, 16i32))?;
    ops::i32_store(vm, 0, l28, 4u32, 4i32)?;
    ops::i32_store(vm, 0, l28, 8u32, 4i32)?;
    ops::i32_store(vm, 0, l28, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l28, 16u32, 115i32)?;
    ops::i32_store8(vm, 0, l28, 17u32, 116i32)?;
    ops::i32_store8(vm, 0, l28, 18u32, 101i32)?;
    ops::i32_store8(vm, 0, l28, 19u32, 112i32)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l28, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l3, s_i32_1, host)?;
    l29 = 1114383i64;
    l30 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
    l31 = s_i32_1;
    ops::i64_store(vm, 0, l31, 0u32, l29)?;
    ops::i64_store(vm, 0, l31, 8u32, l30)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l3, l31, host)?;
    l32 = 1116317i64;
    l33 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
    l34 = s_i32_1;
    ops::i64_store(vm, 0, l34, 0u32, l32)?;
    ops::i64_store(vm, 0, l34, 8u32, l33)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l3, l34, host)?;
    l35 = 1116688i64;
    l36 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
    l37 = s_i32_1;
    ops::i64_store(vm, 0, l37, 0u32, l35)?;
    ops::i64_store(vm, 0, l37, 8u32, l36)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l3, l37, host)?;
    l38 = 2228427i64;
    l39 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
    l40 = s_i32_1;
    ops::i64_store(vm, 0, l40, 0u32, l38)?;
    ops::i64_store(vm, 0, l40, 8u32, l39)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l3, l40, host)?;
    l41 = 1114382i64;
    l42 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
    l43 = s_i32_1;
    ops::i64_store(vm, 0, l43, 0u32, l41)?;
    ops::i64_store(vm, 0, l43, 8u32, l42)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l3, l43, host)?;
    vm.deduct_1(host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 21i32, host)?;
    l44 = s_i32_1;
    ops::i32_store(vm, 0, l44, 0u32, ops::i32_add(l44, 16i32))?;
    ops::i32_store(vm, 0, l44, 4u32, 5i32)?;
    ops::i32_store(vm, 0, l44, 8u32, 5i32)?;
    ops::i32_store(vm, 0, l44, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l44, 16u32, 105i32)?;
    ops::i32_store8(vm, 0, l44, 17u32, 110i32)?;
    ops::i32_store8(vm, 0, l44, 18u32, 112i32)?;
    ops::i32_store8(vm, 0, l44, 19u32, 117i32)?;
    ops::i32_store8(vm, 0, l44, 20u32, 116i32)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l44, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l3, s_i32_1, host)?;
    l45 = 1114383i64;
    l46 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
    l47 = s_i32_1;
    ops::i64_store(vm, 0, l47, 0u32, l45)?;
    ops::i64_store(vm, 0, l47, 8u32, l46)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l3, l47, host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l2, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l3, s_i32_1, host)?;
    l48 = 1116316i64;
    l49 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
    l50 = s_i32_1;
    ops::i64_store(vm, 0, l50, 0u32, l48)?;
    ops::i64_store(vm, 0, l50, 8u32, l49)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l3, l50, host)?;
    l51 = 1116334i64;
    l52 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
    l53 = s_i32_1;
    ops::i64_store(vm, 0, l53, 0u32, l51)?;
    ops::i64_store(vm, 0, l53, 8u32, l52)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l3, l53, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l3, host)?;
    l54 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l54);
    }

    #[inline(never)]
    pub fn f_22b7987a710f(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = p3;
    let mut l4: i32 = 0i32;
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
    let mut l20: i32 = 0i32;
    let mut l21: i32 = 0i32;
    let mut l22: i32 = 0i32;
    let mut l23: i32 = 0i32;
    let mut l24: i64 = 0i64;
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
    let mut l82: i32 = 0i32;
    let mut l83: i32 = 0i32;
    let mut l84: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    let mut s_i32_4: i32 = 0i32;
    let mut s_i32_6: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l4 = s_i32_0;
    l5 = l0;
    l6 = l3;
    l7 = 1116333i64;
    l8 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l9 = s_i32_1;
    ops::i64_store(vm, 0, l9, 0u32, l7)?;
    ops::i64_store(vm, 0, l9, 8u32, l8)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l2, l9, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l10 = l5;
            l11 = 1i32;
            l12 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
            l13 = s_i32_0;
            ops::i32_store(vm, 0, l13, 0u32, l10)?;
            ops::i32_store8(vm, 0, l13, 4u32, l11)?;
            ops::i32_store(vm, 0, l13, 8u32, l12)?;
            l14 = l13;
            l15 = l6;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
            l16 = s_i32_0;
            ops::i32_store(vm, 0, l16, 0u32, l14)?;
            ops::i32_store(vm, 0, l16, 4u32, l15)?;
            l17 = l16;
            vm.set_mapped_i32(g_map, 0usize, l4)?;
            return Ok(l17);
        } else {
        }
    }
    l18 = 0i32;
    l19 = l2;
    s_i32_0 = ops::i32_load(vm, 0, l19, 0u32)?;
    l20 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l19, 4u32)?;
    l21 = s_i32_0;
    l22 = 0i32;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l22, l21) != 0 {
                break 'blk_2;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l20, ops::i32_mul(l22, 4i32)), 0u32)?;
            l23 = s_i32_0;
            'blk_4: {
                s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l23, s_i32_1, host)?;
                'blk_5: {
                    if s_i32_0 != 0 {
                        l18 = 1i32;
                    } else {
                    }
                }
            }
            l22 = ops::i32_add(l22, 1i32);
            continue 'blk_3;
            break 'blk_3;
        }
    }
    'blk_6: {
        if l18 != 0 {
            l24 = 1116333i64;
            l25 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l26 = s_i32_2;
            ops::i64_store(vm, 0, l26, 0u32, l24)?;
            ops::i64_store(vm, 0, l26, 8u32, l25)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 4usize, l5, l2, l26, host)?;
            l27 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l27, 0u32)?;
            l5 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l27, 4u32)?;
            'blk_7: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l28 = l5;
                    l29 = 0i32;
                    s_i32_0 = ops::i32_load(vm, 0, l27, 12u32)?;
                    l30 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                    l31 = s_i32_0;
                    ops::i32_store(vm, 0, l31, 0u32, l28)?;
                    ops::i32_store8(vm, 0, l31, 4u32, l29)?;
                    ops::i32_store(vm, 0, l31, 8u32, l30)?;
                    l32 = l31;
                    l33 = l6;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                    l34 = s_i32_0;
                    ops::i32_store(vm, 0, l34, 0u32, l32)?;
                    ops::i32_store(vm, 0, l34, 4u32, l33)?;
                    l35 = l34;
                    vm.set_mapped_i32(g_map, 0usize, l4)?;
                    return Ok(l35);
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l27, 8u32)?;
            l36 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l36, 4u32)?;
            'blk_8: {
                if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l6, 4u32)?;
                    'blk_9: {
                        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l5, host)?;
                            l37 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l37, 0u32)?;
                            l5 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l37, 12u32)?;
                            l38 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l37, 4u32)?;
                            'blk_10: {
                                if ops::i32_eqz(s_i32_0) != 0 {
                                    l39 = l5;
                                    l40 = 0i32;
                                    l41 = l38;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                                    l42 = s_i32_0;
                                    ops::i32_store(vm, 0, l42, 0u32, l39)?;
                                    ops::i32_store8(vm, 0, l42, 4u32, l40)?;
                                    ops::i32_store(vm, 0, l42, 8u32, l41)?;
                                    l43 = l42;
                                    l44 = l6;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                                    l45 = s_i32_0;
                                    ops::i32_store(vm, 0, l45, 0u32, l43)?;
                                    ops::i32_store(vm, 0, l45, 4u32, l44)?;
                                    l46 = l45;
                                    vm.set_mapped_i32(g_map, 0usize, l4)?;
                                    return Ok(l46);
                                } else {
                                }
                            }
                            s_i32_0 = ops::i32_load(vm, 0, l37, 8u32)?;
                            l6 = s_i32_0;
                        } else {
                        }
                    }
                    l47 = 1116333i64;
                    l48 = 0i64;
                    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l49 = s_i32_3;
                    ops::i64_store(vm, 0, l49, 0u32, l47)?;
                    ops::i64_store(vm, 0, l49, 8u32, l48)?;
                    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 6usize, l5, l6, l2, l49, host)?;
                    l50 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l50, 0u32)?;
                    l5 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l50, 4u32)?;
                    'blk_11: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l51 = l5;
                            l52 = 0i32;
                            s_i32_0 = ops::i32_load(vm, 0, l50, 12u32)?;
                            l53 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                            l54 = s_i32_0;
                            ops::i32_store(vm, 0, l54, 0u32, l51)?;
                            ops::i32_store8(vm, 0, l54, 4u32, l52)?;
                            ops::i32_store(vm, 0, l54, 8u32, l53)?;
                            l55 = l54;
                            l56 = l6;
                            vm.deduct_1(host)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                            l57 = s_i32_0;
                            ops::i32_store(vm, 0, l57, 0u32, l55)?;
                            ops::i32_store(vm, 0, l57, 4u32, l56)?;
                            l58 = l57;
                            vm.set_mapped_i32(g_map, 0usize, l4)?;
                            return Ok(l58);
                        } else {
                        }
                    }
                    s_i32_0 = ops::i32_load(vm, 0, l50, 8u32)?;
                    l36 = s_i32_0;
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l36, 4u32)?;
            'blk_12: {
                if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 7usize, l5, l1, l36, l6, host)?;
                    l59 = s_i32_0;
                    l60 = l59;
                    l61 = l6;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                    l62 = s_i32_0;
                    vm.deduct_1(host)?;
                    ops::i32_store(vm, 0, l62, 0u32, l60)?;
                    ops::i32_store(vm, 0, l62, 4u32, l61)?;
                    l63 = l62;
                    vm.set_mapped_i32(g_map, 0usize, l4)?;
                    return Ok(l63);
                } else {
                }
            }
        } else {
        }
    }
    l64 = 1114112i64;
    l65 = 0i64;
    s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l66 = s_i32_4;
    ops::i64_store(vm, 0, l66, 0u32, l64)?;
    vm.deduct_1(host)?;
    ops::i64_store(vm, 0, l66, 8u32, l65)?;
    s_i32_6 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l67 = s_i32_6;
    ops::i32_store(vm, 0, l67, 0u32, ops::i32_add(l67, 16i32))?;
    ops::i32_store(vm, 0, l67, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l67, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l67, 12u32, 1i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_i64_i32_i32_i64_i32_ret_i32(vm, c_map, 8usize, l5, l1, 0i64, 0i32, l66, 0i64, l67, host)?;
    l68 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l68, 0u32)?;
    l5 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l68, 4u32)?;
    'blk_13: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l69 = l5;
            l70 = 0i32;
            s_i32_0 = ops::i32_load(vm, 0, l68, 24u32)?;
            l71 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
            l72 = s_i32_0;
            ops::i32_store(vm, 0, l72, 0u32, l69)?;
            ops::i32_store8(vm, 0, l72, 4u32, l70)?;
            ops::i32_store(vm, 0, l72, 8u32, l71)?;
            l73 = l72;
            l74 = l6;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
            l75 = s_i32_0;
            ops::i32_store(vm, 0, l75, 0u32, l73)?;
            ops::i32_store(vm, 0, l75, 4u32, l74)?;
            l76 = l75;
            vm.set_mapped_i32(g_map, 0usize, l4)?;
            return Ok(l76);
        } else {
        }
    }
    l77 = l5;
    l78 = 1i32;
    s_i32_0 = ops::i32_load(vm, 0, l68, 8u32)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_0, host)?;
    l79 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
    l80 = s_i32_0;
    ops::i32_store(vm, 0, l80, 0u32, l77)?;
    ops::i32_store8(vm, 0, l80, 4u32, l78)?;
    ops::i32_store(vm, 0, l80, 8u32, l79)?;
    l81 = l80;
    l82 = l6;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
    l83 = s_i32_0;
    ops::i32_store(vm, 0, l83, 0u32, l81)?;
    ops::i32_store(vm, 0, l83, 4u32, l82)?;
    l84 = l83;
    vm.set_mapped_i32(g_map, 0usize, l4)?;
    return Ok(l84);
    }

    #[inline(never)]
    pub fn f_4484e7643202_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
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
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l0, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
    l2 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l2, 0u32)?;
    'blk_1: {
        if ops::i32_eq(s_i32_0, 0i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l2, 4u32)?;
            l3 = s_i32_0;
            l4 = l3;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            let __t0 = l4;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 3usize, __t0);
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l2, 8u32)?;
            l5 = s_i32_0;
            l6 = l5;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            let __t1 = l6;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 3usize, __t1);
        }
    }
    return Err(WasmTrap::Unreachable);
    }

    #[inline(never)]
    pub fn f_4484e7643202(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_4484e7643202_step(vm, dispatch, g_map, c_map, p0, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_882a8217dc74_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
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
    let mut l18: i64 = 0i64;
    let mut l19: i64 = 0i64;
    let mut l20: i32 = 0i32;
    let mut l21: i32 = 0i32;
    let mut l22: i64 = 0i64;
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
    let mut l108: i64 = 0i64;
    let mut l109: i64 = 0i64;
    let mut l110: i32 = 0i32;
    let mut l111: i32 = 0i32;
    let mut l112: i32 = 0i32;
    let mut l113: i32 = 0i32;
    let mut l114: i32 = 0i32;
    let mut l115: i32 = 0i32;
    let mut l116: i32 = 0i32;
    let mut l117: i64 = 0i64;
    let mut l118: i64 = 0i64;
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
    let mut l135: i64 = 0i64;
    let mut l136: i64 = 0i64;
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
    let mut l154: i64 = 0i64;
    let mut l155: i64 = 0i64;
    let mut l156: i32 = 0i32;
    let mut l157: i64 = 0i64;
    let mut l158: i64 = 0i64;
    let mut l159: i32 = 0i32;
    let mut l160: i64 = 0i64;
    let mut l161: i64 = 0i64;
    let mut l162: i32 = 0i32;
    let mut l163: i64 = 0i64;
    let mut l164: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 1usize, host)?;
    l2 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l2, l0, host)?;
    l3 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l3, 0u32)?;
    l2 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l3, 4u32)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l4 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l5 = s_i32_0;
            ops::i32_store(vm, 0, l5, 0u32, ops::i32_add(l5, 16i32))?;
            ops::i32_store(vm, 0, l5, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l5, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l5, 12u32, 1i32)?;
            l6 = l5;
            s_i32_0 = ops::i32_load(vm, 0, l3, 8u32)?;
            l7 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l8 = s_i32_0;
            ops::i32_store(vm, 0, l8, 0u32, l4)?;
            ops::i32_store(vm, 0, l8, 4u32, l6)?;
            ops::i32_store(vm, 0, l8, 8u32, l7)?;
            l9 = l8;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l9));
        } else {
        }
    }
    s_i32_1 = ops::i32_load(vm, 0, l3, 8u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l2, s_i32_1, host)?;
    l10 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l10, 0u32)?;
    l2 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l10, 4u32)?;
    'blk_2: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l11 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l12 = s_i32_0;
            ops::i32_store(vm, 0, l12, 0u32, ops::i32_add(l12, 16i32))?;
            ops::i32_store(vm, 0, l12, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l12, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l12, 12u32, 1i32)?;
            l13 = l12;
            s_i32_0 = ops::i32_load(vm, 0, l10, 8u32)?;
            l14 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l15 = s_i32_0;
            ops::i32_store(vm, 0, l15, 0u32, l11)?;
            ops::i32_store(vm, 0, l15, 4u32, l13)?;
            ops::i32_store(vm, 0, l15, 8u32, l14)?;
            l16 = l15;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l16));
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l10, 8u32)?;
    l17 = s_i32_0;
    l18 = 1114112i64;
    l19 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l20 = s_i32_2;
    ops::i64_store(vm, 0, l20, 0u32, l18)?;
    ops::i64_store(vm, 0, l20, 8u32, l19)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 5usize, l17, 0i64, l20, host)?;
    l21 = s_i32_0;
    l22 = 1116039i64;
    l23 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l24 = s_i32_1;
    ops::i64_store(vm, 0, l24, 0u32, l22)?;
    ops::i64_store(vm, 0, l24, 8u32, l23)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l21, l24, host)?;
    'blk_3: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l17, host)?;
        }
    }
    'blk_4: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l2, l17, host)?;
            l25 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l25, 4u32)?;
            'blk_5: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l26 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l27 = s_i32_0;
                    ops::i32_store(vm, 0, l27, 0u32, ops::i32_add(l27, 16i32))?;
                    ops::i32_store(vm, 0, l27, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l27, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l27, 12u32, 1i32)?;
                    l28 = l27;
                    s_i32_0 = ops::i32_load(vm, 0, l25, 8u32)?;
                    l29 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                    l30 = s_i32_0;
                    ops::i32_store(vm, 0, l30, 0u32, l26)?;
                    ops::i32_store(vm, 0, l30, 4u32, l28)?;
                    ops::i32_store(vm, 0, l30, 8u32, l29)?;
                    l31 = l30;
                    vm.set_mapped_i32(g_map, 0usize, l1)?;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l31));
                } else {
                }
            }
            l32 = 0i32;
            s_i32_0 = ops::i32_load(vm, 0, l25, 8u32)?;
            l33 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l34 = s_i32_0;
            ops::i32_store(vm, 0, l34, 0u32, ops::i32_add(l34, 16i32))?;
            ops::i32_store(vm, 0, l34, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l34, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l34, 12u32, 1i32)?;
            l35 = l34;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l36 = s_i32_0;
            ops::i32_store(vm, 0, l36, 0u32, l32)?;
            ops::i32_store(vm, 0, l36, 4u32, l33)?;
            ops::i32_store(vm, 0, l36, 8u32, l35)?;
            l37 = l36;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l37));
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l17, 4u32)?;
    'blk_6: {
        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 1i64) != 0 {
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l2, l21, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, s_i32_0, host)?;
            l38 = s_i32_0;
            vm.deduct_1(host)?;
            s_i32_0 = ops::i32_load(vm, 0, l38, 0u32)?;
            l2 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l38, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, s_i32_0, 2i32, host)?;
            'blk_7: {
                if s_i32_0 != 0 {
                    l39 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l40 = s_i32_0;
                    ops::i32_store(vm, 0, l40, 0u32, ops::i32_add(l40, 16i32))?;
                    ops::i32_store(vm, 0, l40, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l40, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l40, 12u32, 1i32)?;
                    l41 = l40;
                    s_i32_0 = ops::i32_load(vm, 0, l38, 8u32)?;
                    l42 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                    l43 = s_i32_0;
                    ops::i32_store(vm, 0, l43, 0u32, l39)?;
                    ops::i32_store(vm, 0, l43, 4u32, l41)?;
                    ops::i32_store(vm, 0, l43, 8u32, l42)?;
                    l44 = l43;
                    vm.set_mapped_i32(g_map, 0usize, l1)?;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l44));
                } else {
                }
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, l38, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, s_i32_0, 1i32, host)?;
            'blk_8: {
                if s_i32_0 != 0 {
                    s_i32_1 = ops::i32_load(vm, 0, l38, 8u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l2, s_i32_1, host)?;
                    l45 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l45, 4u32)?;
                    'blk_9: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l46 = 1i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l47 = s_i32_0;
                            ops::i32_store(vm, 0, l47, 0u32, ops::i32_add(l47, 16i32))?;
                            ops::i32_store(vm, 0, l47, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l47, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l47, 12u32, 1i32)?;
                            l48 = l47;
                            s_i32_0 = ops::i32_load(vm, 0, l45, 8u32)?;
                            l49 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                            l50 = s_i32_0;
                            ops::i32_store(vm, 0, l50, 0u32, l46)?;
                            ops::i32_store(vm, 0, l50, 4u32, l48)?;
                            ops::i32_store(vm, 0, l50, 8u32, l49)?;
                            l51 = l50;
                            vm.set_mapped_i32(g_map, 0usize, l1)?;
                            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l51));
                        } else {
                        }
                    }
                    l52 = 0i32;
                    s_i32_0 = ops::i32_load(vm, 0, l45, 8u32)?;
                    l53 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l54 = s_i32_0;
                    ops::i32_store(vm, 0, l54, 0u32, ops::i32_add(l54, 16i32))?;
                    ops::i32_store(vm, 0, l54, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l54, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l54, 12u32, 1i32)?;
                    l55 = l54;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                    l56 = s_i32_0;
                    ops::i32_store(vm, 0, l56, 0u32, l52)?;
                    ops::i32_store(vm, 0, l56, 4u32, l53)?;
                    ops::i32_store(vm, 0, l56, 8u32, l55)?;
                    l57 = l56;
                    vm.set_mapped_i32(g_map, 0usize, l1)?;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l57));
                } else {
                }
            }
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, l2, l21, host)?;
    l58 = s_i32_0;
    vm.deduct_1(host)?;
    s_i32_0 = ops::i32_load(vm, 0, l58, 0u32)?;
    l2 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l58, 4u32)?;
    'blk_10: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l59 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l60 = s_i32_0;
            ops::i32_store(vm, 0, l60, 0u32, ops::i32_add(l60, 16i32))?;
            ops::i32_store(vm, 0, l60, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l60, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l60, 12u32, 1i32)?;
            l61 = l60;
            s_i32_0 = ops::i32_load(vm, 0, l58, 12u32)?;
            l62 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l63 = s_i32_0;
            ops::i32_store(vm, 0, l63, 0u32, l59)?;
            ops::i32_store(vm, 0, l63, 4u32, l61)?;
            ops::i32_store(vm, 0, l63, 8u32, l62)?;
            l64 = l63;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l64));
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l58, 8u32)?;
    l65 = s_i32_0;
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, l65, s_i32_1, host)?;
    'blk_11: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l2, l17, host)?;
            l66 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l66, 4u32)?;
            'blk_12: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l67 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l68 = s_i32_0;
                    ops::i32_store(vm, 0, l68, 0u32, ops::i32_add(l68, 16i32))?;
                    ops::i32_store(vm, 0, l68, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l68, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l68, 12u32, 1i32)?;
                    l69 = l68;
                    s_i32_0 = ops::i32_load(vm, 0, l66, 8u32)?;
                    l70 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                    l71 = s_i32_0;
                    ops::i32_store(vm, 0, l71, 0u32, l67)?;
                    ops::i32_store(vm, 0, l71, 4u32, l69)?;
                    ops::i32_store(vm, 0, l71, 8u32, l70)?;
                    l72 = l71;
                    vm.set_mapped_i32(g_map, 0usize, l1)?;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l72));
                } else {
                }
            }
            l73 = 0i32;
            s_i32_0 = ops::i32_load(vm, 0, l66, 8u32)?;
            l74 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l75 = s_i32_0;
            ops::i32_store(vm, 0, l75, 0u32, ops::i32_add(l75, 16i32))?;
            ops::i32_store(vm, 0, l75, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l75, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l75, 12u32, 1i32)?;
            l76 = l75;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l77 = s_i32_0;
            ops::i32_store(vm, 0, l77, 0u32, l73)?;
            ops::i32_store(vm, 0, l77, 4u32, l74)?;
            ops::i32_store(vm, 0, l77, 8u32, l76)?;
            l78 = l77;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l78));
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, l2, host)?;
    l79 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l79, 0u32)?;
    l2 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l79, 4u32)?;
    'blk_13: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l80 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l81 = s_i32_0;
            ops::i32_store(vm, 0, l81, 0u32, ops::i32_add(l81, 16i32))?;
            ops::i32_store(vm, 0, l81, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l81, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l81, 12u32, 1i32)?;
            l82 = l81;
            s_i32_0 = ops::i32_load(vm, 0, l79, 12u32)?;
            l83 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l84 = s_i32_0;
            ops::i32_store(vm, 0, l84, 0u32, l80)?;
            ops::i32_store(vm, 0, l84, 4u32, l82)?;
            ops::i32_store(vm, 0, l84, 8u32, l83)?;
            l85 = l84;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l85));
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l79, 8u32)?;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
    'blk_14: {
        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 56i32, host)?;
            l86 = s_i32_0;
            ops::i32_store(vm, 0, l86, 0u32, ops::i32_add(l86, 16i32))?;
            ops::i32_store(vm, 0, l86, 4u32, 40i32)?;
            ops::i32_store(vm, 0, l86, 8u32, 40i32)?;
            ops::i32_store(vm, 0, l86, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l86, 16u32, 4932693271981748035i64)?;
            ops::i64_store(vm, 0, l86, 24u32, 6081951220957991779i64)?;
            ops::i64_store(vm, 0, l86, 32u32, 7309940799635019631i64)?;
            ops::i64_store(vm, 0, l86, 40u32, 6998720700482155889i64)?;
            ops::i64_store(vm, 0, l86, 48u32, 8101242550510120480i64)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 29i32, host)?;
            l87 = s_i32_1;
            ops::i32_store(vm, 0, l87, 0u32, ops::i32_add(l87, 16i32))?;
            ops::i32_store(vm, 0, l87, 4u32, 13i32)?;
            ops::i32_store(vm, 0, l87, 8u32, 13i32)?;
            ops::i32_store(vm, 0, l87, 12u32, 1i32)?;
            vm.deduct_1(host)?;
            ops::i64_store(vm, 0, l87, 16u32, 7310595060052031860i64)?;
            ops::i32_store8(vm, 0, l87, 24u32, 109i32)?;
            ops::i32_store8(vm, 0, l87, 25u32, 32i32)?;
            ops::i32_store8(vm, 0, l87, 26u32, 103i32)?;
            ops::i32_store8(vm, 0, l87, 27u32, 114i32)?;
            ops::i32_store8(vm, 0, l87, 28u32, 97i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 15usize, l86, l87, host)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 27i32, host)?;
            l88 = s_i32_1;
            ops::i32_store(vm, 0, l88, 0u32, ops::i32_add(l88, 16i32))?;
            ops::i32_store(vm, 0, l88, 4u32, 11i32)?;
            ops::i32_store(vm, 0, l88, 8u32, 11i32)?;
            ops::i32_store(vm, 0, l88, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l88, 16u32, 8318255638759106672i64)?;
            ops::i32_store8(vm, 0, l88, 24u32, 104i32)?;
            ops::i32_store8(vm, 0, l88, 25u32, 111i32)?;
            ops::i32_store8(vm, 0, l88, 26u32, 116i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 15usize, s_i32_0, l88, host)?;
            l89 = s_i32_0;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            let __t0 = l89;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 16usize, __t0);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l91 = s_i32_0;
    ops::i32_store(vm, 0, l91, 0u32, ops::i32_add(l91, 16i32))?;
    ops::i32_store(vm, 0, l91, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l91, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l91, 12u32, 1i32)?;
    l90 = l91;
    l92 = 1116304i64;
    l93 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l94 = s_i32_1;
    ops::i64_store(vm, 0, l94, 0u32, l92)?;
    ops::i64_store(vm, 0, l94, 8u32, l93)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, l65, l94, host)?;
    'blk_15: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 17usize, l2, l17, l90, host)?;
            l95 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l95, 0u32)?;
            l96 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l96, 4u32)?;
            'blk_16: {
                if s_i32_0 != 0 {
                    l97 = 0i32;
                    vm.deduct_1(host)?;
                    s_i32_0 = ops::i32_load(vm, 0, l96, 8u32)?;
                    l98 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l99 = s_i32_0;
                    ops::i32_store(vm, 0, l99, 0u32, ops::i32_add(l99, 16i32))?;
                    ops::i32_store(vm, 0, l99, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l99, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l99, 12u32, 1i32)?;
                    l100 = l99;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                    l101 = s_i32_0;
                    ops::i32_store(vm, 0, l101, 0u32, l97)?;
                    ops::i32_store(vm, 0, l101, 4u32, l98)?;
                    ops::i32_store(vm, 0, l101, 8u32, l100)?;
                    s_i32_0 = l101;
                } else {
                    l102 = 1i32;
                    vm.deduct_1(host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l103 = s_i32_0;
                    ops::i32_store(vm, 0, l103, 0u32, ops::i32_add(l103, 16i32))?;
                    ops::i32_store(vm, 0, l103, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l103, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l103, 12u32, 1i32)?;
                    l104 = l103;
                    s_i32_0 = ops::i32_load(vm, 0, l96, 8u32)?;
                    l105 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                    l106 = s_i32_0;
                    ops::i32_store(vm, 0, l106, 0u32, l102)?;
                    ops::i32_store(vm, 0, l106, 4u32, l104)?;
                    ops::i32_store(vm, 0, l106, 8u32, l105)?;
                    s_i32_0 = l106;
                }
            }
            l107 = s_i32_0;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l107));
        } else {
        }
    }
    l108 = 1116333i64;
    l109 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l110 = s_i32_1;
    ops::i64_store(vm, 0, l110, 0u32, l108)?;
    ops::i64_store(vm, 0, l110, 8u32, l109)?;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, l65, l110, host)?;
    'blk_17: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l111 = 0i32;
            l112 = l65;
            s_i32_0 = ops::i32_load(vm, 0, l112, 0u32)?;
            l113 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l112, 4u32)?;
            l114 = s_i32_0;
            l115 = 0i32;
            'blk_18: {
                'blk_19: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l115, l114) != 0 {
                        break 'blk_18;
                    }
                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l113, ops::i32_mul(l115, 4i32)), 0u32)?;
                    l116 = s_i32_0;
                    'blk_20: {
                        s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 18usize, l116, s_i32_1, host)?;
                        'blk_21: {
                            if s_i32_0 != 0 {
                                l111 = 1i32;
                            } else {
                            }
                        }
                    }
                    l115 = ops::i32_add(l115, 1i32);
                    continue 'blk_19;
                    break 'blk_19;
                }
            }
            'blk_22: {
                if l111 != 0 {
                    l117 = 1116039i64;
                    l118 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l119 = s_i32_2;
                    ops::i64_store(vm, 0, l119, 0u32, l117)?;
                    ops::i64_store(vm, 0, l119, 8u32, l118)?;
                    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 19usize, l2, l65, l119, host)?;
                    l120 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l120, 0u32)?;
                    l2 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l120, 4u32)?;
                    'blk_23: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l121 = 1i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l122 = s_i32_0;
                            ops::i32_store(vm, 0, l122, 0u32, ops::i32_add(l122, 16i32))?;
                            ops::i32_store(vm, 0, l122, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l122, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l122, 12u32, 1i32)?;
                            l123 = l122;
                            s_i32_0 = ops::i32_load(vm, 0, l120, 12u32)?;
                            l124 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                            l125 = s_i32_0;
                            ops::i32_store(vm, 0, l125, 0u32, l121)?;
                            ops::i32_store(vm, 0, l125, 4u32, l123)?;
                            ops::i32_store(vm, 0, l125, 8u32, l124)?;
                            l126 = l125;
                            vm.set_mapped_i32(g_map, 0usize, l1)?;
                            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l126));
                        } else {
                        }
                    }
                    s_i32_0 = ops::i32_load(vm, 0, l120, 8u32)?;
                    l127 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l127, 4u32)?;
                    'blk_24: {
                        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 20usize, l2, host)?;
                            l128 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l128, 0u32)?;
                            l2 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l128, 4u32)?;
                            'blk_25: {
                                if ops::i32_eqz(s_i32_0) != 0 {
                                    l129 = 1i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l130 = s_i32_0;
                                    ops::i32_store(vm, 0, l130, 0u32, ops::i32_add(l130, 16i32))?;
                                    ops::i32_store(vm, 0, l130, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l130, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l130, 12u32, 1i32)?;
                                    l131 = l130;
                                    s_i32_0 = ops::i32_load(vm, 0, l128, 12u32)?;
                                    l132 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                                    l133 = s_i32_0;
                                    ops::i32_store(vm, 0, l133, 0u32, l129)?;
                                    ops::i32_store(vm, 0, l133, 4u32, l131)?;
                                    ops::i32_store(vm, 0, l133, 8u32, l132)?;
                                    l134 = l133;
                                    vm.set_mapped_i32(g_map, 0usize, l1)?;
                                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l134));
                                } else {
                                }
                            }
                            s_i32_0 = ops::i32_load(vm, 0, l128, 8u32)?;
                            l90 = s_i32_0;
                            l135 = 1116039i64;
                            l136 = 0i64;
                            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l137 = s_i32_3;
                            ops::i64_store(vm, 0, l137, 0u32, l135)?;
                            ops::i64_store(vm, 0, l137, 8u32, l136)?;
                            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 21usize, l2, l90, l65, l137, host)?;
                            l138 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l138, 0u32)?;
                            l2 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l138, 4u32)?;
                            'blk_26: {
                                if ops::i32_eqz(s_i32_0) != 0 {
                                    l139 = 1i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l140 = s_i32_0;
                                    ops::i32_store(vm, 0, l140, 0u32, ops::i32_add(l140, 16i32))?;
                                    ops::i32_store(vm, 0, l140, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l140, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l140, 12u32, 1i32)?;
                                    l141 = l140;
                                    s_i32_0 = ops::i32_load(vm, 0, l138, 12u32)?;
                                    l142 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                                    l143 = s_i32_0;
                                    ops::i32_store(vm, 0, l143, 0u32, l139)?;
                                    ops::i32_store(vm, 0, l143, 4u32, l141)?;
                                    ops::i32_store(vm, 0, l143, 8u32, l142)?;
                                    l144 = l143;
                                    vm.set_mapped_i32(g_map, 0usize, l1)?;
                                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l144));
                                } else {
                                }
                            }
                            s_i32_0 = ops::i32_load(vm, 0, l138, 8u32)?;
                            l127 = s_i32_0;
                        } else {
                        }
                    }
                    s_i32_0 = ops::i32_load(vm, 0, l127, 4u32)?;
                    'blk_27: {
                        if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 22usize, l2, l17, l127, l90, host)?;
                            l145 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l145, 0u32)?;
                            l2 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l145, 4u32)?;
                            'blk_28: {
                                if ops::i32_eqz(s_i32_0) != 0 {
                                    l146 = 1i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l147 = s_i32_0;
                                    ops::i32_store(vm, 0, l147, 0u32, ops::i32_add(l147, 16i32))?;
                                    ops::i32_store(vm, 0, l147, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l147, 8u32, 0i32)?;
                                    vm.deduct_1(host)?;
                                    ops::i32_store(vm, 0, l147, 12u32, 1i32)?;
                                    l148 = l147;
                                    s_i32_0 = ops::i32_load(vm, 0, l145, 8u32)?;
                                    l149 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                                    l150 = s_i32_0;
                                    ops::i32_store(vm, 0, l150, 0u32, l146)?;
                                    ops::i32_store(vm, 0, l150, 4u32, l148)?;
                                    ops::i32_store(vm, 0, l150, 8u32, l149)?;
                                    l151 = l150;
                                    vm.set_mapped_i32(g_map, 0usize, l1)?;
                                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l151));
                                } else {
                                }
                            }
                            s_i32_0 = ops::i32_load(vm, 0, l145, 8u32)?;
                            l152 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l152, 4u32)?;
                            l153 = ops::i64_extend_i32_u(s_i32_0);
                            'blk_29: {
                                if ops::i64_ge_u(l153, 2i64) != 0 {
                                    l154 = 1114112i64;
                                    vm.deduct_1(host)?;
                                    l155 = 0i64;
                                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l156 = s_i32_2;
                                    ops::i64_store(vm, 0, l156, 0u32, l154)?;
                                    ops::i64_store(vm, 0, l156, 8u32, l155)?;
                                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 5usize, l152, 0i64, l156, host)?;
                                    l157 = 1116039i64;
                                    l158 = 0i64;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l159 = s_i32_1;
                                    ops::i64_store(vm, 0, l159, 0u32, l157)?;
                                    ops::i64_store(vm, 0, l159, 8u32, l158)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, s_i32_0, l159, host)?;
                                    'blk_30: {
                                        if s_i32_0 != 0 {
                                            l160 = 1114112i64;
                                            l161 = 0i64;
                                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l162 = s_i32_2;
                                            ops::i64_store(vm, 0, l162, 0u32, l160)?;
                                            ops::i64_store(vm, 0, l162, 8u32, l161)?;
                                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 5usize, l152, ops::i64_sub(l153, 1i64), l162, host)?;
                                            l163 = 1116040i64;
                                            l164 = 0i64;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                            l165 = s_i32_1;
                                            ops::i64_store(vm, 0, l165, 0u32, l163)?;
                                            ops::i64_store(vm, 0, l165, 8u32, l164)?;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, s_i32_0, l165, host)?;
                                        } else {
                                            s_i32_0 = 0i32;
                                        }
                                    }
                                } else {
                                    s_i32_0 = 0i32;
                                }
                            }
                            'blk_31: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l152, host)?;
                                }
                            }
                            l166 = s_i32_0;
                            vm.deduct_1(host)?;
                            'blk_32: {
                                if ops::i32_eqz(l166) != 0 {
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 36i32, host)?;
                                    l167 = s_i32_0;
                                    ops::i32_store(vm, 0, l167, 0u32, ops::i32_add(l167, 16i32))?;
                                    ops::i32_store(vm, 0, l167, 4u32, 20i32)?;
                                    ops::i32_store(vm, 0, l167, 8u32, 20i32)?;
                                    ops::i32_store(vm, 0, l167, 12u32, 1i32)?;
                                    ops::i64_store(vm, 0, l167, 16u32, 7310593875233369923i64)?;
                                    ops::i64_store(vm, 0, l167, 24u32, 2336921123735937138i64)?;
                                    ops::i32_store8(vm, 0, l167, 32u32, 100i32)?;
                                    ops::i32_store8(vm, 0, l167, 33u32, 105i32)?;
                                    ops::i32_store8(vm, 0, l167, 34u32, 100i32)?;
                                    ops::i32_store8(vm, 0, l167, 35u32, 32i32)?;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 33i32, host)?;
                                    l168 = s_i32_1;
                                    ops::i32_store(vm, 0, l168, 0u32, ops::i32_add(l168, 16i32))?;
                                    ops::i32_store(vm, 0, l168, 4u32, 17i32)?;
                                    ops::i32_store(vm, 0, l168, 8u32, 17i32)?;
                                    ops::i32_store(vm, 0, l168, 12u32, 1i32)?;
                                    ops::i64_store(vm, 0, l168, 16u32, 8388356062057885550i64)?;
                                    ops::i64_store(vm, 0, l168, 24u32, 7235433442196873504i64)?;
                                    ops::i32_store8(vm, 0, l168, 32u32, 32i32)?;
                                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 31i32, host)?;
                                    l169 = s_i32_2;
                                    ops::i32_store(vm, 0, l169, 0u32, ops::i32_add(l169, 16i32))?;
                                    ops::i32_store(vm, 0, l169, 4u32, 15i32)?;
                                    ops::i32_store(vm, 0, l169, 8u32, 15i32)?;
                                    ops::i32_store(vm, 0, l169, 12u32, 1i32)?;
                                    ops::i64_store(vm, 0, l169, 16u32, 2327608122520986436i64)?;
                                    ops::i32_store8(vm, 0, l169, 24u32, 112i32)?;
                                    ops::i32_store8(vm, 0, l169, 25u32, 114i32)?;
                                    ops::i32_store8(vm, 0, l169, 26u32, 111i32)?;
                                    ops::i32_store8(vm, 0, l169, 27u32, 103i32)?;
                                    ops::i32_store8(vm, 0, l169, 28u32, 114i32)?;
                                    ops::i32_store8(vm, 0, l169, 29u32, 97i32)?;
                                    ops::i32_store8(vm, 0, l169, 30u32, 109i32)?;
                                    s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 15usize, l168, l169, host)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 15usize, l167, s_i32_1, host)?;
                                    l170 = s_i32_0;
                                    vm.set_mapped_i32(g_map, 0usize, l1)?;
                                    let __t1 = l170;
                                    return dispatch.tail_step_p_i32_ret_i32(c_map, 16usize, __t1);
                                } else {
                                }
                            }
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l2, l152, host)?;
                            l171 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l171, 4u32)?;
                            'blk_33: {
                                if s_i32_0 != 0 {
                                    l172 = 0i32;
                                    s_i32_0 = ops::i32_load(vm, 0, l171, 8u32)?;
                                    l173 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l174 = s_i32_0;
                                    ops::i32_store(vm, 0, l174, 0u32, ops::i32_add(l174, 16i32))?;
                                    ops::i32_store(vm, 0, l174, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l174, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l174, 12u32, 1i32)?;
                                    l175 = l174;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                                    l176 = s_i32_0;
                                    ops::i32_store(vm, 0, l176, 0u32, l172)?;
                                    ops::i32_store(vm, 0, l176, 4u32, l173)?;
                                    ops::i32_store(vm, 0, l176, 8u32, l175)?;
                                    s_i32_0 = l176;
                                } else {
                                    l177 = 1i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l178 = s_i32_0;
                                    ops::i32_store(vm, 0, l178, 0u32, ops::i32_add(l178, 16i32))?;
                                    ops::i32_store(vm, 0, l178, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l178, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l178, 12u32, 1i32)?;
                                    l179 = l178;
                                    s_i32_0 = ops::i32_load(vm, 0, l171, 8u32)?;
                                    l180 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                                    l181 = s_i32_0;
                                    ops::i32_store(vm, 0, l181, 0u32, l177)?;
                                    ops::i32_store(vm, 0, l181, 4u32, l179)?;
                                    ops::i32_store(vm, 0, l181, 8u32, l180)?;
                                    s_i32_0 = l181;
                                }
                            }
                            l182 = s_i32_0;
                            vm.set_mapped_i32(g_map, 0usize, l1)?;
                            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l182));
                        } else {
                        }
                    }
                } else {
                }
            }
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 23usize, l2, l17, l65, l90, host)?;
    l183 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l183, 0u32)?;
    l184 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l183, 4u32)?;
    l90 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l184, 0u32)?;
    l2 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l184, 4u32)?;
    'blk_34: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l185 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l186 = s_i32_0;
            ops::i32_store(vm, 0, l186, 0u32, ops::i32_add(l186, 16i32))?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l186, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l186, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l186, 12u32, 1i32)?;
            l187 = l186;
            s_i32_0 = ops::i32_load(vm, 0, l184, 8u32)?;
            l188 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l189 = s_i32_0;
            ops::i32_store(vm, 0, l189, 0u32, l185)?;
            ops::i32_store(vm, 0, l189, 4u32, l187)?;
            ops::i32_store(vm, 0, l189, 8u32, l188)?;
            l190 = l189;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l190));
        } else {
        }
    }
    s_i32_1 = ops::i32_load(vm, 0, l184, 8u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 24usize, l2, s_i32_1, l90, host)?;
    l191 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l191, 0u32)?;
    l192 = s_i32_0;
    vm.deduct_1(host)?;
    s_i32_0 = ops::i32_load(vm, 0, l191, 4u32)?;
    l90 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l192, 0u32)?;
    l2 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l192, 4u32)?;
    'blk_35: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l193 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l194 = s_i32_0;
            ops::i32_store(vm, 0, l194, 0u32, ops::i32_add(l194, 16i32))?;
            ops::i32_store(vm, 0, l194, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l194, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l194, 12u32, 1i32)?;
            l195 = l194;
            s_i32_0 = ops::i32_load(vm, 0, l192, 8u32)?;
            l196 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l197 = s_i32_0;
            ops::i32_store(vm, 0, l197, 0u32, l193)?;
            ops::i32_store(vm, 0, l197, 4u32, l195)?;
            ops::i32_store(vm, 0, l197, 8u32, l196)?;
            l198 = l197;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l198));
        } else {
        }
    }
    s_i32_1 = ops::i32_load(vm, 0, l192, 8u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 17usize, l2, s_i32_1, l90, host)?;
    l199 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l199, 0u32)?;
    l200 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l200, 4u32)?;
    'blk_36: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l201 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l202 = s_i32_0;
            ops::i32_store(vm, 0, l202, 0u32, ops::i32_add(l202, 16i32))?;
            ops::i32_store(vm, 0, l202, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l202, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l202, 12u32, 1i32)?;
            l203 = l202;
            s_i32_0 = ops::i32_load(vm, 0, l200, 8u32)?;
            l204 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l205 = s_i32_0;
            ops::i32_store(vm, 0, l205, 0u32, l201)?;
            ops::i32_store(vm, 0, l205, 4u32, l203)?;
            ops::i32_store(vm, 0, l205, 8u32, l204)?;
            l206 = l205;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l206));
        } else {
        }
    }
    l207 = 0i32;
    s_i32_0 = ops::i32_load(vm, 0, l200, 8u32)?;
    l208 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l209 = s_i32_0;
    ops::i32_store(vm, 0, l209, 0u32, ops::i32_add(l209, 16i32))?;
    ops::i32_store(vm, 0, l209, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l209, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l209, 12u32, 1i32)?;
    l210 = l209;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
    l211 = s_i32_0;
    ops::i32_store(vm, 0, l211, 0u32, l207)?;
    ops::i32_store(vm, 0, l211, 4u32, l208)?;
    ops::i32_store(vm, 0, l211, 8u32, l210)?;
    l212 = l211;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l212));
    }

    #[inline(never)]
    pub fn f_882a8217dc74(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_882a8217dc74_step(vm, dispatch, g_map, c_map, p0, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_0718394f7069_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l0, host)?;
    l2 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l2, 0u32)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l2, 4u32)?;
            l3 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l3, host)?;
            l4 = s_i32_0;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            let __t0 = l4;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 3usize, __t0);
        } else {
            s_i32_0 = ops::i32_load8_u(vm, 0, l2, 8u32)?;
            l5 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l6 = s_i32_0;
            ops::i32_store(vm, 0, l6, 0u32, ops::i32_add(l6, 16i32))?;
            ops::i32_store(vm, 0, l6, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l6, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l6, 12u32, 1i32)?;
            s_i32_0 = l6;
        }
    }
    l7 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l7));
    }

    #[inline(never)]
    pub fn f_0718394f7069(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_0718394f7069_step(vm, dispatch, g_map, c_map, p0, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_494cd64e3194(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l4 = s_i32_0;
    ops::i32_store(vm, 0, l4, 0u32, ops::i32_add(l4, 16i32))?;
    ops::i32_store(vm, 0, l4, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l4, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l4, 12u32, 1i32)?;
    l5 = l4;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 20i32, host)?;
    l6 = s_i32_0;
    ops::i32_store(vm, 0, l6, 0u32, ops::i32_add(l6, 16i32))?;
    ops::i32_store(vm, 0, l6, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l6, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l6, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l6, 16u32, l5)?;
    l3 = l6;
    l7 = l1;
    s_i32_0 = ops::i32_load(vm, 0, l7, 0u32)?;
    l8 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l7, 4u32)?;
    l9 = s_i32_0;
    l10 = 0i32;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l10, l9) != 0 {
                break 'blk_1;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l8, ops::i32_mul(l10, 4i32)), 0u32)?;
            l11 = s_i32_0;
            'blk_3: {
                s_i32_0 = ops::i32_load(vm, 0, l11, 4u32)?;
                'blk_4: {
                    if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
                        l12 = s_i32_0;
                        ops::i32_store(vm, 0, l12, 0u32, ops::i32_add(l12, 16i32))?;
                        ops::i32_store(vm, 0, l12, 4u32, 0i32)?;
                        ops::i32_store(vm, 0, l12, 8u32, 0i32)?;
                        ops::i32_store(vm, 0, l12, 12u32, 1i32)?;
                        l13 = l12;
                        vm.set_mapped_i32(g_map, 0usize, l0)?;
                        return Ok(l13);
                    } else {
                    }
                }
                s_i32_0 = ops::i32_load(vm, 0, l3, 4u32)?;
                s_i32_1 = ops::i32_load(vm, 0, l11, 4u32)?;
                s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, ops::i64_mul(ops::i64_extend_i32_u(s_i32_0), ops::i64_extend_i32_u(s_i32_1)), host)?;
                l14 = s_i32_0;
                l15 = l3;
                s_i32_0 = ops::i32_load(vm, 0, l15, 0u32)?;
                l16 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l15, 4u32)?;
                l17 = s_i32_0;
                l18 = 0i32;
                'blk_5: {
                    'blk_6: loop {
                        vm.deduct_1(host)?;
                        if ops::i32_ge_u(l18, l17) != 0 {
                            break 'blk_5;
                        }
                        s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l16, ops::i32_mul(l18, 4i32)), 0u32)?;
                        l19 = s_i32_0;
                        'blk_7: {
                            l20 = l11;
                            s_i32_0 = ops::i32_load(vm, 0, l20, 0u32)?;
                            l21 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l20, 4u32)?;
                            l22 = s_i32_0;
                            l23 = 0i32;
                            'blk_8: {
                                'blk_9: loop {
                                    vm.deduct_1(host)?;
                                    if ops::i32_ge_u(l23, l22) != 0 {
                                        break 'blk_8;
                                    }
                                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l21, ops::i32_mul(l23, 4i32)), 0u32)?;
                                    l24 = s_i32_0;
                                    'blk_10: {
                                        l25 = l24;
                                        s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 20i32, host)?;
                                        l26 = s_i32_2;
                                        ops::i32_store(vm, 0, l26, 0u32, ops::i32_add(l26, 16i32))?;
                                        ops::i32_store(vm, 0, l26, 4u32, 1i32)?;
                                        ops::i32_store(vm, 0, l26, 8u32, 1i32)?;
                                        ops::i32_store(vm, 0, l26, 12u32, 1i32)?;
                                        ops::i32_store(vm, 0, l26, 16u32, l25)?;
                                        s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l19, l26, host)?;
                                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l14, s_i32_1, host)?;
                                    }
                                    l23 = ops::i32_add(l23, 1i32);
                                    continue 'blk_9;
                                    break 'blk_9;
                                }
                            }
                        }
                        l18 = ops::i32_add(l18, 1i32);
                        continue 'blk_6;
                        break 'blk_6;
                    }
                }
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l14, host)?;
                l3 = s_i32_0;
            }
            l10 = ops::i32_add(l10, 1i32);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l27 = l3;
    vm.set_mapped_i32(g_map, 0usize, l0)?;
    return Ok(l27);
    }

    #[inline(never)]
    pub fn f_08c8377fcf43(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    'blk_1: {
        if ops::i32_eq(l0, 584i32) != 0 {
            s_i32_0 = 1i32;
        } else {
            'blk_2: {
                if ops::i32_eq(l0, 586i32) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    'blk_3: {
                        if ops::i32_eq(l0, 610i32) != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_0 = ops::i32_eq(l0, 646i32);
                        }
                    }
                }
            }
        }
    }
    l2 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l2);
    }

    #[inline(never)]
    pub fn f_adc79bf689eb(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    'blk_1: {
        if ops::i32_ge_u(l0, 2221i32) != 0 {
            s_i32_0 = ops::i32_le_u(l0, 2238i32);
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_2: {
        if s_i32_0 != 0 {
            l3 = 1i32;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l3);
        } else {
        }
    }
    'blk_3: {
        if ops::i32_ge_u(l0, 2456i32) != 0 {
            s_i32_0 = ops::i32_le_u(l0, 2459i32);
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_4: {
        if s_i32_0 != 0 {
            l4 = 1i32;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l4);
        } else {
        }
    }
    'blk_5: {
        if ops::i32_ge_u(l0, 2549i32) != 0 {
            s_i32_0 = ops::i32_le_u(l0, 2572i32);
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_6: {
        if s_i32_0 != 0 {
            l5 = 1i32;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l5);
        } else {
        }
    }
    'blk_7: {
        if ops::i32_ge_u(l0, 2609i32) != 0 {
            s_i32_0 = ops::i32_le_u(l0, 2615i32);
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_8: {
        if s_i32_0 != 0 {
            l6 = 1i32;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l6);
        } else {
        }
    }
    'blk_9: {
        if ops::i32_ge_u(l0, 2674i32) != 0 {
            s_i32_0 = ops::i32_le_u(l0, 2679i32);
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_10: {
        if s_i32_0 != 0 {
            l7 = 1i32;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l7);
        } else {
        }
    }
    'blk_11: {
        if ops::i32_eq(l0, 264i32) != 0 {
            s_i32_0 = 1i32;
        } else {
            'blk_12: {
                if ops::i32_eq(l0, 274i32) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = ops::i32_eq(l0, 640i32);
                }
            }
        }
    }
    'blk_13: {
        if s_i32_0 != 0 {
            l8 = 1i32;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l8);
        } else {
        }
    }
    'blk_14: {
        if l1 != 0 {
            s_i32_0 = ops::i32_eq(l0, 260i32);
        } else {
            s_i32_0 = 0i32;
        }
    }
    l9 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l9);
    }

    #[inline(never)]
    pub fn f_36ec8dca3a2e_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i64, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = p3;
    let mut l4: i32 = 0i32;
    let mut l5: i64 = 0i64;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i64 = 0i64;
    let mut l10: i32 = 0i32;
    let mut l11: i64 = 0i64;
    let mut l12: i64 = 0i64;
    let mut l13: i64 = 0i64;
    let mut l14: i64 = 0i64;
    let mut l15: i32 = 0i32;
    let mut l16: i32 = 0i32;
    let mut l17: i64 = 0i64;
    let mut l18: i64 = 0i64;
    let mut l19: i64 = 0i64;
    let mut l20: i32 = 0i32;
    let mut l21: i64 = 0i64;
    let mut l22: i64 = 0i64;
    let mut l23: i64 = 0i64;
    let mut l24: i32 = 0i32;
    let mut l25: i32 = 0i32;
    let mut l26: i64 = 0i64;
    let mut l27: i64 = 0i64;
    let mut l28: i64 = 0i64;
    let mut l29: i32 = 0i32;
    let mut l30: i32 = 0i32;
    let mut l31: i32 = 0i32;
    let mut l32: i64 = 0i64;
    let mut l33: i64 = 0i64;
    let mut l34: i64 = 0i64;
    let mut l35: i32 = 0i32;
    let mut l36: i64 = 0i64;
    let mut l37: i64 = 0i64;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l5 = ops::i64_extend_i32_u(s_i32_0);
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l2, host)?;
    l6 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l3, host)?;
    l7 = s_i32_0;
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    'blk_1: {
        if ops::i32_ne(l7, s_i32_1) != 0 {
            'blk_2: {
                if ops::i32_eq(l6, 260i32) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = ops::i32_eq(l6, 270i32);
                }
            }
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_3: {
        if s_i32_0 != 0 {
            l8 = l0;
            l9 = l1;
            l10 = l7;
            vm.set_mapped_i32(g_map, 0usize, l4)?;
            let __t0 = l8;
            let __t1 = l9;
            let __t2 = l10;
            return dispatch.tail_step_p_i32_i64_i32_ret_i64(c_map, 2usize, __t0, __t1, __t2);
        } else {
        }
    }
    l11 = ops::i64_add(l1, 1i64);
    l12 = 1i64;
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    'blk_4: {
        if ops::i32_ne(l6, s_i32_1) != 0 {
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            s_i32_0 = ops::i32_ne(l7, s_i32_1);
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_5: {
        if s_i32_0 != 0 {
            'blk_6: {
                'blk_7: loop {
                    vm.deduct_1(host)?;
                    'blk_8: {
                        if ops::i64_lt_u(l11, l5) != 0 {
                            s_i32_0 = ops::i64_gt_u(l12, 0i64);
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    if ops::i32_eqz(s_i32_0) != 0 {
                        break 'blk_6;
                    }
                    l13 = 1114112i64;
                    l14 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l15 = s_i32_2;
                    ops::i64_store(vm, 0, l15, 0u32, l13)?;
                    ops::i64_store(vm, 0, l15, 8u32, l14)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l0, l11, l15, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_0, host)?;
                    l16 = s_i32_0;
                    'blk_9: {
                        if ops::i32_eq(l16, 255i32) != 0 {
                            l11 = ops::i64_add(l11, 2i64);
                            'blk_10: {
                                if ops::i64_gt_u(l11, l5) != 0 {
                                    l11 = l5;
                                } else {
                                }
                            }
                            continue 'blk_7;
                        } else {
                        }
                    }
                    'blk_11: {
                        if ops::i32_eq(l16, 2239i32) != 0 {
                            l17 = ops::i64_add(l11, 1i64);
                            'blk_12: {
                                if ops::i64_lt_u(l17, l5) != 0 {
                                    l18 = 1114112i64;
                                    l19 = 0i64;
                                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l20 = s_i32_2;
                                    ops::i64_store(vm, 0, l20, 0u32, l18)?;
                                    ops::i64_store(vm, 0, l20, 8u32, l19)?;
                                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l0, l17, l20, host)?;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_0, host)?;
                                    s_i32_0 = ops::i32_eq(s_i32_0, 255i32);
                                } else {
                                    s_i32_0 = 0i32;
                                }
                            }
                            'blk_13: {
                                if s_i32_0 != 0 {
                                    s_i64_0 = 3i64;
                                } else {
                                    s_i64_0 = 2i64;
                                }
                            }
                            l21 = s_i64_0;
                            l11 = ops::i64_add(l11, l21);
                            'blk_14: {
                                if ops::i64_gt_u(l11, l5) != 0 {
                                    l11 = l5;
                                } else {
                                }
                            }
                            continue 'blk_7;
                        } else {
                        }
                    }
                    'blk_15: {
                        if ops::i32_eq(l16, l6) != 0 {
                            l12 = ops::i64_add(l12, 1i64);
                            l11 = ops::i64_add(l11, 1i64);
                            continue 'blk_7;
                        } else {
                        }
                    }
                    'blk_16: {
                        if ops::i32_eq(l16, l7) != 0 {
                            l12 = ops::i64_sub(l12, 1i64);
                            l11 = ops::i64_add(l11, 1i64);
                            continue 'blk_7;
                        } else {
                        }
                    }
                    'blk_17: {
                        if ops::i32_eq(l16, 203i32) != 0 {
                            l11 = ops::i64_add(l11, 1i64);
                            'blk_18: {
                                'blk_19: loop {
                                    vm.deduct_1(host)?;
                                    if ops::i32_eqz(ops::i64_lt_u(l11, l5)) != 0 {
                                        break 'blk_18;
                                    }
                                    l22 = 1114112i64;
                                    l23 = 0i64;
                                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l24 = s_i32_2;
                                    ops::i64_store(vm, 0, l24, 0u32, l22)?;
                                    ops::i64_store(vm, 0, l24, 8u32, l23)?;
                                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l0, l11, l24, host)?;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_0, host)?;
                                    l25 = s_i32_0;
                                    l11 = ops::i64_add(l11, 1i64);
                                    'blk_20: {
                                        if ops::i32_eq(l25, 204i32) != 0 {
                                            break 'blk_18;
                                        } else {
                                        }
                                    }
                                    continue 'blk_19;
                                    break 'blk_19;
                                }
                            }
                            continue 'blk_7;
                        } else {
                        }
                    }
                    'blk_21: {
                        if ops::i32_eq(l16, 246i32) != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_0 = ops::i32_eq(l16, 247i32);
                        }
                    }
                    'blk_22: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            'blk_23: {
                                if ops::i32_eq(l16, 249i32) != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    s_i32_0 = ops::i32_eq(l16, 250i32);
                                }
                            }
                        }
                    }
                    'blk_24: {
                        if s_i32_0 != 0 {
                            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 5usize, l0, l11, host)?;
                            l11 = s_i64_0;
                            continue 'blk_7;
                        } else {
                        }
                    }
                    'blk_25: {
                        if ops::i32_eq(l16, 260i32) != 0 {
                            s_i64_0 = dispatch.call_p_i32_i64_i32_ret_i64(vm, c_map, 2usize, l0, l11, 261i32, host)?;
                            l11 = s_i64_0;
                            continue 'blk_7;
                        } else {
                        }
                    }
                    'blk_26: {
                        if ops::i32_eq(l16, 270i32) != 0 {
                            s_i64_0 = dispatch.call_p_i32_i64_i32_ret_i64(vm, c_map, 2usize, l0, l11, 271i32, host)?;
                            l11 = s_i64_0;
                            continue 'blk_7;
                        } else {
                        }
                    }
                    l11 = ops::i64_add(l11, 1i64);
                    continue 'blk_7;
                    break 'blk_7;
                }
            }
            l26 = l11;
            vm.set_mapped_i32(g_map, 0usize, l4)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i64::Done(l26));
        } else {
        }
    }
    'blk_27: {
        'blk_28: loop {
            vm.deduct_1(host)?;
            'blk_29: {
                if ops::i64_lt_u(l11, l5) != 0 {
                    s_i32_0 = ops::i64_gt_u(l12, 0i64);
                } else {
                    s_i32_0 = 0i32;
                }
            }
            if ops::i32_eqz(s_i32_0) != 0 {
                break 'blk_27;
            }
            l27 = 1114112i64;
            l28 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l29 = s_i32_2;
            ops::i64_store(vm, 0, l29, 0u32, l27)?;
            ops::i64_store(vm, 0, l29, 8u32, l28)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l0, l11, l29, host)?;
            l30 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l30, host)?;
            l31 = s_i32_0;
            'blk_30: {
                if ops::i32_eq(l31, 255i32) != 0 {
                    l11 = ops::i64_add(l11, 2i64);
                    'blk_31: {
                        if ops::i64_gt_u(l11, l5) != 0 {
                            l11 = l5;
                        } else {
                        }
                    }
                    continue 'blk_28;
                } else {
                }
            }
            'blk_32: {
                if ops::i32_eq(l31, 2239i32) != 0 {
                    l32 = ops::i64_add(l11, 1i64);
                    'blk_33: {
                        if ops::i64_lt_u(l32, l5) != 0 {
                            l33 = 1114112i64;
                            l34 = 0i64;
                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l35 = s_i32_2;
                            ops::i64_store(vm, 0, l35, 0u32, l33)?;
                            ops::i64_store(vm, 0, l35, 8u32, l34)?;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 4usize, l0, l32, l35, host)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_0, host)?;
                            s_i32_0 = ops::i32_eq(s_i32_0, 255i32);
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    'blk_34: {
                        if s_i32_0 != 0 {
                            s_i64_0 = 3i64;
                        } else {
                            s_i64_0 = 2i64;
                        }
                    }
                    l36 = s_i64_0;
                    l11 = ops::i64_add(l11, l36);
                    'blk_35: {
                        if ops::i64_gt_u(l11, l5) != 0 {
                            l11 = l5;
                        } else {
                        }
                    }
                    continue 'blk_28;
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l30, l2, host)?;
            'blk_36: {
                if s_i32_0 != 0 {
                    l12 = ops::i64_add(l12, 1i64);
                    l11 = ops::i64_add(l11, 1i64);
                    continue 'blk_28;
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l30, l3, host)?;
            'blk_37: {
                if s_i32_0 != 0 {
                    l12 = ops::i64_sub(l12, 1i64);
                    l11 = ops::i64_add(l11, 1i64);
                    continue 'blk_28;
                } else {
                }
            }
            'blk_38: {
                if ops::i32_eq(l31, 260i32) != 0 {
                    s_i64_0 = dispatch.call_p_i32_i64_i32_ret_i64(vm, c_map, 2usize, l0, l11, 261i32, host)?;
                    l11 = s_i64_0;
                    continue 'blk_28;
                } else {
                }
            }
            'blk_39: {
                if ops::i32_eq(l31, 270i32) != 0 {
                    s_i64_0 = dispatch.call_p_i32_i64_i32_ret_i64(vm, c_map, 2usize, l0, l11, 271i32, host)?;
                    l11 = s_i64_0;
                    continue 'blk_28;
                } else {
                }
            }
            l11 = ops::i64_add(l11, 1i64);
            continue 'blk_28;
            break 'blk_28;
        }
    }
    l37 = l11;
    vm.set_mapped_i32(g_map, 0usize, l4)?;
    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i64::Done(l37));
    }

    #[inline(never)]
    pub fn f_36ec8dca3a2e(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap> {
        let step = Self::f_36ec8dca3a2e_step(vm, dispatch, g_map, c_map, p0, p1, p2, p3, host)?;
        dispatch.trampoline_i64(vm, step, host)
    }

    #[inline(never)]
    pub fn f_3dc1ada42e50(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i64 = 0i64;
    let mut l3: i64 = 0i64;
    let mut l4: i32 = 0i32;
    let mut l5: i64 = 0i64;
    let mut l6: i64 = 0i64;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut l10: i32 = 0i32;
    let mut l11: i64 = 0i64;
    let mut l12: i64 = 0i64;
    let mut l13: i32 = 0i32;
    let mut l14: i64 = 0i64;
    let mut l15: i64 = 0i64;
    let mut l16: i32 = 0i32;
    let mut l17: i64 = 0i64;
    let mut l18: i64 = 0i64;
    let mut l19: i32 = 0i32;
    let mut l20: i64 = 0i64;
    let mut l21: i64 = 0i64;
    let mut l22: i32 = 0i32;
    let mut l23: i64 = 0i64;
    let mut l24: i64 = 0i64;
    let mut l25: i32 = 0i32;
    let mut l26: i32 = 0i32;
    let mut l27: i32 = 0i32;
    let mut l28: i32 = 0i32;
    let mut l29: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l2 = ops::i64_extend_i32_u(s_i32_0);
    l3 = 0i64;
    l4 = 0i32;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l3, l2)) != 0 {
                break 'blk_1;
            }
            l5 = 1114112i64;
            l6 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l7 = s_i32_2;
            ops::i64_store(vm, 0, l7, 0u32, l5)?;
            ops::i64_store(vm, 0, l7, 8u32, l6)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l3, l7, host)?;
            l8 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l8, host)?;
            l9 = s_i32_0;
            'blk_3: {
                if ops::i32_eq(l9, 255i32) != 0 {
                    l3 = ops::i64_add(l3, 2i64);
                    'blk_4: {
                        if ops::i64_gt_u(l3, l2) != 0 {
                            l3 = l2;
                        } else {
                        }
                    }
                    l4 = 0i32;
                    continue 'blk_2;
                } else {
                }
            }
            'blk_5: {
                if ops::i32_eq(l9, 2239i32) != 0 {
                    l10 = 1i32;
                    vm.set_mapped_i32(g_map, 0usize, l1)?;
                    return Ok(l10);
                } else {
                }
            }
            'blk_6: {
                if ops::i32_eq(l9, 246i32) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = ops::i32_eq(l9, 247i32);
                }
            }
            'blk_7: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    'blk_8: {
                        if ops::i32_eq(l9, 249i32) != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_0 = ops::i32_eq(l9, 250i32);
                        }
                    }
                }
            }
            'blk_9: {
                if s_i32_0 != 0 {
                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 4usize, l0, l3, host)?;
                    l3 = s_i64_0;
                    l4 = 0i32;
                    continue 'blk_2;
                } else {
                }
            }
            'blk_10: {
                if ops::i32_eq(l9, 203i32) != 0 {
                    l3 = ops::i64_add(l3, 1i64);
                    'blk_11: {
                        'blk_12: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_eqz(ops::i64_lt_u(l3, l2)) != 0 {
                                break 'blk_11;
                            }
                            l11 = 1114112i64;
                            l12 = 0i64;
                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l13 = s_i32_2;
                            ops::i64_store(vm, 0, l13, 0u32, l11)?;
                            ops::i64_store(vm, 0, l13, 8u32, l12)?;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l3, l13, host)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                            'blk_13: {
                                if ops::i32_eq(s_i32_0, 204i32) != 0 {
                                    l3 = ops::i64_add(l3, 1i64);
                                    break 'blk_11;
                                } else {
                                }
                            }
                            l3 = ops::i64_add(l3, 1i64);
                            continue 'blk_12;
                            break 'blk_12;
                        }
                    }
                    l4 = 0i32;
                    continue 'blk_2;
                } else {
                }
            }
            'blk_14: {
                if ops::i32_eq(l9, 270i32) != 0 {
                    l14 = 1114382i64;
                    l15 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l16 = s_i32_2;
                    ops::i64_store(vm, 0, l16, 0u32, l14)?;
                    ops::i64_store(vm, 0, l16, 8u32, l15)?;
                    l17 = 1114383i64;
                    l18 = 0i64;
                    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l19 = s_i32_3;
                    ops::i64_store(vm, 0, l19, 0u32, l17)?;
                    ops::i64_store(vm, 0, l19, 8u32, l18)?;
                    s_i64_0 = dispatch.call_p_i32_i64_i32_i32_ret_i64(vm, c_map, 5usize, l0, l3, l16, l19, host)?;
                    l3 = s_i64_0;
                    l4 = 0i32;
                    continue 'blk_2;
                } else {
                }
            }
            'blk_15: {
                if ops::i32_eq(l9, 260i32) != 0 {
                    l20 = 1114372i64;
                    l21 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l22 = s_i32_2;
                    ops::i64_store(vm, 0, l22, 0u32, l20)?;
                    ops::i64_store(vm, 0, l22, 8u32, l21)?;
                    l23 = 1114373i64;
                    l24 = 0i64;
                    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l25 = s_i32_3;
                    ops::i64_store(vm, 0, l25, 0u32, l23)?;
                    ops::i64_store(vm, 0, l25, 8u32, l24)?;
                    s_i64_0 = dispatch.call_p_i32_i64_i32_i32_ret_i64(vm, c_map, 5usize, l0, l3, l22, l25, host)?;
                    l3 = s_i64_0;
                    l4 = 0i32;
                    continue 'blk_2;
                } else {
                }
            }
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            'blk_16: {
                if ops::i32_ne(l9, s_i32_1) != 0 {
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l9, 0i32, host)?;
                    'blk_17: {
                        if s_i32_0 != 0 {
                            l26 = 1i32;
                            vm.set_mapped_i32(g_map, 0usize, l1)?;
                            return Ok(l26);
                        } else {
                        }
                    }
                    l4 = ops::i32_eq(l9, 6i32);
                    l3 = ops::i64_add(l3, 1i64);
                    continue 'blk_2;
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l8, host)?;
            l27 = s_i32_0;
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            'blk_18: {
                if ops::i32_ne(l27, s_i32_1) != 0 {
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l27, l4, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_19: {
                if s_i32_0 != 0 {
                    l28 = 1i32;
                    vm.set_mapped_i32(g_map, 0usize, l1)?;
                    return Ok(l28);
                } else {
                }
            }
            l4 = 0i32;
            l3 = ops::i64_add(l3, 1i64);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l29 = 0i32;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l29);
    }

    #[inline(never)]
    pub fn f_f56bbc17df1f(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = 0i32;
    let mut l4: i64 = 0i64;
    let mut l5: i64 = 0i64;
    let mut l6: i64 = 0i64;
    let mut l7: i64 = 0i64;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut l10: i64 = 0i64;
    let mut l11: i64 = 0i64;
    let mut l12: i64 = 0i64;
    let mut l13: i32 = 0i32;
    let mut l14: i64 = 0i64;
    let mut l15: i64 = 0i64;
    let mut l16: i64 = 0i64;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l3 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l4 = ops::i64_extend_i32_u(s_i32_0);
    l5 = ops::i64_add(l1, 1i64);
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l5, l4)) != 0 {
                break 'blk_1;
            }
            l6 = 1114112i64;
            l7 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l8 = s_i32_2;
            ops::i64_store(vm, 0, l8, 0u32, l6)?;
            ops::i64_store(vm, 0, l8, 8u32, l7)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l5, l8, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
            l9 = s_i32_0;
            'blk_3: {
                if ops::i32_eq(l9, 255i32) != 0 {
                    l5 = ops::i64_add(l5, 2i64);
                    'blk_4: {
                        if ops::i64_gt_u(l5, l4) != 0 {
                            l5 = l4;
                        } else {
                        }
                    }
                    continue 'blk_2;
                } else {
                }
            }
            'blk_5: {
                if ops::i32_eq(l9, 2239i32) != 0 {
                    l10 = ops::i64_add(l5, 1i64);
                    'blk_6: {
                        if ops::i64_lt_u(l10, l4) != 0 {
                            l11 = 1114112i64;
                            l12 = 0i64;
                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l13 = s_i32_2;
                            ops::i64_store(vm, 0, l13, 0u32, l11)?;
                            ops::i64_store(vm, 0, l13, 8u32, l12)?;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l10, l13, host)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                            s_i32_0 = ops::i32_eq(s_i32_0, 255i32);
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    'blk_7: {
                        if s_i32_0 != 0 {
                            s_i64_0 = 3i64;
                        } else {
                            s_i64_0 = 2i64;
                        }
                    }
                    l14 = s_i64_0;
                    l5 = ops::i64_add(l5, l14);
                    'blk_8: {
                        if ops::i64_gt_u(l5, l4) != 0 {
                            l5 = l4;
                        } else {
                        }
                    }
                    continue 'blk_2;
                } else {
                }
            }
            l5 = ops::i64_add(l5, 1i64);
            'blk_9: {
                if ops::i32_eq(l9, l2) != 0 {
                    l15 = l5;
                    vm.set_mapped_i32(g_map, 0usize, l3)?;
                    return Ok(l15);
                } else {
                }
            }
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l16 = l5;
    vm.set_mapped_i32(g_map, 0usize, l3)?;
    return Ok(l16);
    }

    #[inline(never)]
    pub fn f_ab4ad25cd8b8(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = 0i32;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i64 = 0i64;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut l10: i32 = 0i32;
    let mut l11: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l0 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l1 = s_i32_0;
    ops::i32_store(vm, 0, l1, 0u32, ops::i32_add(l1, 16i32))?;
    ops::i32_store(vm, 0, l1, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l1, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l1, 12u32, 1i32)?;
    l2 = l1;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, 64i64, host)?;
    l3 = s_i32_0;
    l4 = 0i64;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l4, 64i64)) != 0 {
                break 'blk_1;
            }
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l3, l2, host)?;
            l4 = ops::i64_add(l4, 1i64);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l3, host)?;
    l5 = s_i32_0;
    l6 = 0i32;
    s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
    l7 = s_i32_0;
    l8 = 0i32;
    s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
    l9 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
    l10 = s_i32_0;
    ops::i32_store(vm, 0, l10, 0u32, l5)?;
    ops::i32_store8(vm, 0, l10, 4u32, l6)?;
    ops::i32_store(vm, 0, l10, 8u32, l7)?;
    ops::i32_store8(vm, 0, l10, 12u32, l8)?;
    ops::i32_store(vm, 0, l10, 16u32, l9)?;
    l11 = l10;
    vm.set_mapped_i32(g_map, 0usize, l0)?;
    return Ok(l11);
    }

    #[inline(never)]
    pub fn f_e8d055c0121e(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, l1, host)?;
    l3 = s_i32_0;
    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 2usize, l3, host)?;
    l4 = s_i64_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 0u32)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, s_i32_0, l4, l3, host)?;
    l5 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l5, 0u32)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l5, 4u32)?;
            l6 = s_i32_0;
            l7 = l0;
            l8 = 1i32;
            l9 = l6;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
            l10 = s_i32_0;
            ops::i32_store(vm, 0, l10, 0u32, l7)?;
            ops::i32_store8(vm, 0, l10, 4u32, l8)?;
            ops::i32_store(vm, 0, l10, 8u32, l9)?;
            l11 = l10;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l11);
        } else {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l3, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, s_i32_0, host)?;
            l12 = s_i32_0;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 20i32, host)?;
            l13 = s_i32_1;
            ops::i32_store(vm, 0, l13, 0u32, ops::i32_add(l13, 16i32))?;
            ops::i32_store(vm, 0, l13, 4u32, 4i32)?;
            ops::i32_store(vm, 0, l13, 8u32, 4i32)?;
            ops::i32_store(vm, 0, l13, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l13, 16u32, 244i32)?;
            ops::i32_store8(vm, 0, l13, 17u32, 144i32)?;
            ops::i32_store8(vm, 0, l13, 18u32, 136i32)?;
            ops::i32_store8(vm, 0, l13, 19u32, 134i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l12, l13, host)?;
            'blk_2: {
                if s_i32_0 != 0 {
                    l14 = l0;
                    l15 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 49i32, host)?;
                    l16 = s_i32_0;
                    ops::i32_store(vm, 0, l16, 0u32, ops::i32_add(l16, 16i32))?;
                    ops::i32_store(vm, 0, l16, 4u32, 33i32)?;
                    ops::i32_store(vm, 0, l16, 8u32, 33i32)?;
                    ops::i32_store(vm, 0, l16, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l16, 16u32, 8097862596032687944i64)?;
                    ops::i64_store(vm, 0, l16, 24u32, 2340029477534917217i64)?;
                    ops::i64_store(vm, 0, l16, 32u32, 7598805550980558441i64)?;
                    ops::i64_store(vm, 0, l16, 40u32, 7308332162361618031i64)?;
                    ops::i32_store8(vm, 0, l16, 48u32, 100i32)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l16, host)?;
                    l17 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
                    l18 = s_i32_0;
                    ops::i32_store(vm, 0, l18, 0u32, l14)?;
                    ops::i32_store8(vm, 0, l18, 4u32, l15)?;
                    ops::i32_store(vm, 0, l18, 8u32, l17)?;
                    l19 = l18;
                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                    return Ok(l19);
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l12, host)?;
            l20 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l20, 0u32)?;
            'blk_3: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l21 = l0;
                    l22 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 49i32, host)?;
                    l23 = s_i32_0;
                    ops::i32_store(vm, 0, l23, 0u32, ops::i32_add(l23, 16i32))?;
                    ops::i32_store(vm, 0, l23, 4u32, 33i32)?;
                    ops::i32_store(vm, 0, l23, 8u32, 33i32)?;
                    ops::i32_store(vm, 0, l23, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l23, 16u32, 8097862596032687944i64)?;
                    ops::i64_store(vm, 0, l23, 24u32, 2340029477534917217i64)?;
                    ops::i64_store(vm, 0, l23, 32u32, 7598805550980558441i64)?;
                    ops::i64_store(vm, 0, l23, 40u32, 7308332162361618031i64)?;
                    ops::i32_store8(vm, 0, l23, 48u32, 100i32)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l23, host)?;
                    l24 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
                    l25 = s_i32_0;
                    ops::i32_store(vm, 0, l25, 0u32, l21)?;
                    ops::i32_store8(vm, 0, l25, 4u32, l22)?;
                    ops::i32_store(vm, 0, l25, 8u32, l24)?;
                    l26 = l25;
                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                    return Ok(l26);
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l20, 4u32)?;
            l27 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l27, host)?;
            'blk_4: {
                if s_i32_0 != 0 {
                    l28 = l0;
                    l29 = 0i32;
                    l30 = l27;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
                    l31 = s_i32_0;
                    ops::i32_store(vm, 0, l31, 0u32, l28)?;
                    ops::i32_store8(vm, 0, l31, 4u32, l29)?;
                    ops::i32_store(vm, 0, l31, 8u32, l30)?;
                    l32 = l31;
                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                    return Ok(l32);
                } else {
                }
            }
            l33 = l0;
            s_i32_0 = ops::i32_load(vm, 0, l0, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_i32_ret_i32(vm, c_map, 11usize, s_i32_0, l4, l3, l27, host)?;
            l34 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 20i32, host)?;
            l35 = s_i32_0;
            vm.memory_copy(0, 0, l35, l33, 20i32, host)?;
            ops::i32_store(vm, 0, l35, 0u32, l34)?;
            l36 = l35;
            l37 = l36;
            l38 = 1i32;
            l39 = l27;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
            l40 = s_i32_0;
            ops::i32_store(vm, 0, l40, 0u32, l37)?;
            ops::i32_store8(vm, 0, l40, 4u32, l38)?;
            ops::i32_store(vm, 0, l40, 8u32, l39)?;
            l41 = l40;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l41);
        }
    }
    return Err(WasmTrap::Unreachable);
    }

    #[inline(never)]
    pub fn f_51880c28d0e7(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l11: i64 = 0i64;
    let mut l12: i64 = 0i64;
    let mut l13: i32 = 0i32;
    let mut l14: i32 = 0i32;
    let mut l15: i64 = 0i64;
    let mut l16: i64 = 0i64;
    let mut l17: i32 = 0i32;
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
    let mut l34: i64 = 0i64;
    let mut l35: i64 = 0i64;
    let mut l36: i32 = 0i32;
    let mut l37: i64 = 0i64;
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
    let mut l48: i64 = 0i64;
    let mut l49: i64 = 0i64;
    let mut l50: i32 = 0i32;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l0, 4u32)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l2 = l0;
            l3 = 1i32;
            s_i32_0 = ops::i32_load(vm, 0, l0, 8u32)?;
            l4 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
            l5 = s_i32_0;
            ops::i32_store(vm, 0, l5, 0u32, ops::i32_add(l5, 16i32))?;
            ops::i32_store(vm, 0, l5, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l5, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l5, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l5, 16u32, l4)?;
            l6 = l5;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l7 = s_i32_0;
            ops::i32_store(vm, 0, l7, 0u32, ops::i32_add(l7, 16i32))?;
            ops::i32_store(vm, 0, l7, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l7, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l7, 12u32, 1i32)?;
            l8 = l7;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l9 = s_i32_0;
            ops::i32_store(vm, 0, l9, 0u32, l2)?;
            ops::i32_store8(vm, 0, l9, 4u32, l3)?;
            ops::i32_store(vm, 0, l9, 8u32, l6)?;
            ops::i32_store(vm, 0, l9, 12u32, l8)?;
            l10 = l9;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l10);
        } else {
        }
    }
    l11 = 1116051i64;
    l12 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l13 = s_i32_0;
    ops::i64_store(vm, 0, l13, 0u32, l11)?;
    ops::i64_store(vm, 0, l13, 8u32, l12)?;
    l14 = l13;
    l15 = 1114753i64;
    l16 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l17 = s_i32_0;
    ops::i64_store(vm, 0, l17, 0u32, l15)?;
    ops::i64_store(vm, 0, l17, 8u32, l16)?;
    l18 = l17;
    l19 = 1114712i64;
    l20 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l21 = s_i32_0;
    ops::i64_store(vm, 0, l21, 0u32, l19)?;
    ops::i64_store(vm, 0, l21, 8u32, l20)?;
    l22 = l21;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 28i32, host)?;
    l23 = s_i32_0;
    ops::i32_store(vm, 0, l23, 0u32, ops::i32_add(l23, 16i32))?;
    ops::i32_store(vm, 0, l23, 4u32, 3i32)?;
    ops::i32_store(vm, 0, l23, 8u32, 3i32)?;
    ops::i32_store(vm, 0, l23, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l23, 16u32, l14)?;
    ops::i32_store(vm, 0, l23, 20u32, l18)?;
    ops::i32_store(vm, 0, l23, 24u32, l22)?;
    l24 = l23;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l24, host)?;
    l25 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l25, 4u32)?;
    'blk_2: {
        if ops::i32_eqz(s_i32_0) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l25, 0u32)?;
            l26 = s_i32_0;
            l27 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l28 = s_i32_0;
            ops::i32_store(vm, 0, l28, 0u32, ops::i32_add(l28, 16i32))?;
            ops::i32_store(vm, 0, l28, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l28, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l28, 12u32, 1i32)?;
            l29 = l28;
            s_i32_0 = ops::i32_load(vm, 0, l25, 8u32)?;
            l30 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l31 = s_i32_0;
            ops::i32_store(vm, 0, l31, 0u32, l26)?;
            ops::i32_store8(vm, 0, l31, 4u32, l27)?;
            ops::i32_store(vm, 0, l31, 8u32, l29)?;
            ops::i32_store(vm, 0, l31, 12u32, l30)?;
            l32 = l31;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l32);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l25, 8u32)?;
    l33 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l33, 4u32)?;
    'blk_3: {
        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 1i64) != 0 {
            l34 = 1114112i64;
            l35 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l36 = s_i32_2;
            ops::i64_store(vm, 0, l36, 0u32, l34)?;
            ops::i64_store(vm, 0, l36, 8u32, l35)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l33, 0i64, l36, host)?;
            l37 = 1114428i64;
            l38 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l39 = s_i32_1;
            ops::i64_store(vm, 0, l39, 0u32, l37)?;
            ops::i64_store(vm, 0, l39, 8u32, l38)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, l39, host)?;
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_4: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l25, 0u32)?;
            l40 = s_i32_0;
            l41 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l42 = s_i32_0;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l42, 0u32, ops::i32_add(l42, 16i32))?;
            ops::i32_store(vm, 0, l42, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l42, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l42, 12u32, 1i32)?;
            l43 = l42;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l44 = s_i32_0;
            ops::i32_store(vm, 0, l44, 0u32, ops::i32_add(l44, 16i32))?;
            ops::i32_store(vm, 0, l44, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l44, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l44, 12u32, 1i32)?;
            l45 = l44;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l46 = s_i32_0;
            ops::i32_store(vm, 0, l46, 0u32, l40)?;
            ops::i32_store8(vm, 0, l46, 4u32, l41)?;
            ops::i32_store(vm, 0, l46, 8u32, l43)?;
            ops::i32_store(vm, 0, l46, 12u32, l45)?;
            l47 = l46;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l47);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l33, 4u32)?;
    'blk_5: {
        if ops::i64_ne(ops::i64_extend_i32_u(s_i32_0), 2i64) != 0 {
            s_i32_0 = 1i32;
        } else {
            l48 = 1114112i64;
            vm.deduct_1(host)?;
            l49 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l50 = s_i32_2;
            ops::i64_store(vm, 0, l50, 0u32, l48)?;
            ops::i64_store(vm, 0, l50, 8u32, l49)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l33, 0i64, l50, host)?;
            l51 = 1114753i64;
            l52 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l53 = s_i32_1;
            ops::i64_store(vm, 0, l53, 0u32, l51)?;
            ops::i64_store(vm, 0, l53, 8u32, l52)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, l53, host)?;
            s_i32_0 = ops::i32_eqz(s_i32_0);
        }
    }
    'blk_6: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l25, 0u32)?;
            vm.deduct_1(host)?;
            l54 = s_i32_0;
            l55 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l56 = s_i32_0;
            ops::i32_store(vm, 0, l56, 0u32, ops::i32_add(l56, 16i32))?;
            ops::i32_store(vm, 0, l56, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l56, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l56, 12u32, 1i32)?;
            l57 = l56;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 52i32, host)?;
            l58 = s_i32_0;
            ops::i32_store(vm, 0, l58, 0u32, ops::i32_add(l58, 16i32))?;
            ops::i32_store(vm, 0, l58, 4u32, 36i32)?;
            ops::i32_store(vm, 0, l58, 8u32, 36i32)?;
            ops::i32_store(vm, 0, l58, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l58, 16u32, 7308623593077498189i64)?;
            ops::i64_store(vm, 0, l58, 24u32, 3691035384780955748i64)?;
            ops::i64_store(vm, 0, l58, 32u32, 7886477448004968505i64)?;
            ops::i64_store(vm, 0, l58, 40u32, 8102931695414243937i64)?;
            ops::i32_store8(vm, 0, l58, 48u32, 111i32)?;
            ops::i32_store8(vm, 0, l58, 49u32, 110i32)?;
            ops::i32_store8(vm, 0, l58, 50u32, 115i32)?;
            ops::i32_store8(vm, 0, l58, 51u32, 101i32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l58, host)?;
            l59 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l60 = s_i32_0;
            ops::i32_store(vm, 0, l60, 0u32, l54)?;
            ops::i32_store8(vm, 0, l60, 4u32, l55)?;
            ops::i32_store(vm, 0, l60, 8u32, l57)?;
            ops::i32_store(vm, 0, l60, 12u32, l59)?;
            l61 = l60;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l61);
        } else {
        }
    }
    vm.deduct_1(host)?;
    l62 = 1114112i64;
    l63 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l64 = s_i32_2;
    ops::i64_store(vm, 0, l64, 0u32, l62)?;
    ops::i64_store(vm, 0, l64, 8u32, l63)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l33, 1i64, l64, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, s_i32_0, host)?;
    l65 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l25, 0u32)?;
    l66 = s_i32_0;
    l67 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
    l68 = s_i32_0;
    vm.memory_copy(0, 0, l68, l66, 20i32, host)?;
    ops::i32_store8(vm, 0, l68, 4u32, l67)?;
    l69 = l68;
    l70 = l65;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
    l71 = s_i32_0;
    vm.memory_copy(0, 0, l71, l69, 20i32, host)?;
    ops::i32_store(vm, 0, l71, 8u32, l70)?;
    l72 = l71;
    l73 = l72;
    l74 = 1i32;
    l75 = l65;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
    l76 = s_i32_0;
    ops::i32_store(vm, 0, l76, 0u32, ops::i32_add(l76, 16i32))?;
    ops::i32_store(vm, 0, l76, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l76, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l76, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l76, 16u32, l75)?;
    l77 = l76;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l78 = s_i32_0;
    ops::i32_store(vm, 0, l78, 0u32, ops::i32_add(l78, 16i32))?;
    ops::i32_store(vm, 0, l78, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l78, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l78, 12u32, 1i32)?;
    l79 = l78;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l80 = s_i32_0;
    ops::i32_store(vm, 0, l80, 0u32, l73)?;
    ops::i32_store8(vm, 0, l80, 4u32, l74)?;
    ops::i32_store(vm, 0, l80, 8u32, l77)?;
    ops::i32_store(vm, 0, l80, 12u32, l79)?;
    l81 = l80;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l81);
    }

    #[inline(never)]
    pub fn f_8a9a7c3c9c87(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i64 = 0i64;
    let mut l5: i64 = 0i64;
    let mut l6: i32 = 0i32;
    let mut l7: i64 = 0i64;
    let mut l8: i64 = 0i64;
    let mut l9: i32 = 0i32;
    let mut l10: i32 = 0i32;
    let mut l11: i64 = 0i64;
    let mut l12: i64 = 0i64;
    let mut l13: i32 = 0i32;
    let mut l14: i64 = 0i64;
    let mut l15: i64 = 0i64;
    let mut l16: i32 = 0i32;
    let mut l17: i64 = 0i64;
    let mut l18: i64 = 0i64;
    let mut l19: i32 = 0i32;
    let mut l20: i64 = 0i64;
    let mut l21: i64 = 0i64;
    let mut l22: i32 = 0i32;
    let mut l23: i64 = 0i64;
    let mut l24: i64 = 0i64;
    let mut l25: i32 = 0i32;
    let mut l26: i64 = 0i64;
    let mut l27: i64 = 0i64;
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
    let mut l50: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, 6i64, host)?;
    l3 = s_i32_0;
    l4 = 1116051i64;
    l5 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l6 = s_i32_1;
    ops::i64_store(vm, 0, l6, 0u32, l4)?;
    ops::i64_store(vm, 0, l6, 8u32, l5)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l3, l6, host)?;
    l7 = 1114729i64;
    l8 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l9 = s_i32_1;
    ops::i64_store(vm, 0, l9, 0u32, l7)?;
    ops::i64_store(vm, 0, l9, 8u32, l8)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l3, l9, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l1, host)?;
    l10 = s_i32_0;
    l11 = 1114315i64;
    l12 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l13 = s_i32_1;
    ops::i64_store(vm, 0, l13, 0u32, l11)?;
    ops::i64_store(vm, 0, l13, 8u32, l12)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l10, l13, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            l14 = 1114367i64;
            l15 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l16 = s_i32_1;
            ops::i64_store(vm, 0, l16, 0u32, l14)?;
            ops::i64_store(vm, 0, l16, 8u32, l15)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l10, l16, host)?;
            'blk_2: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    l17 = 1114728i64;
                    l18 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l19 = s_i32_1;
                    ops::i64_store(vm, 0, l19, 0u32, l17)?;
                    ops::i64_store(vm, 0, l19, 8u32, l18)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l10, l19, host)?;
                }
            }
        }
    }
    'blk_3: {
        if s_i32_0 != 0 {
            l20 = 1114367i64;
            l21 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l22 = s_i32_1;
            ops::i64_store(vm, 0, l22, 0u32, l20)?;
            ops::i64_store(vm, 0, l22, 8u32, l21)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l3, l22, host)?;
        } else {
        }
    }
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l3, l10, host)?;
    l23 = 1114712i64;
    l24 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l25 = s_i32_1;
    ops::i64_store(vm, 0, l25, 0u32, l23)?;
    ops::i64_store(vm, 0, l25, 8u32, l24)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l3, l25, host)?;
    l26 = 1114730i64;
    l27 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l28 = s_i32_1;
    ops::i64_store(vm, 0, l28, 0u32, l26)?;
    ops::i64_store(vm, 0, l28, 8u32, l27)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l3, l28, host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l3, host)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l0, s_i32_1, host)?;
    l29 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l29, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_0, host)?;
    l30 = s_i32_0;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
    l31 = s_i32_1;
    ops::i32_store(vm, 0, l31, 0u32, ops::i32_add(l31, 16i32))?;
    ops::i32_store(vm, 0, l31, 4u32, 4i32)?;
    ops::i32_store(vm, 0, l31, 8u32, 4i32)?;
    ops::i32_store(vm, 0, l31, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l31, 16u32, 244i32)?;
    ops::i32_store8(vm, 0, l31, 17u32, 144i32)?;
    ops::i32_store8(vm, 0, l31, 18u32, 132i32)?;
    ops::i32_store8(vm, 0, l31, 19u32, 188i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l30, l31, host)?;
    'blk_4: {
        if s_i32_0 != 0 {
            l32 = l0;
            l33 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l34 = s_i32_0;
            ops::i32_store(vm, 0, l34, 0u32, ops::i32_add(l34, 16i32))?;
            ops::i32_store(vm, 0, l34, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l34, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l34, 12u32, 1i32)?;
            l35 = l34;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l36 = s_i32_0;
            ops::i32_store(vm, 0, l36, 0u32, ops::i32_add(l36, 16i32))?;
            ops::i32_store(vm, 0, l36, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l36, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l36, 12u32, 1i32)?;
            l37 = l36;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l38 = s_i32_0;
            ops::i32_store(vm, 0, l38, 0u32, l32)?;
            ops::i32_store8(vm, 0, l38, 4u32, l33)?;
            ops::i32_store(vm, 0, l38, 8u32, l35)?;
            ops::i32_store(vm, 0, l38, 12u32, l37)?;
            l39 = l38;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l39);
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
    l40 = s_i32_1;
    vm.deduct_1(host)?;
    ops::i32_store(vm, 0, l40, 0u32, ops::i32_add(l40, 16i32))?;
    ops::i32_store(vm, 0, l40, 4u32, 4i32)?;
    ops::i32_store(vm, 0, l40, 8u32, 4i32)?;
    ops::i32_store(vm, 0, l40, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l40, 16u32, 244i32)?;
    ops::i32_store8(vm, 0, l40, 17u32, 144i32)?;
    ops::i32_store8(vm, 0, l40, 18u32, 136i32)?;
    ops::i32_store8(vm, 0, l40, 19u32, 134i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l30, l40, host)?;
    'blk_5: {
        if s_i32_0 != 0 {
            l41 = l0;
            l42 = 2i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l43 = s_i32_0;
            ops::i32_store(vm, 0, l43, 0u32, ops::i32_add(l43, 16i32))?;
            ops::i32_store(vm, 0, l43, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l43, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l43, 12u32, 1i32)?;
            l44 = l43;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 46i32, host)?;
            l45 = s_i32_0;
            ops::i32_store(vm, 0, l45, 0u32, ops::i32_add(l45, 16i32))?;
            ops::i32_store(vm, 0, l45, 4u32, 30i32)?;
            ops::i32_store(vm, 0, l45, 8u32, 30i32)?;
            ops::i32_store(vm, 0, l45, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l45, 16u32, 7954874407375302472i64)?;
            ops::i64_store(vm, 0, l45, 24u32, 3539938451365586281i64)?;
            ops::i64_store(vm, 0, l45, 32u32, 7306087014279492409i64)?;
            ops::i32_store8(vm, 0, l45, 40u32, 32i32)?;
            ops::i32_store8(vm, 0, l45, 41u32, 113i32)?;
            ops::i32_store8(vm, 0, l45, 42u32, 117i32)?;
            ops::i32_store8(vm, 0, l45, 43u32, 101i32)?;
            ops::i32_store8(vm, 0, l45, 44u32, 114i32)?;
            ops::i32_store8(vm, 0, l45, 45u32, 121i32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l45, host)?;
            l46 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l47 = s_i32_0;
            ops::i32_store(vm, 0, l47, 0u32, l41)?;
            ops::i32_store8(vm, 0, l47, 4u32, l42)?;
            ops::i32_store(vm, 0, l47, 8u32, l44)?;
            ops::i32_store(vm, 0, l47, 12u32, l46)?;
            l48 = l47;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l48);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l30, 4u32)?;
    'blk_6: {
        if ops::i64_ge_u(ops::i64_extend_i32_u(s_i32_0), 4i64) != 0 {
            l49 = l30;
            l50 = 0i64;
            l51 = 4i64;
            'blk_7: {
                if ops::i64_le_u(l50, l51) != 0 {
                    s_i32_1 = ops::i32_load(vm, 0, l49, 4u32)?;
                    s_i32_0 = ops::i64_le_u(l51, ops::i64_extend_i32_u(s_i32_1));
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_8: {
                if s_i32_0 != 0 {
                    l52 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 12usize, l49, l50, l51, host)?;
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
            'blk_9: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l59, 4u32)?;
                    l60 = s_i32_0;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
                    l61 = s_i32_1;
                    ops::i32_store(vm, 0, l61, 0u32, ops::i32_add(l61, 16i32))?;
                    ops::i32_store(vm, 0, l61, 4u32, 4i32)?;
                    ops::i32_store(vm, 0, l61, 8u32, 4i32)?;
                    ops::i32_store(vm, 0, l61, 12u32, 1i32)?;
                    ops::i32_store8(vm, 0, l61, 16u32, 244i32)?;
                    ops::i32_store8(vm, 0, l61, 17u32, 144i32)?;
                    ops::i32_store8(vm, 0, l61, 18u32, 136i32)?;
                    ops::i32_store8(vm, 0, l61, 19u32, 168i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l60, l61, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            l62 = s_i32_0;
            'blk_10: {
                if l62 != 0 {
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, l30, host)?;
                    l63 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l63, 0u32)?;
                    'blk_11: {
                        if s_i32_0 != 0 {
                            l64 = l0;
                            l65 = 2i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l66 = s_i32_0;
                            ops::i32_store(vm, 0, l66, 0u32, ops::i32_add(l66, 16i32))?;
                            ops::i32_store(vm, 0, l66, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l66, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l66, 12u32, 1i32)?;
                            l67 = l66;
                            s_i32_0 = ops::i32_load(vm, 0, l63, 4u32)?;
                            l68 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l69 = s_i32_0;
                            ops::i32_store(vm, 0, l69, 0u32, l64)?;
                            ops::i32_store8(vm, 0, l69, 4u32, l65)?;
                            ops::i32_store(vm, 0, l69, 8u32, l67)?;
                            vm.deduct_1(host)?;
                            ops::i32_store(vm, 0, l69, 12u32, l68)?;
                            l70 = l69;
                            vm.set_mapped_i32(g_map, 0usize, l2)?;
                            return Ok(l70);
                        } else {
                        }
                    }
                    l71 = l0;
                    l72 = 2i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l73 = s_i32_0;
                    ops::i32_store(vm, 0, l73, 0u32, ops::i32_add(l73, 16i32))?;
                    ops::i32_store(vm, 0, l73, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l73, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l73, 12u32, 1i32)?;
                    l74 = l73;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 40i32, host)?;
                    l75 = s_i32_0;
                    ops::i32_store(vm, 0, l75, 0u32, ops::i32_add(l75, 16i32))?;
                    ops::i32_store(vm, 0, l75, 4u32, 24i32)?;
                    ops::i32_store(vm, 0, l75, 8u32, 24i32)?;
                    vm.deduct_1(host)?;
                    ops::i32_store(vm, 0, l75, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l75, 16u32, 7308623593077498189i64)?;
                    ops::i64_store(vm, 0, l75, 24u32, 3691035384780955748i64)?;
                    ops::i64_store(vm, 0, l75, 32u32, 7286935679126085689i64)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 29i32, host)?;
                    l76 = s_i32_1;
                    ops::i32_store(vm, 0, l76, 0u32, ops::i32_add(l76, 16i32))?;
                    ops::i32_store(vm, 0, l76, 4u32, 13i32)?;
                    ops::i32_store(vm, 0, l76, 8u32, 13i32)?;
                    ops::i32_store(vm, 0, l76, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l76, 16u32, 8315177770693915250i64)?;
                    ops::i32_store8(vm, 0, l76, 24u32, 112i32)?;
                    ops::i32_store8(vm, 0, l76, 25u32, 111i32)?;
                    ops::i32_store8(vm, 0, l76, 26u32, 110i32)?;
                    ops::i32_store8(vm, 0, l76, 27u32, 115i32)?;
                    ops::i32_store8(vm, 0, l76, 28u32, 101i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 14usize, l75, l76, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, s_i32_0, host)?;
                    l77 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l78 = s_i32_0;
                    ops::i32_store(vm, 0, l78, 0u32, l71)?;
                    ops::i32_store8(vm, 0, l78, 4u32, l72)?;
                    ops::i32_store(vm, 0, l78, 8u32, l74)?;
                    ops::i32_store(vm, 0, l78, 12u32, l77)?;
                    l79 = l78;
                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                    return Ok(l79);
                } else {
                }
            }
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, l30, host)?;
    l80 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l80, 0u32)?;
    'blk_12: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l81 = l0;
            l82 = 2i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l83 = s_i32_0;
            ops::i32_store(vm, 0, l83, 0u32, ops::i32_add(l83, 16i32))?;
            ops::i32_store(vm, 0, l83, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l83, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l83, 12u32, 1i32)?;
            l84 = l83;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 52i32, host)?;
            l85 = s_i32_0;
            ops::i32_store(vm, 0, l85, 0u32, ops::i32_add(l85, 16i32))?;
            ops::i32_store(vm, 0, l85, 4u32, 36i32)?;
            ops::i32_store(vm, 0, l85, 8u32, 36i32)?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l85, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l85, 16u32, 7308623593077498189i64)?;
            ops::i64_store(vm, 0, l85, 24u32, 3691035384780955748i64)?;
            ops::i64_store(vm, 0, l85, 32u32, 8223684401619148857i64)?;
            ops::i64_store(vm, 0, l85, 40u32, 8102931695413780837i64)?;
            ops::i32_store8(vm, 0, l85, 48u32, 111i32)?;
            ops::i32_store8(vm, 0, l85, 49u32, 110i32)?;
            ops::i32_store8(vm, 0, l85, 50u32, 115i32)?;
            ops::i32_store8(vm, 0, l85, 51u32, 101i32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l85, host)?;
            l86 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l87 = s_i32_0;
            ops::i32_store(vm, 0, l87, 0u32, l81)?;
            ops::i32_store8(vm, 0, l87, 4u32, l82)?;
            ops::i32_store(vm, 0, l87, 8u32, l84)?;
            ops::i32_store(vm, 0, l87, 12u32, l86)?;
            l88 = l87;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l88);
        } else {
        }
    }
    l89 = l0;
    l90 = 1i32;
    s_i32_0 = ops::i32_load(vm, 0, l80, 4u32)?;
    l91 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l92 = s_i32_0;
    ops::i32_store(vm, 0, l92, 0u32, ops::i32_add(l92, 16i32))?;
    ops::i32_store(vm, 0, l92, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l92, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l92, 12u32, 1i32)?;
    l93 = l92;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l94 = s_i32_0;
    ops::i32_store(vm, 0, l94, 0u32, l89)?;
    ops::i32_store8(vm, 0, l94, 4u32, l90)?;
    ops::i32_store(vm, 0, l94, 8u32, l91)?;
    vm.deduct_1(host)?;
    ops::i32_store(vm, 0, l94, 12u32, l93)?;
    l95 = l94;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l95);
    }

    #[inline(never)]
    pub fn f_324c4adae8b9_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = 0i32;
    let mut l4: i64 = 0i64;
    let mut l5: i64 = 0i64;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut l10: i32 = 0i32;
    let mut l11: i32 = 0i32;
    let mut l12: i64 = 0i64;
    let mut l13: i64 = 0i64;
    let mut l14: i32 = 0i32;
    let mut l15: i64 = 0i64;
    let mut l16: i64 = 0i64;
    let mut l17: i32 = 0i32;
    let mut l18: i64 = 0i64;
    let mut l19: i64 = 0i64;
    let mut l20: i32 = 0i32;
    let mut l21: i64 = 0i64;
    let mut l22: i64 = 0i64;
    let mut l23: i32 = 0i32;
    let mut l24: i64 = 0i64;
    let mut l25: i64 = 0i64;
    let mut l26: i32 = 0i32;
    let mut l27: i64 = 0i64;
    let mut l28: i64 = 0i64;
    let mut l29: i32 = 0i32;
    let mut l30: i64 = 0i64;
    let mut l31: i64 = 0i64;
    let mut l32: i32 = 0i32;
    let mut l33: i32 = 0i32;
    let mut l34: i32 = 0i32;
    let mut l35: i32 = 0i32;
    let mut l36: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l3 = s_i32_0;
    l4 = 1114376i64;
    l5 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l6 = s_i32_0;
    ops::i64_store(vm, 0, l6, 0u32, l4)?;
    ops::i64_store(vm, 0, l6, 8u32, l5)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l6, l2, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
    l7 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l9 = s_i32_0;
    ops::i32_store(vm, 0, l9, 0u32, ops::i32_add(l9, 16i32))?;
    ops::i32_store(vm, 0, l9, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l9, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l9, 12u32, 1i32)?;
    l8 = l9;
    s_i32_0 = ops::i32_load8_u(vm, 0, l0, 12u32)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l0, 16u32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
            l10 = s_i32_0;
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 5usize, 4i64, host)?;
            l11 = s_i32_0;
            l12 = 1116050i64;
            l13 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l14 = s_i32_1;
            ops::i64_store(vm, 0, l14, 0u32, l12)?;
            ops::i64_store(vm, 0, l14, 8u32, l13)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l11, l14, host)?;
            l15 = 1114753i64;
            l16 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l17 = s_i32_1;
            ops::i64_store(vm, 0, l17, 0u32, l15)?;
            ops::i64_store(vm, 0, l17, 8u32, l16)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l11, l17, host)?;
            l18 = 1114315i64;
            l19 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l20 = s_i32_1;
            ops::i64_store(vm, 0, l20, 0u32, l18)?;
            ops::i64_store(vm, 0, l20, 8u32, l19)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l10, l20, host)?;
            'blk_2: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    l21 = 1114367i64;
                    l22 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l23 = s_i32_1;
                    ops::i64_store(vm, 0, l23, 0u32, l21)?;
                    ops::i64_store(vm, 0, l23, 8u32, l22)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l10, l23, host)?;
                    'blk_3: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            l24 = 1114728i64;
                            l25 = 0i64;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l26 = s_i32_1;
                            ops::i64_store(vm, 0, l26, 0u32, l24)?;
                            ops::i64_store(vm, 0, l26, 8u32, l25)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l10, l26, host)?;
                            'blk_4: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    l27 = 1116351i64;
                                    l28 = 0i64;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                    l29 = s_i32_1;
                                    ops::i64_store(vm, 0, l29, 0u32, l27)?;
                                    ops::i64_store(vm, 0, l29, 8u32, l28)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l10, l29, host)?;
                                }
                            }
                        }
                    }
                }
            }
            'blk_5: {
                if s_i32_0 != 0 {
                    l30 = 1114367i64;
                    l31 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l32 = s_i32_1;
                    ops::i64_store(vm, 0, l32, 0u32, l30)?;
                    ops::i64_store(vm, 0, l32, 8u32, l31)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l11, l32, host)?;
                } else {
                }
            }
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l11, l10, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l11, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
            l8 = s_i32_0;
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l8, 4u32)?;
    s_i32_2 = ops::i32_load(vm, 0, l1, 4u32)?;
    s_i32_3 = ops::i32_load(vm, 0, l7, 4u32)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 9usize, ops::i64_add(ops::i64_extend_i32_u(s_i32_0), ops::i64_add(4i64, ops::i64_add(ops::i64_extend_i32_u(s_i32_2), ops::i64_extend_i32_u(s_i32_3)))), host)?;
    l33 = s_i32_0;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l33, l8, host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
    l34 = s_i32_1;
    ops::i32_store(vm, 0, l34, 0u32, ops::i32_add(l34, 16i32))?;
    ops::i32_store(vm, 0, l34, 4u32, 4i32)?;
    ops::i32_store(vm, 0, l34, 8u32, 4i32)?;
    ops::i32_store(vm, 0, l34, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l34, 16u32, 244i32)?;
    ops::i32_store8(vm, 0, l34, 17u32, 144i32)?;
    ops::i32_store8(vm, 0, l34, 18u32, 158i32)?;
    ops::i32_store8(vm, 0, l34, 19u32, 148i32)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l33, l34, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l33, l1, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l33, l7, host)?;
    l35 = l0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l33, host)?;
    l36 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l3)?;
    let __t0 = l35;
    let __t1 = l36;
    return dispatch.tail_step_p_i32_i32_ret_i32(c_map, 11usize, __t0, __t1);
    }

    #[inline(never)]
    pub fn f_324c4adae8b9(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_324c4adae8b9_step(vm, dispatch, g_map, c_map, p0, p1, p2, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_c69b0f21e104(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l13: i64 = 0i64;
    let mut l14: i64 = 0i64;
    let mut l15: i32 = 0i32;
    let mut l16: i32 = 0i32;
    let mut l17: i32 = 0i32;
    let mut l18: i64 = 0i64;
    let mut l19: i64 = 0i64;
    let mut l20: i32 = 0i32;
    let mut l21: i64 = 0i64;
    let mut l22: i64 = 0i64;
    let mut l23: i32 = 0i32;
    let mut l24: i64 = 0i64;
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
    let mut l36: i32 = 0i32;
    let mut l37: i32 = 0i32;
    let mut l38: i32 = 0i32;
    let mut l39: i64 = 0i64;
    let mut l40: i64 = 0i64;
    let mut l41: i32 = 0i32;
    let mut l42: i32 = 0i32;
    let mut l43: i64 = 0i64;
    let mut l44: i64 = 0i64;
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
    let mut l64: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    l3 = l0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l1, host)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l4, 4u32)?;
    'blk_1: {
        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
            l5 = l3;
            l6 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 48i32, host)?;
            l7 = s_i32_0;
            ops::i32_store(vm, 0, l7, 0u32, ops::i32_add(l7, 16i32))?;
            ops::i32_store(vm, 0, l7, 4u32, 32i32)?;
            ops::i32_store(vm, 0, l7, 8u32, 32i32)?;
            ops::i32_store(vm, 0, l7, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l7, 16u32, 4932693271981748035i64)?;
            ops::i64_store(vm, 0, l7, 24u32, 6081951220957991779i64)?;
            ops::i64_store(vm, 0, l7, 32u32, 7022273373436729199i64)?;
            ops::i64_store(vm, 0, l7, 40u32, 7165055622724282226i64)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 29i32, host)?;
            l8 = s_i32_1;
            ops::i32_store(vm, 0, l8, 0u32, ops::i32_add(l8, 16i32))?;
            ops::i32_store(vm, 0, l8, 4u32, 13i32)?;
            ops::i32_store(vm, 0, l8, 8u32, 13i32)?;
            ops::i32_store(vm, 0, l8, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l8, 16u32, 8026294645344791925i64)?;
            ops::i32_store8(vm, 0, l8, 24u32, 110i32)?;
            ops::i32_store8(vm, 0, l8, 25u32, 116i32)?;
            ops::i32_store8(vm, 0, l8, 26u32, 97i32)?;
            ops::i32_store8(vm, 0, l8, 27u32, 105i32)?;
            ops::i32_store8(vm, 0, l8, 28u32, 110i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l7, l8, host)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 38i32, host)?;
            l9 = s_i32_1;
            ops::i32_store(vm, 0, l9, 0u32, ops::i32_add(l9, 16i32))?;
            ops::i32_store(vm, 0, l9, 4u32, 22i32)?;
            ops::i32_store(vm, 0, l9, 8u32, 22i32)?;
            ops::i32_store(vm, 0, l9, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l9, 16u32, 7311705185018847347i64)?;
            ops::i64_store(vm, 0, l9, 24u32, 2334391151659087203i64)?;
            ops::i32_store8(vm, 0, l9, 32u32, 116i32)?;
            ops::i32_store8(vm, 0, l9, 33u32, 111i32)?;
            ops::i32_store8(vm, 0, l9, 34u32, 107i32)?;
            ops::i32_store8(vm, 0, l9, 35u32, 101i32)?;
            ops::i32_store8(vm, 0, l9, 36u32, 110i32)?;
            ops::i32_store8(vm, 0, l9, 37u32, 115i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, l9, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
            l10 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l11 = s_i32_0;
            ops::i32_store(vm, 0, l11, 0u32, l5)?;
            ops::i32_store8(vm, 0, l11, 4u32, l6)?;
            ops::i32_store(vm, 0, l11, 8u32, l10)?;
            l12 = l11;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l12);
        } else {
        }
    }
    l13 = 1114112i64;
    l14 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l15 = s_i32_2;
    ops::i64_store(vm, 0, l15, 0u32, l13)?;
    ops::i64_store(vm, 0, l15, 8u32, l14)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 5usize, l4, 0i64, l15, host)?;
    l16 = s_i32_0;
    l18 = 1114753i64;
    l19 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l20 = s_i32_1;
    ops::i64_store(vm, 0, l20, 0u32, l18)?;
    ops::i64_store(vm, 0, l20, 8u32, l19)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l16, l20, host)?;
    l17 = s_i32_0;
    'blk_2: {
        if ops::i32_eqz(l17) != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l16, host)?;
            l21 = 8589934592i64;
            l22 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l23 = s_i32_1;
            ops::i64_store(vm, 0, l23, 0u32, l21)?;
            ops::i64_store(vm, 0, l23, 8u32, l22)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, s_i32_0, l23, host)?;
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_3: {
        if s_i32_0 != 0 {
            l24 = 1114753i64;
            l25 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l26 = s_i32_2;
            ops::i64_store(vm, 0, l26, 0u32, l24)?;
            ops::i64_store(vm, 0, l26, 8u32, l25)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 9usize, l3, l16, l26, host)?;
            l27 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l27, 0u32)?;
            l3 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l27, 4u32)?;
            'blk_4: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l28 = l3;
                    l29 = 0i32;
                    s_i32_0 = ops::i32_load(vm, 0, l27, 8u32)?;
                    l30 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                    l31 = s_i32_0;
                    ops::i32_store(vm, 0, l31, 0u32, l28)?;
                    ops::i32_store8(vm, 0, l31, 4u32, l29)?;
                    ops::i32_store(vm, 0, l31, 8u32, l30)?;
                    l32 = l31;
                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                    return Ok(l32);
                } else {
                }
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, l27, 5u32)?;
            vm.deduct_1(host)?;
            l17 = s_i32_0;
        } else {
        }
    }
    'blk_5: {
        if ops::i32_eqz(l17) != 0 {
            l33 = l3;
            l34 = 1i32;
            l35 = l4;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l36 = s_i32_0;
            ops::i32_store(vm, 0, l36, 0u32, l33)?;
            ops::i32_store8(vm, 0, l36, 4u32, l34)?;
            ops::i32_store(vm, 0, l36, 8u32, l35)?;
            l37 = l36;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l37);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l4, 4u32)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 10usize, ops::i64_extend_i32_u(s_i32_0), host)?;
    l38 = s_i32_0;
    l39 = 1114753i64;
    l40 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l41 = s_i32_1;
    ops::i64_store(vm, 0, l41, 0u32, l39)?;
    ops::i64_store(vm, 0, l41, 8u32, l40)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 11usize, l38, l41, host)?;
    l42 = l4;
    l43 = 1i64;
    vm.deduct_1(host)?;
    s_i32_0 = ops::i32_load(vm, 0, l4, 4u32)?;
    l44 = ops::i64_extend_i32_u(s_i32_0);
    'blk_6: {
        if ops::i64_le_u(l43, l44) != 0 {
            s_i32_1 = ops::i32_load(vm, 0, l42, 4u32)?;
            s_i32_0 = ops::i64_le_u(l44, ops::i64_extend_i32_u(s_i32_1));
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_7: {
        if s_i32_0 != 0 {
            l45 = 1i32;
            s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 12usize, l42, l43, l44, host)?;
            l46 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l47 = s_i32_0;
            ops::i32_store8(vm, 0, l47, 0u32, l45)?;
            ops::i32_store(vm, 0, l47, 4u32, l46)?;
            s_i32_0 = l47;
        } else {
            l48 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l49 = s_i32_0;
            ops::i32_store(vm, 0, l49, 0u32, ops::i32_add(l49, 16i32))?;
            ops::i32_store(vm, 0, l49, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l49, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l49, 12u32, 1i32)?;
            l50 = l49;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l51 = s_i32_0;
            ops::i32_store8(vm, 0, l51, 0u32, l48)?;
            ops::i32_store(vm, 0, l51, 4u32, l50)?;
            s_i32_0 = l51;
        }
    }
    l52 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l52, 0u32)?;
    'blk_8: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l52, 4u32)?;
            l53 = s_i32_0;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 13usize, l38, l53, host)?;
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, l38, host)?;
    l54 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 15usize, l54, 0i64, host)?;
    l55 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l55, 0u32)?;
    'blk_9: {
        if ops::i32_eq(s_i32_0, 0i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l55, 4u32)?;
            l56 = s_i32_0;
            s_i32_1 = ops::i32_load(vm, 0, l56, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 16usize, l3, s_i32_1, host)?;
            l57 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l57, 0u32)?;
            l3 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l57, 4u32)?;
            'blk_10: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l58 = l3;
                    l59 = 0i32;
                    s_i32_0 = ops::i32_load(vm, 0, l57, 8u32)?;
                    l60 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                    l61 = s_i32_0;
                    ops::i32_store(vm, 0, l61, 0u32, l58)?;
                    ops::i32_store8(vm, 0, l61, 4u32, l59)?;
                    ops::i32_store(vm, 0, l61, 8u32, l60)?;
                    l62 = l61;
                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                    return Ok(l62);
                } else {
                }
            }
            l63 = l4;
            s_i64_0 = ops::i64_load(vm, 0, l56, 8u32)?;
            l64 = s_i64_0;
            s_i32_0 = ops::i32_load(vm, 0, l4, 4u32)?;
            l65 = ops::i64_extend_i32_u(s_i32_0);
            'blk_11: {
                if ops::i64_le_u(l64, l65) != 0 {
                    s_i32_1 = ops::i32_load(vm, 0, l63, 4u32)?;
                    s_i32_0 = ops::i64_le_u(l65, ops::i64_extend_i32_u(s_i32_1));
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_12: {
                if s_i32_0 != 0 {
                    l66 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 12usize, l63, l64, l65, host)?;
                    l67 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                    l68 = s_i32_0;
                    ops::i32_store8(vm, 0, l68, 0u32, l66)?;
                    ops::i32_store(vm, 0, l68, 4u32, l67)?;
                    s_i32_0 = l68;
                } else {
                    l69 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l70 = s_i32_0;
                    ops::i32_store(vm, 0, l70, 0u32, ops::i32_add(l70, 16i32))?;
                    ops::i32_store(vm, 0, l70, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l70, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l70, 12u32, 1i32)?;
                    l71 = l70;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                    l72 = s_i32_0;
                    ops::i32_store8(vm, 0, l72, 0u32, l69)?;
                    ops::i32_store(vm, 0, l72, 4u32, l71)?;
                    s_i32_0 = l72;
                }
            }
            l73 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l73, 0u32)?;
            'blk_13: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l73, 4u32)?;
                    l74 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l74, host)?;
                } else {
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l75 = s_i32_0;
                    ops::i32_store(vm, 0, l75, 0u32, ops::i32_add(l75, 16i32))?;
                    ops::i32_store(vm, 0, l75, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l75, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l75, 12u32, 1i32)?;
                    s_i32_0 = l75;
                }
            }
            l4 = s_i32_0;
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l55, 0u32)?;
            'blk_14: {
                if ops::i32_eq(s_i32_0, 1i32) != 0 {
                    l76 = l3;
                    l77 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 44i32, host)?;
                    l78 = s_i32_0;
                    ops::i32_store(vm, 0, l78, 0u32, ops::i32_add(l78, 16i32))?;
                    ops::i32_store(vm, 0, l78, 4u32, 28i32)?;
                    ops::i32_store(vm, 0, l78, 8u32, 28i32)?;
                    ops::i32_store(vm, 0, l78, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l78, 16u32, 2334106421097295433i64)?;
                    ops::i64_store(vm, 0, l78, 24u32, 2334956330749617516i64)?;
                    ops::i64_store(vm, 0, l78, 32u32, 8315162648046563419i64)?;
                    ops::i32_store8(vm, 0, l78, 40u32, 99i32)?;
                    ops::i32_store8(vm, 0, l78, 41u32, 114i32)?;
                    ops::i32_store8(vm, 0, l78, 42u32, 105i32)?;
                    ops::i32_store8(vm, 0, l78, 43u32, 112i32)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 29i32, host)?;
                    l79 = s_i32_1;
                    ops::i32_store(vm, 0, l79, 0u32, ops::i32_add(l79, 16i32))?;
                    ops::i32_store(vm, 0, l79, 4u32, 13i32)?;
                    ops::i32_store(vm, 0, l79, 8u32, 13i32)?;
                    ops::i32_store(vm, 0, l79, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l79, 16u32, 7955925802383534452i64)?;
                    ops::i32_store8(vm, 0, l79, 24u32, 115i32)?;
                    ops::i32_store8(vm, 0, l79, 25u32, 105i32)?;
                    ops::i32_store8(vm, 0, l79, 26u32, 100i32)?;
                    ops::i32_store8(vm, 0, l79, 27u32, 101i32)?;
                    ops::i32_store8(vm, 0, l79, 28u32, 32i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l78, l79, host)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 34i32, host)?;
                    l80 = s_i32_1;
                    ops::i32_store(vm, 0, l80, 0u32, ops::i32_add(l80, 16i32))?;
                    ops::i32_store(vm, 0, l80, 4u32, 18i32)?;
                    ops::i32_store(vm, 0, l80, 8u32, 18i32)?;
                    ops::i32_store(vm, 0, l80, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l80, 16u32, 4909051572709908852i64)?;
                    ops::i64_store(vm, 0, l80, 24u32, 7308626840223228003i64)?;
                    ops::i32_store8(vm, 0, l80, 32u32, 110i32)?;
                    ops::i32_store8(vm, 0, l80, 33u32, 116i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, l80, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
                    l81 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                    l82 = s_i32_0;
                    ops::i32_store(vm, 0, l82, 0u32, l76)?;
                    ops::i32_store8(vm, 0, l82, 4u32, l77)?;
                    ops::i32_store(vm, 0, l82, 8u32, l81)?;
                    l83 = l82;
                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                    return Ok(l83);
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l55, 8u32)?;
                    l84 = s_i32_0;
                    l85 = l3;
                    l86 = 0i32;
                    l87 = l84;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                    l88 = s_i32_0;
                    ops::i32_store(vm, 0, l88, 0u32, l85)?;
                    ops::i32_store8(vm, 0, l88, 4u32, l86)?;
                    ops::i32_store(vm, 0, l88, 8u32, l87)?;
                    l89 = l88;
                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                    return Ok(l89);
                }
            }
            return Err(WasmTrap::Unreachable);
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l4, 4u32)?;
    'blk_15: {
        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
            l90 = l3;
            l91 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 48i32, host)?;
            l92 = s_i32_0;
            ops::i32_store(vm, 0, l92, 0u32, ops::i32_add(l92, 16i32))?;
            ops::i32_store(vm, 0, l92, 4u32, 32i32)?;
            ops::i32_store(vm, 0, l92, 8u32, 32i32)?;
            ops::i32_store(vm, 0, l92, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l92, 16u32, 4909051572709908820i64)?;
            ops::i64_store(vm, 0, l92, 24u32, 7308626840223228003i64)?;
            ops::i64_store(vm, 0, l92, 32u32, 7022359143660942446i64)?;
            ops::i64_store(vm, 0, l92, 40u32, 8749489599638892137i64)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 29i32, host)?;
            l93 = s_i32_1;
            ops::i32_store(vm, 0, l93, 0u32, ops::i32_add(l93, 16i32))?;
            ops::i32_store(vm, 0, l93, 4u32, 13i32)?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l93, 8u32, 13i32)?;
            ops::i32_store(vm, 0, l93, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l93, 16u32, 7232620925712097568i64)?;
            ops::i32_store8(vm, 0, l93, 24u32, 101i32)?;
            ops::i32_store8(vm, 0, l93, 25u32, 115i32)?;
            ops::i32_store8(vm, 0, l93, 26u32, 99i32)?;
            ops::i32_store8(vm, 0, l93, 27u32, 114i32)?;
            ops::i32_store8(vm, 0, l93, 28u32, 105i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l92, l93, host)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 33i32, host)?;
            l94 = s_i32_1;
            ops::i32_store(vm, 0, l94, 0u32, ops::i32_add(l94, 16i32))?;
            ops::i32_store(vm, 0, l94, 4u32, 17i32)?;
            ops::i32_store(vm, 0, l94, 8u32, 17i32)?;
            ops::i32_store(vm, 0, l94, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l94, 16u32, 7953674075600680048i64)?;
            ops::i64_store(vm, 0, l94, 24u32, 7237111017655640164i64)?;
            ops::i32_store8(vm, 0, l94, 32u32, 121i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, l94, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
            l95 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l96 = s_i32_0;
            ops::i32_store(vm, 0, l96, 0u32, l90)?;
            ops::i32_store8(vm, 0, l96, 4u32, l91)?;
            ops::i32_store(vm, 0, l96, 8u32, l95)?;
            l97 = l96;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l97);
        } else {
        }
    }
    l98 = l3;
    l99 = 1i32;
    l100 = l4;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
    l101 = s_i32_0;
    ops::i32_store(vm, 0, l101, 0u32, l98)?;
    ops::i32_store8(vm, 0, l101, 4u32, l99)?;
    ops::i32_store(vm, 0, l101, 8u32, l100)?;
    l102 = l101;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l102);
    }

    #[inline(never)]
    pub fn f_05e18cf757cb(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i64 = 0i64;
    let mut l7: i64 = 0i64;
    let mut l8: i32 = 0i32;
    let mut l9: i64 = 0i64;
    let mut l10: i64 = 0i64;
    let mut l11: i32 = 0i32;
    let mut l12: i64 = 0i64;
    let mut l13: i64 = 0i64;
    let mut l14: i32 = 0i32;
    let mut l15: i64 = 0i64;
    let mut l16: i64 = 0i64;
    let mut l17: i32 = 0i32;
    let mut l18: i64 = 0i64;
    let mut l19: i64 = 0i64;
    let mut l20: i32 = 0i32;
    let mut l21: i64 = 0i64;
    let mut l22: i64 = 0i64;
    let mut l23: i32 = 0i32;
    let mut l24: i64 = 0i64;
    let mut l25: i64 = 0i64;
    let mut l26: i32 = 0i32;
    let mut l27: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l0, 12u32)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l3 = l1;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l3);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l0, 16u32)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, s_i32_0, host)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, ops::i64_add(ops::i64_extend_i32_u(s_i32_0), 4i64), host)?;
    l5 = s_i32_0;
    l6 = 1116050i64;
    l7 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l8 = s_i32_1;
    ops::i64_store(vm, 0, l8, 0u32, l6)?;
    ops::i64_store(vm, 0, l8, 8u32, l7)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l5, l8, host)?;
    l9 = 1114753i64;
    l10 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l11 = s_i32_1;
    ops::i64_store(vm, 0, l11, 0u32, l9)?;
    ops::i64_store(vm, 0, l11, 8u32, l10)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l5, l11, host)?;
    l12 = 1114315i64;
    l13 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l14 = s_i32_1;
    ops::i64_store(vm, 0, l14, 0u32, l12)?;
    ops::i64_store(vm, 0, l14, 8u32, l13)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l4, l14, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            l15 = 1114367i64;
            l16 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l17 = s_i32_1;
            ops::i64_store(vm, 0, l17, 0u32, l15)?;
            ops::i64_store(vm, 0, l17, 8u32, l16)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l4, l17, host)?;
            'blk_3: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    l18 = 1114728i64;
                    l19 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l20 = s_i32_1;
                    ops::i64_store(vm, 0, l20, 0u32, l18)?;
                    ops::i64_store(vm, 0, l20, 8u32, l19)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l4, l20, host)?;
                    'blk_4: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            l21 = 1116351i64;
                            l22 = 0i64;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l23 = s_i32_1;
                            ops::i64_store(vm, 0, l23, 0u32, l21)?;
                            ops::i64_store(vm, 0, l23, 8u32, l22)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l4, l23, host)?;
                        }
                    }
                }
            }
        }
    }
    'blk_5: {
        if s_i32_0 != 0 {
            l24 = 1114367i64;
            l25 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l26 = s_i32_1;
            ops::i64_store(vm, 0, l26, 0u32, l24)?;
            ops::i64_store(vm, 0, l26, 8u32, l25)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l5, l26, host)?;
        } else {
        }
    }
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l5, l4, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l5, l1, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l5, host)?;
    l27 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l27);
    }

    #[inline(never)]
    pub fn f_43b52f547b0a(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l26: i64 = 0i64;
    let mut l27: i32 = 0i32;
    let mut l28: i32 = 0i32;
    let mut l29: i32 = 0i32;
    let mut l30: i32 = 0i32;
    let mut l31: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l1, host)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l3 = l0;
            l4 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 54i32, host)?;
            l5 = s_i32_0;
            ops::i32_store(vm, 0, l5, 0u32, ops::i32_add(l5, 16i32))?;
            ops::i32_store(vm, 0, l5, 4u32, 38i32)?;
            ops::i32_store(vm, 0, l5, 8u32, 38i32)?;
            ops::i32_store(vm, 0, l5, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l5, 16u32, 2334106421097295433i64)?;
            ops::i64_store(vm, 0, l5, 24u32, 7074430872181766483i64)?;
            ops::i64_store(vm, 0, l5, 32u32, 8317987022784655212i64)?;
            ops::i64_store(vm, 0, l5, 40u32, 8389754633415958644i64)?;
            ops::i32_store8(vm, 0, l5, 48u32, 32i32)?;
            ops::i32_store8(vm, 0, l5, 49u32, 110i32)?;
            ops::i32_store8(vm, 0, l5, 50u32, 111i32)?;
            ops::i32_store8(vm, 0, l5, 51u32, 100i32)?;
            ops::i32_store8(vm, 0, l5, 52u32, 101i32)?;
            ops::i32_store8(vm, 0, l5, 53u32, 32i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 29i32, host)?;
            l6 = s_i32_1;
            ops::i32_store(vm, 0, l6, 0u32, ops::i32_add(l6, 16i32))?;
            ops::i32_store(vm, 0, l6, 4u32, 13i32)?;
            ops::i32_store(vm, 0, l6, 8u32, 13i32)?;
            ops::i32_store(vm, 0, l6, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l6, 16u32, 7152877766753403977i64)?;
            ops::i32_store8(vm, 0, l6, 24u32, 32i32)?;
            ops::i32_store8(vm, 0, l6, 25u32, 54i32)?;
            ops::i32_store8(vm, 0, l6, 26u32, 52i32)?;
            ops::i32_store8(vm, 0, l6, 27u32, 49i32)?;
            ops::i32_store8(vm, 0, l6, 28u32, 32i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l5, l6, host)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 31i32, host)?;
            l7 = s_i32_1;
            ops::i32_store(vm, 0, l7, 0u32, ops::i32_add(l7, 16i32))?;
            ops::i32_store(vm, 0, l7, 4u32, 15i32)?;
            ops::i32_store(vm, 0, l7, 8u32, 15i32)?;
            ops::i32_store(vm, 0, l7, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l7, 16u32, 7166182913848797552i64)?;
            ops::i32_store8(vm, 0, l7, 24u32, 114i32)?;
            ops::i32_store8(vm, 0, l7, 25u32, 105i32)?;
            ops::i32_store8(vm, 0, l7, 26u32, 112i32)?;
            ops::i32_store8(vm, 0, l7, 27u32, 116i32)?;
            ops::i32_store8(vm, 0, l7, 28u32, 105i32)?;
            ops::i32_store8(vm, 0, l7, 29u32, 111i32)?;
            ops::i32_store8(vm, 0, l7, 30u32, 110i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, l7, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
            l8 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l9 = s_i32_0;
            ops::i32_store(vm, 0, l9, 0u32, l3)?;
            ops::i32_store8(vm, 0, l9, 4u32, l4)?;
            ops::i32_store(vm, 0, l9, 8u32, l8)?;
            l10 = l9;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l10);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l0, host)?;
    l11 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l11, 0u32)?;
    l12 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l11, 4u32)?;
    'blk_2: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l13 = l12;
            l14 = 0i32;
            s_i32_0 = ops::i32_load(vm, 0, l11, 12u32)?;
            l15 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l16 = s_i32_0;
            ops::i32_store(vm, 0, l16, 0u32, l13)?;
            ops::i32_store8(vm, 0, l16, 4u32, l14)?;
            ops::i32_store(vm, 0, l16, 8u32, l15)?;
            l17 = l16;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l17);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l11, 8u32)?;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
    'blk_3: {
        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
            l18 = l12;
            l19 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 58i32, host)?;
            l20 = s_i32_0;
            ops::i32_store(vm, 0, l20, 0u32, ops::i32_add(l20, 16i32))?;
            ops::i32_store(vm, 0, l20, 4u32, 42i32)?;
            ops::i32_store(vm, 0, l20, 8u32, 42i32)?;
            ops::i32_store(vm, 0, l20, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l20, 16u32, 8223700941521445187i64)?;
            ops::i64_store(vm, 0, l20, 24u32, 4909035153133630309i64)?;
            ops::i64_store(vm, 0, l20, 32u32, 7597607967075475555i64)?;
            ops::i64_store(vm, 0, l20, 40u32, 8317701428867047534i64)?;
            ops::i64_store(vm, 0, l20, 48u32, 8101242494674608244i64)?;
            ops::i32_store8(vm, 0, l20, 56u32, 116i32)?;
            ops::i32_store8(vm, 0, l20, 57u32, 121i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 29i32, host)?;
            l21 = s_i32_1;
            ops::i32_store(vm, 0, l21, 0u32, ops::i32_add(l21, 16i32))?;
            ops::i32_store(vm, 0, l21, 4u32, 13i32)?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l21, 8u32, 13i32)?;
            ops::i32_store(vm, 0, l21, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l21, 16u32, 2336635332503098144i64)?;
            ops::i32_store8(vm, 0, l21, 24u32, 103i32)?;
            ops::i32_store8(vm, 0, l21, 25u32, 114i32)?;
            ops::i32_store8(vm, 0, l21, 26u32, 97i32)?;
            ops::i32_store8(vm, 0, l21, 27u32, 112i32)?;
            ops::i32_store8(vm, 0, l21, 28u32, 104i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l20, l21, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
            l22 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l23 = s_i32_0;
            ops::i32_store(vm, 0, l23, 0u32, l18)?;
            ops::i32_store8(vm, 0, l23, 4u32, l19)?;
            ops::i32_store(vm, 0, l23, 8u32, l22)?;
            l24 = l23;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l24);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l11, 8u32)?;
    l25 = s_i32_0;
    l26 = 0i64;
    s_i32_1 = ops::i32_load(vm, 0, l25, 4u32)?;
    'blk_4: {
        if ops::i64_lt_u(l26, ops::i64_extend_i32_u(s_i32_1)) != 0 {
            l27 = 1i32;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l25, l26, host)?;
            l28 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l29 = s_i32_0;
            ops::i32_store8(vm, 0, l29, 0u32, l27)?;
            ops::i32_store(vm, 0, l29, 4u32, l28)?;
            s_i32_0 = l29;
        } else {
            l30 = 0i32;
            l31 = 0i64;
            l32 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l33 = s_i32_0;
            ops::i64_store(vm, 0, l33, 0u32, l31)?;
            ops::i64_store(vm, 0, l33, 8u32, l32)?;
            l34 = l33;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l35 = s_i32_0;
            ops::i32_store8(vm, 0, l35, 0u32, l30)?;
            ops::i32_store(vm, 0, l35, 4u32, l34)?;
            s_i32_0 = l35;
        }
    }
    l36 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l36, 0u32)?;
    'blk_5: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l36, 4u32)?;
            l37 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l1, l37, host)?;
            'blk_6: {
                if s_i32_0 != 0 {
                    l38 = l12;
                    l39 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 46i32, host)?;
                    vm.deduct_1(host)?;
                    l40 = s_i32_0;
                    ops::i32_store(vm, 0, l40, 0u32, ops::i32_add(l40, 16i32))?;
                    ops::i32_store(vm, 0, l40, 4u32, 30i32)?;
                    ops::i32_store(vm, 0, l40, 8u32, 30i32)?;
                    ops::i32_store(vm, 0, l40, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l40, 16u32, 8389754676633104196i64)?;
                    ops::i64_store(vm, 0, l40, 24u32, 2333783937990094880i64)?;
                    ops::i64_store(vm, 0, l40, 32u32, 7305815396252202038i64)?;
                    ops::i32_store8(vm, 0, l40, 40u32, 101i32)?;
                    ops::i32_store8(vm, 0, l40, 41u32, 100i32)?;
                    ops::i32_store8(vm, 0, l40, 42u32, 115i32)?;
                    ops::i32_store8(vm, 0, l40, 43u32, 32i32)?;
                    ops::i32_store8(vm, 0, l40, 44u32, 97i32)?;
                    ops::i32_store8(vm, 0, l40, 45u32, 99i32)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 29i32, host)?;
                    l41 = s_i32_1;
                    ops::i32_store(vm, 0, l41, 0u32, ops::i32_add(l41, 16i32))?;
                    ops::i32_store(vm, 0, l41, 4u32, 13i32)?;
                    ops::i32_store(vm, 0, l41, 8u32, 13i32)?;
                    ops::i32_store(vm, 0, l41, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l41, 16u32, 7956013501170215284i64)?;
                    ops::i32_store8(vm, 0, l41, 24u32, 110i32)?;
                    ops::i32_store8(vm, 0, l41, 25u32, 101i32)?;
                    ops::i32_store8(vm, 0, l41, 26u32, 100i32)?;
                    ops::i32_store8(vm, 0, l41, 27u32, 32i32)?;
                    ops::i32_store8(vm, 0, l41, 28u32, 83i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l40, l41, host)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 36i32, host)?;
                    l42 = s_i32_1;
                    ops::i32_store(vm, 0, l42, 0u32, ops::i32_add(l42, 16i32))?;
                    ops::i32_store(vm, 0, l42, 4u32, 20i32)?;
                    ops::i32_store(vm, 0, l42, 8u32, 20i32)?;
                    ops::i32_store(vm, 0, l42, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l42, 16u32, 8243593297150636921i64)?;
                    ops::i64_store(vm, 0, l42, 24u32, 8097875045732872289i64)?;
                    ops::i32_store8(vm, 0, l42, 32u32, 115i32)?;
                    ops::i32_store8(vm, 0, l42, 33u32, 104i32)?;
                    ops::i32_store8(vm, 0, l42, 34u32, 111i32)?;
                    ops::i32_store8(vm, 0, l42, 35u32, 116i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, l42, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
                    l43 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                    l44 = s_i32_0;
                    ops::i32_store(vm, 0, l44, 0u32, l38)?;
                    ops::i32_store8(vm, 0, l44, 4u32, l39)?;
                    ops::i32_store(vm, 0, l44, 8u32, l43)?;
                    l45 = l44;
                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                    return Ok(l45);
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l1, l37, host)?;
            'blk_7: {
                if s_i32_0 != 0 {
                    l46 = l12;
                    vm.deduct_1(host)?;
                    l47 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l48 = s_i32_0;
                    ops::i32_store(vm, 0, l48, 0u32, ops::i32_add(l48, 16i32))?;
                    ops::i32_store(vm, 0, l48, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l48, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l48, 12u32, 1i32)?;
                    l49 = l48;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                    l50 = s_i32_0;
                    ops::i32_store(vm, 0, l50, 0u32, l46)?;
                    ops::i32_store8(vm, 0, l50, 4u32, l47)?;
                    ops::i32_store(vm, 0, l50, 8u32, l49)?;
                    l51 = l50;
                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                    return Ok(l51);
                } else {
                }
            }
        } else {
        }
    }
    s_i32_0 = ops::i32_load8_u(vm, 0, l12, 12u32)?;
    vm.deduct_1(host)?;
    'blk_8: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l12, 16u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, s_i32_0, l1, host)?;
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_9: {
        if s_i32_0 != 0 {
            l52 = l12;
            l53 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l54 = s_i32_0;
            ops::i32_store(vm, 0, l54, 0u32, ops::i32_add(l54, 16i32))?;
            ops::i32_store(vm, 0, l54, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l54, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l54, 12u32, 1i32)?;
            l55 = l54;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l56 = s_i32_0;
            ops::i32_store(vm, 0, l56, 0u32, l52)?;
            ops::i32_store8(vm, 0, l56, 4u32, l53)?;
            ops::i32_store(vm, 0, l56, 8u32, l55)?;
            l57 = l56;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l57);
        } else {
        }
    }
    l58 = l12;
    l59 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
    l60 = s_i32_0;
    vm.memory_copy(0, 0, l60, l58, 20i32, host)?;
    ops::i32_store8(vm, 0, l60, 12u32, l59)?;
    l61 = l60;
    l62 = l1;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
    l63 = s_i32_0;
    vm.memory_copy(0, 0, l63, l61, 20i32, host)?;
    ops::i32_store(vm, 0, l63, 16u32, l62)?;
    l64 = l63;
    l65 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
    l66 = s_i32_0;
    vm.memory_copy(0, 0, l66, l64, 20i32, host)?;
    ops::i32_store8(vm, 0, l66, 4u32, l65)?;
    l67 = l66;
    l68 = l1;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
    l69 = s_i32_0;
    vm.memory_copy(0, 0, l69, l67, 20i32, host)?;
    ops::i32_store(vm, 0, l69, 8u32, l68)?;
    l70 = l69;
    l71 = l70;
    l72 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l73 = s_i32_0;
    ops::i32_store(vm, 0, l73, 0u32, ops::i32_add(l73, 16i32))?;
    ops::i32_store(vm, 0, l73, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l73, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l73, 12u32, 1i32)?;
    l74 = l73;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
    l75 = s_i32_0;
    ops::i32_store(vm, 0, l75, 0u32, l71)?;
    ops::i32_store8(vm, 0, l75, 4u32, l72)?;
    ops::i32_store(vm, 0, l75, 8u32, l74)?;
    l76 = l75;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l76);
    }

    #[inline(never)]
    pub fn f_c7ce7478b0d6(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    l3 = l0;
    s_i32_0 = ops::i32_load(vm, 0, l1, 0u32)?;
    l4 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
    l5 = s_i32_0;
    vm.memory_copy(0, 0, l5, l3, 20i32, host)?;
    ops::i32_store(vm, 0, l5, 0u32, l4)?;
    l6 = l5;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l6);
    }

    #[inline(never)]
    pub fn f_700cc0ff6f1d(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i64 = 0i64;
    let mut l4: i32 = 0i32;
    let mut l5: i64 = 0i64;
    let mut l6: i64 = 0i64;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i64 = 0i64;
    let mut l10: i32 = 0i32;
    let mut l11: i32 = 0i32;
    let mut l12: i32 = 0i32;
    let mut l13: i32 = 0i32;
    let mut l14: i64 = 0i64;
    let mut l15: i64 = 0i64;
    let mut l16: i32 = 0i32;
    let mut l17: i32 = 0i32;
    let mut l18: i64 = 0i64;
    let mut l19: i64 = 0i64;
    let mut l20: i32 = 0i32;
    let mut l21: i64 = 0i64;
    let mut l22: i32 = 0i32;
    let mut l23: i64 = 0i64;
    let mut l24: i64 = 0i64;
    let mut l25: i32 = 0i32;
    let mut l26: i32 = 0i32;
    let mut l27: i64 = 0i64;
    let mut l28: i32 = 0i32;
    let mut l29: i32 = 0i32;
    let mut l30: i32 = 0i32;
    let mut l31: i32 = 0i32;
    let mut l32: i32 = 0i32;
    let mut l33: i64 = 0i64;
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
    let mut l44: i32 = 0i32;
    let mut l45: i64 = 0i64;
    let mut l46: i32 = 0i32;
    let mut l47: i64 = 0i64;
    let mut l48: i64 = 0i64;
    let mut l49: i32 = 0i32;
    let mut l50: i32 = 0i32;
    let mut l51: i64 = 0i64;
    let mut l52: i32 = 0i32;
    let mut l53: i32 = 0i32;
    let mut l54: i32 = 0i32;
    let mut l55: i32 = 0i32;
    let mut l56: i64 = 0i64;
    let mut l57: i64 = 0i64;
    let mut l58: i32 = 0i32;
    let mut l59: i32 = 0i32;
    let mut l60: i64 = 0i64;
    let mut l61: i64 = 0i64;
    let mut l62: i32 = 0i32;
    let mut l63: i64 = 0i64;
    let mut l64: i32 = 0i32;
    let mut l65: i64 = 0i64;
    let mut l66: i64 = 0i64;
    let mut l67: i32 = 0i32;
    let mut l68: i32 = 0i32;
    let mut l69: i64 = 0i64;
    let mut l70: i32 = 0i32;
    let mut l71: i32 = 0i32;
    let mut l72: i32 = 0i32;
    let mut l73: i32 = 0i32;
    let mut l74: i32 = 0i32;
    let mut l75: i64 = 0i64;
    let mut l76: i64 = 0i64;
    let mut l77: i32 = 0i32;
    let mut l78: i32 = 0i32;
    let mut l79: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l3 = ops::i64_extend_i32_u(s_i32_0);
    'blk_1: {
        if ops::i64_ge_u(l1, l3) != 0 {
            l4 = 0i32;
            l5 = 0i64;
            l6 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l7 = s_i32_0;
            ops::i64_store(vm, 0, l7, 0u32, l5)?;
            ops::i64_store(vm, 0, l7, 8u32, l6)?;
            l8 = l7;
            l9 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l10 = s_i32_0;
            ops::i32_store(vm, 0, l10, 0u32, l8)?;
            ops::i64_store(vm, 0, l10, 8u32, l9)?;
            l11 = l10;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
            l12 = s_i32_0;
            ops::i32_store8(vm, 0, l12, 0u32, l4)?;
            ops::i32_store(vm, 0, l12, 4u32, l11)?;
            l13 = l12;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l13);
        } else {
        }
    }
    l14 = 1114112i64;
    l15 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l16 = s_i32_2;
    ops::i64_store(vm, 0, l16, 0u32, l14)?;
    ops::i64_store(vm, 0, l16, 8u32, l15)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l1, l16, host)?;
    l17 = s_i32_0;
    l18 = 1114367i64;
    l19 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l20 = s_i32_1;
    ops::i64_store(vm, 0, l20, 0u32, l18)?;
    ops::i64_store(vm, 0, l20, 8u32, l19)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l17, l20, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            l21 = ops::i64_add(l1, 1i64);
            'blk_3: {
                if ops::i64_ge_u(l21, l3) != 0 {
                    l22 = 0i32;
                    l23 = 0i64;
                    l24 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l25 = s_i32_0;
                    ops::i64_store(vm, 0, l25, 0u32, l23)?;
                    ops::i64_store(vm, 0, l25, 8u32, l24)?;
                    l26 = l25;
                    l27 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l28 = s_i32_0;
                    ops::i32_store(vm, 0, l28, 0u32, l26)?;
                    ops::i64_store(vm, 0, l28, 8u32, l27)?;
                    l29 = l28;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                    l30 = s_i32_0;
                    ops::i32_store8(vm, 0, l30, 0u32, l22)?;
                    ops::i32_store(vm, 0, l30, 4u32, l29)?;
                    l31 = l30;
                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                    return Ok(l31);
                } else {
                }
            }
            l32 = 1i32;
            l33 = 1114112i64;
            l34 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l35 = s_i32_2;
            ops::i64_store(vm, 0, l35, 0u32, l33)?;
            ops::i64_store(vm, 0, l35, 8u32, l34)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l21, l35, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
            l36 = s_i32_0;
            l37 = ops::i64_add(l21, 1i64);
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l38 = s_i32_0;
            ops::i32_store(vm, 0, l38, 0u32, l36)?;
            ops::i64_store(vm, 0, l38, 8u32, l37)?;
            l39 = l38;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
            l40 = s_i32_0;
            ops::i32_store8(vm, 0, l40, 0u32, l32)?;
            ops::i32_store(vm, 0, l40, 4u32, l39)?;
            l41 = l40;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l41);
        } else {
        }
    }
    l42 = 1116351i64;
    l43 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l44 = s_i32_1;
    ops::i64_store(vm, 0, l44, 0u32, l42)?;
    ops::i64_store(vm, 0, l44, 8u32, l43)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l17, l44, host)?;
    'blk_4: {
        if s_i32_0 != 0 {
            l45 = ops::i64_add(l1, 1i64);
            'blk_5: {
                if ops::i64_ge_u(l45, l3) != 0 {
                    l46 = 0i32;
                    l47 = 0i64;
                    l48 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l49 = s_i32_0;
                    ops::i64_store(vm, 0, l49, 0u32, l47)?;
                    ops::i64_store(vm, 0, l49, 8u32, l48)?;
                    l50 = l49;
                    l51 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l52 = s_i32_0;
                    ops::i32_store(vm, 0, l52, 0u32, l50)?;
                    ops::i64_store(vm, 0, l52, 8u32, l51)?;
                    l53 = l52;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                    l54 = s_i32_0;
                    ops::i32_store8(vm, 0, l54, 0u32, l46)?;
                    vm.deduct_1(host)?;
                    ops::i32_store(vm, 0, l54, 4u32, l53)?;
                    l55 = l54;
                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                    return Ok(l55);
                } else {
                }
            }
            l56 = 1114112i64;
            l57 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l58 = s_i32_2;
            ops::i64_store(vm, 0, l58, 0u32, l56)?;
            ops::i64_store(vm, 0, l58, 8u32, l57)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l45, l58, host)?;
            l59 = s_i32_0;
            l60 = 1114367i64;
            l61 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l62 = s_i32_1;
            ops::i64_store(vm, 0, l62, 0u32, l60)?;
            ops::i64_store(vm, 0, l62, 8u32, l61)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l59, l62, host)?;
            'blk_6: {
                if s_i32_0 != 0 {
                    vm.deduct_1(host)?;
                    l63 = ops::i64_add(l1, 2i64);
                    'blk_7: {
                        if ops::i64_ge_u(l63, l3) != 0 {
                            l64 = 0i32;
                            l65 = 0i64;
                            l66 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l67 = s_i32_0;
                            ops::i64_store(vm, 0, l67, 0u32, l65)?;
                            ops::i64_store(vm, 0, l67, 8u32, l66)?;
                            l68 = l67;
                            l69 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l70 = s_i32_0;
                            ops::i32_store(vm, 0, l70, 0u32, l68)?;
                            ops::i64_store(vm, 0, l70, 8u32, l69)?;
                            l71 = l70;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                            l72 = s_i32_0;
                            ops::i32_store8(vm, 0, l72, 0u32, l64)?;
                            ops::i32_store(vm, 0, l72, 4u32, l71)?;
                            l73 = l72;
                            vm.set_mapped_i32(g_map, 0usize, l2)?;
                            return Ok(l73);
                        } else {
                        }
                    }
                    l74 = 1i32;
                    l75 = 1114112i64;
                    l76 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l77 = s_i32_2;
                    ops::i64_store(vm, 0, l77, 0u32, l75)?;
                    ops::i64_store(vm, 0, l77, 8u32, l76)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l63, l77, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
                    l78 = s_i32_0;
                    l79 = ops::i64_add(l63, 1i64);
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l80 = s_i32_0;
                    ops::i32_store(vm, 0, l80, 0u32, l78)?;
                    ops::i64_store(vm, 0, l80, 8u32, l79)?;
                    l81 = l80;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                    l82 = s_i32_0;
                    ops::i32_store8(vm, 0, l82, 0u32, l74)?;
                    ops::i32_store(vm, 0, l82, 4u32, l81)?;
                    l83 = l82;
                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                    return Ok(l83);
                } else {
                }
            }
            vm.deduct_1(host)?;
            l84 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l59, host)?;
            l85 = s_i32_0;
            l86 = ops::i64_add(l45, 1i64);
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l87 = s_i32_0;
            ops::i32_store(vm, 0, l87, 0u32, l85)?;
            ops::i64_store(vm, 0, l87, 8u32, l86)?;
            l88 = l87;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
            l89 = s_i32_0;
            ops::i32_store8(vm, 0, l89, 0u32, l84)?;
            ops::i32_store(vm, 0, l89, 4u32, l88)?;
            l90 = l89;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l90);
        } else {
        }
    }
    l91 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l17, host)?;
    l92 = s_i32_0;
    l93 = ops::i64_add(l1, 1i64);
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l94 = s_i32_0;
    ops::i32_store(vm, 0, l94, 0u32, l92)?;
    ops::i64_store(vm, 0, l94, 8u32, l93)?;
    l95 = l94;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
    l96 = s_i32_0;
    ops::i32_store8(vm, 0, l96, 0u32, l91)?;
    ops::i32_store(vm, 0, l96, 4u32, l95)?;
    l97 = l96;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l97);
    }

    #[inline(never)]
    pub fn f_d0c080b7bdb2(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = p2;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i64 = 0i64;
    let mut l6: i64 = 0i64;
    let mut l7: i64 = 0i64;
    let mut l8: i32 = 0i32;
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
    let mut l20: i32 = 0i32;
    let mut l21: i64 = 0i64;
    let mut l22: i64 = 0i64;
    let mut l23: i32 = 0i32;
    let mut l24: i64 = 0i64;
    let mut l25: i64 = 0i64;
    let mut l26: i32 = 0i32;
    let mut l27: i64 = 0i64;
    let mut l28: i64 = 0i64;
    let mut l29: i32 = 0i32;
    let mut l30: i32 = 0i32;
    let mut l31: i32 = 0i32;
    let mut l32: i32 = 0i32;
    let mut l33: i64 = 0i64;
    let mut l34: i64 = 0i64;
    let mut l35: i32 = 0i32;
    let mut l36: i64 = 0i64;
    let mut l37: i64 = 0i64;
    let mut l38: i32 = 0i32;
    let mut l39: i64 = 0i64;
    let mut l40: i64 = 0i64;
    let mut l41: i32 = 0i32;
    let mut l42: i32 = 0i32;
    let mut l43: i32 = 0i32;
    let mut l44: i64 = 0i64;
    let mut l45: i64 = 0i64;
    let mut l46: i32 = 0i32;
    let mut l47: i64 = 0i64;
    let mut l48: i64 = 0i64;
    let mut l49: i32 = 0i32;
    let mut l50: i64 = 0i64;
    let mut l51: i64 = 0i64;
    let mut l52: i32 = 0i32;
    let mut l53: i32 = 0i32;
    let mut l54: i32 = 0i32;
    let mut l55: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l3 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, 16i64, host)?;
    l4 = s_i32_0;
    l5 = l1;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l5, l2)) != 0 {
                break 'blk_1;
            }
            l6 = 1114112i64;
            l7 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l8 = s_i32_2;
            ops::i64_store(vm, 0, l8, 0u32, l6)?;
            ops::i64_store(vm, 0, l8, 8u32, l7)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l0, l5, l8, host)?;
            l9 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l9, host)?;
            l10 = s_i32_0;
            'blk_3: {
                if ops::i32_eq(l10, 255i32) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = ops::i32_eq(l10, 2239i32);
                }
            }
            'blk_4: {
                if s_i32_0 != 0 {
                    s_i64_0 = dispatch.call_p_i32_i64_i64_ret_i64(vm, c_map, 5usize, l0, l5, l2, host)?;
                    l5 = s_i64_0;
                    continue 'blk_2;
                } else {
                }
            }
            'blk_5: {
                if ops::i32_eq(l10, 246i32) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = ops::i32_eq(l10, 247i32);
                }
            }
            'blk_6: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    'blk_7: {
                        if ops::i32_eq(l10, 249i32) != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_0 = ops::i32_eq(l10, 250i32);
                        }
                    }
                }
            }
            'blk_8: {
                if s_i32_0 != 0 {
                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 6usize, l0, l5, host)?;
                    l5 = s_i64_0;
                    'blk_9: {
                        if ops::i64_gt_u(l5, l2) != 0 {
                            l5 = l2;
                        } else {
                        }
                    }
                    continue 'blk_2;
                } else {
                }
            }
            'blk_10: {
                if ops::i32_eq(l10, 203i32) != 0 {
                    l5 = ops::i64_add(l5, 1i64);
                    'blk_11: {
                        'blk_12: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_eqz(ops::i64_lt_u(l5, l2)) != 0 {
                                break 'blk_11;
                            }
                            l11 = 1114112i64;
                            l12 = 0i64;
                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l13 = s_i32_2;
                            ops::i64_store(vm, 0, l13, 0u32, l11)?;
                            ops::i64_store(vm, 0, l13, 8u32, l12)?;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l0, l5, l13, host)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
                            l14 = s_i32_0;
                            l5 = ops::i64_add(l5, 1i64);
                            'blk_13: {
                                if ops::i32_eq(l14, 204i32) != 0 {
                                    break 'blk_11;
                                } else {
                                }
                            }
                            continue 'blk_12;
                            break 'blk_12;
                        }
                    }
                    continue 'blk_2;
                } else {
                }
            }
            'blk_14: {
                if ops::i32_eq(l10, 270i32) != 0 {
                    l15 = 1114382i64;
                    l16 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l17 = s_i32_2;
                    ops::i64_store(vm, 0, l17, 0u32, l15)?;
                    ops::i64_store(vm, 0, l17, 8u32, l16)?;
                    l18 = 1114383i64;
                    l19 = 0i64;
                    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l20 = s_i32_3;
                    ops::i64_store(vm, 0, l20, 0u32, l18)?;
                    ops::i64_store(vm, 0, l20, 8u32, l19)?;
                    s_i64_0 = dispatch.call_p_i32_i64_i32_i32_ret_i64(vm, c_map, 7usize, l0, l5, l17, l20, host)?;
                    l5 = s_i64_0;
                    'blk_15: {
                        if ops::i64_gt_u(l5, l2) != 0 {
                            l5 = l2;
                        } else {
                        }
                    }
                    continue 'blk_2;
                } else {
                }
            }
            'blk_16: {
                if ops::i32_eq(l10, 260i32) != 0 {
                    l21 = 1114372i64;
                    l22 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l23 = s_i32_2;
                    ops::i64_store(vm, 0, l23, 0u32, l21)?;
                    ops::i64_store(vm, 0, l23, 8u32, l22)?;
                    l24 = 1114373i64;
                    l25 = 0i64;
                    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l26 = s_i32_3;
                    ops::i64_store(vm, 0, l26, 0u32, l24)?;
                    ops::i64_store(vm, 0, l26, 8u32, l25)?;
                    s_i64_0 = dispatch.call_p_i32_i64_i32_i32_ret_i64(vm, c_map, 7usize, l0, l5, l23, l26, host)?;
                    l5 = s_i64_0;
                    'blk_17: {
                        if ops::i64_gt_u(l5, l2) != 0 {
                            l5 = l2;
                        } else {
                        }
                    }
                    continue 'blk_2;
                } else {
                }
            }
            'blk_18: {
                if ops::i32_eq(l10, 2211i32) != 0 {
                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 6usize, l0, ops::i64_add(l5, 1i64), host)?;
                    l5 = s_i64_0;
                    'blk_19: {
                        if ops::i64_lt_u(l5, l2) != 0 {
                            l27 = 1114112i64;
                            l28 = 0i64;
                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l29 = s_i32_2;
                            ops::i64_store(vm, 0, l29, 0u32, l27)?;
                            ops::i64_store(vm, 0, l29, 8u32, l28)?;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l0, l5, l29, host)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
                            l30 = s_i32_0;
                            'blk_20: {
                                if ops::i32_eq(l30, 2240i32) != 0 {
                                    l5 = ops::i64_add(l5, 1i64);
                                } else {
                                    'blk_21: {
                                        if ops::i32_ne(l30, 270i32) != 0 {
                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 8usize, l0, l5, host)?;
                                            l31 = s_i32_0;
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l31, 0u32)?;
                                            'blk_22: {
                                                if s_i32_0 != 0 {
                                                    s_i32_0 = ops::i32_load(vm, 0, l31, 4u32)?;
                                                    l32 = s_i32_0;
                                                    s_i32_0 = ops::i32_load(vm, 0, l32, 0u32)?;
                                                    l33 = 1116354i64;
                                                    l34 = 0i64;
                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                    l35 = s_i32_1;
                                                    ops::i64_store(vm, 0, l35, 0u32, l33)?;
                                                    ops::i64_store(vm, 0, l35, 8u32, l34)?;
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, s_i32_0, l35, host)?;
                                                    'blk_23: {
                                                        if ops::i32_eqz(s_i32_0) != 0 {
                                                            s_i32_0 = ops::i32_load(vm, 0, l32, 0u32)?;
                                                            l36 = 1114711i64;
                                                            l37 = 0i64;
                                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                            l38 = s_i32_1;
                                                            ops::i64_store(vm, 0, l38, 0u32, l36)?;
                                                            ops::i64_store(vm, 0, l38, 8u32, l37)?;
                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, s_i32_0, l38, host)?;
                                                            s_i32_0 = ops::i32_eqz(s_i32_0);
                                                        } else {
                                                            s_i32_0 = 0i32;
                                                        }
                                                    }
                                                    'blk_24: {
                                                        if s_i32_0 != 0 {
                                                            s_i32_1 = ops::i32_load(vm, 0, l32, 0u32)?;
                                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l4, s_i32_1, host)?;
                                                        } else {
                                                        }
                                                    }
                                                    vm.deduct_1(host)?;
                                                    s_i64_0 = ops::i64_load(vm, 0, l32, 8u32)?;
                                                    l5 = s_i64_0;
                                                } else {
                                                }
                                            }
                                        } else {
                                        }
                                    }
                                }
                            }
                        } else {
                        }
                    }
                    continue 'blk_2;
                } else {
                }
            }
            'blk_25: {
                if ops::i32_eq(l10, 2673i32) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    'blk_26: {
                        if ops::i32_eq(l10, 2679i32) != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            'blk_27: {
                                if ops::i32_eq(l10, 2219i32) != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    'blk_28: {
                                        if ops::i32_eq(l10, 2227i32) != 0 {
                                            s_i32_0 = 1i32;
                                        } else {
                                            'blk_29: {
                                                if ops::i32_eq(l10, 2233i32) != 0 {
                                                    s_i32_0 = 1i32;
                                                } else {
                                                    s_i32_0 = ops::i32_eq(l10, 2197i32);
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
            'blk_30: {
                if s_i32_0 != 0 {
                    l5 = ops::i64_add(l5, 1i64);
                    'blk_31: {
                        if ops::i64_lt_u(l5, l2) != 0 {
                            l39 = 1114112i64;
                            l40 = 0i64;
                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l41 = s_i32_2;
                            ops::i64_store(vm, 0, l41, 0u32, l39)?;
                            vm.deduct_1(host)?;
                            ops::i64_store(vm, 0, l41, 8u32, l40)?;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l0, l5, l41, host)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
                            s_i32_0 = ops::i32_ne(s_i32_0, 270i32);
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    'blk_32: {
                        if s_i32_0 != 0 {
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 8usize, l0, l5, host)?;
                            l42 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l42, 0u32)?;
                            'blk_33: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l42, 4u32)?;
                                    l43 = s_i32_0;
                                    vm.deduct_1(host)?;
                                    s_i32_1 = ops::i32_load(vm, 0, l43, 0u32)?;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l4, s_i32_1, host)?;
                                    s_i64_0 = ops::i64_load(vm, 0, l43, 8u32)?;
                                    l5 = s_i64_0;
                                } else {
                                }
                            }
                        } else {
                        }
                    }
                    continue 'blk_2;
                } else {
                }
            }
            vm.deduct_1(host)?;
            'blk_34: {
                if ops::i32_eq(l10, 2202i32) != 0 {
                    l5 = ops::i64_add(l5, 1i64);
                    'blk_35: {
                        if ops::i64_lt_u(l5, l2) != 0 {
                            l44 = 1114112i64;
                            l45 = 0i64;
                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l46 = s_i32_2;
                            ops::i64_store(vm, 0, l46, 0u32, l44)?;
                            ops::i64_store(vm, 0, l46, 8u32, l45)?;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l0, l5, l46, host)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
                            'blk_36: {
                                if ops::i32_eq(s_i32_0, 316i32) != 0 {
                                    l5 = ops::i64_add(l5, 1i64);
                                } else {
                                    l47 = l5;
                                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 11usize, l0, l47, host)?;
                                    l48 = s_i64_0;
                                    vm.enter_call()?;
                                    let __call_res = Self::f_d0c080b7bdb2(vm, dispatch, g_map, c_map, l0, l47, l48, host);
                                    vm.exit_call();
                                    s_i32_0 = __call_res?;
                                    l49 = s_i32_0;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 12usize, l4, l49, host)?;
                                    l5 = l48;
                                }
                            }
                            'blk_37: {
                                if ops::i64_lt_u(l5, l2) != 0 {
                                    l50 = 1114112i64;
                                    l51 = 0i64;
                                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l52 = s_i32_2;
                                    ops::i64_store(vm, 0, l52, 0u32, l50)?;
                                    ops::i64_store(vm, 0, l52, 8u32, l51)?;
                                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l0, l5, l52, host)?;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
                                    s_i32_0 = ops::i32_ne(s_i32_0, 270i32);
                                } else {
                                    s_i32_0 = 0i32;
                                }
                            }
                            'blk_38: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 8usize, l0, l5, host)?;
                                    l53 = s_i32_0;
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l53, 0u32)?;
                                    'blk_39: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = ops::i32_load(vm, 0, l53, 4u32)?;
                                            l54 = s_i32_0;
                                            s_i32_1 = ops::i32_load(vm, 0, l54, 0u32)?;
                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l4, s_i32_1, host)?;
                                            s_i64_0 = ops::i64_load(vm, 0, l54, 8u32)?;
                                            l5 = s_i64_0;
                                        } else {
                                        }
                                    }
                                } else {
                                }
                            }
                        } else {
                        }
                    }
                    continue 'blk_2;
                } else {
                }
            }
            l5 = ops::i64_add(l5, 1i64);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, l4, host)?;
    l55 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l3)?;
    return Ok(l55);
    }

    #[inline(never)]
    pub fn f_72016b625000(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = p2;
    let mut l3: i32 = 0i32;
    let mut l4: i64 = 0i64;
    let mut l5: i64 = 0i64;
    let mut l6: i64 = 0i64;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i64 = 0i64;
    let mut l10: i64 = 0i64;
    let mut l11: i32 = 0i32;
    let mut l12: i64 = 0i64;
    let mut l13: i64 = 0i64;
    let mut l14: i32 = 0i32;
    let mut l15: i64 = 0i64;
    let mut l16: i64 = 0i64;
    let mut l17: i32 = 0i32;
    let mut l18: i64 = 0i64;
    let mut l19: i64 = 0i64;
    let mut l20: i32 = 0i32;
    let mut l21: i64 = 0i64;
    let mut l22: i64 = 0i64;
    let mut l23: i32 = 0i32;
    let mut l24: i32 = 0i32;
    let mut l25: i64 = 0i64;
    let mut l26: i32 = 0i32;
    let mut l27: i32 = 0i32;
    let mut l28: i64 = 0i64;
    let mut l29: i64 = 0i64;
    let mut l30: i32 = 0i32;
    let mut l31: i64 = 0i64;
    let mut l32: i64 = 0i64;
    let mut l33: i32 = 0i32;
    let mut l34: i32 = 0i32;
    let mut l35: i64 = 0i64;
    let mut l36: i64 = 0i64;
    let mut l37: i32 = 0i32;
    let mut l38: i32 = 0i32;
    let mut l39: i64 = 0i64;
    let mut l40: i64 = 0i64;
    let mut l41: i32 = 0i32;
    let mut l42: i64 = 0i64;
    let mut l43: i64 = 0i64;
    let mut l44: i32 = 0i32;
    let mut l45: i64 = 0i64;
    let mut l46: i64 = 0i64;
    let mut l47: i32 = 0i32;
    let mut l48: i32 = 0i32;
    let mut l49: i64 = 0i64;
    let mut l50: i64 = 0i64;
    let mut l51: i32 = 0i32;
    let mut l52: i64 = 0i64;
    let mut l53: i64 = 0i64;
    let mut l54: i32 = 0i32;
    let mut l55: i64 = 0i64;
    let mut l56: i64 = 0i64;
    let mut l57: i32 = 0i32;
    let mut l58: i64 = 0i64;
    let mut l59: i64 = 0i64;
    let mut l60: i32 = 0i32;
    let mut l61: i64 = 0i64;
    let mut l62: i32 = 0i32;
    let mut l63: i32 = 0i32;
    let mut l64: i64 = 0i64;
    let mut l65: i64 = 0i64;
    let mut l66: i32 = 0i32;
    let mut l67: i64 = 0i64;
    let mut l68: i32 = 0i32;
    let mut l69: i32 = 0i32;
    let mut l70: i64 = 0i64;
    let mut l71: i64 = 0i64;
    let mut l72: i32 = 0i32;
    let mut l73: i64 = 0i64;
    let mut l74: i64 = 0i64;
    let mut l75: i32 = 0i32;
    let mut l76: i64 = 0i64;
    let mut l77: i64 = 0i64;
    let mut l78: i32 = 0i32;
    let mut l79: i64 = 0i64;
    let mut l80: i32 = 0i32;
    let mut l81: i64 = 0i64;
    let mut l82: i64 = 0i64;
    let mut l83: i32 = 0i32;
    let mut l84: i64 = 0i64;
    let mut l85: i64 = 0i64;
    let mut l86: i32 = 0i32;
    let mut l87: i64 = 0i64;
    let mut l88: i32 = 0i32;
    let mut l89: i64 = 0i64;
    let mut l90: i64 = 0i64;
    let mut l91: i32 = 0i32;
    let mut l92: i64 = 0i64;
    let mut l93: i64 = 0i64;
    let mut l94: i32 = 0i32;
    let mut l95: i64 = 0i64;
    let mut l96: i32 = 0i32;
    let mut l97: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i64_2: i64 = 0i64;
    let mut s_i32_3: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l3 = s_i32_0;
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, l1, host)?;
    l4 = s_i64_0;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l4, l2)) != 0 {
                break 'blk_1;
            }
            l5 = 1114112i64;
            l6 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l7 = s_i32_2;
            ops::i64_store(vm, 0, l7, 0u32, l5)?;
            ops::i64_store(vm, 0, l7, 8u32, l6)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l0, l4, l7, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
            l8 = s_i32_0;
            'blk_3: {
                if ops::i32_eq(l8, 255i32) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = ops::i32_eq(l8, 2239i32);
                }
            }
            'blk_4: {
                if s_i32_0 != 0 {
                    s_i64_0 = dispatch.call_p_i32_i64_i64_ret_i64(vm, c_map, 5usize, l0, l4, l2, host)?;
                    l4 = s_i64_0;
                    continue 'blk_2;
                } else {
                }
            }
            'blk_5: {
                if ops::i32_eq(l8, 246i32) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = ops::i32_eq(l8, 247i32);
                }
            }
            'blk_6: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    'blk_7: {
                        if ops::i32_eq(l8, 249i32) != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_0 = ops::i32_eq(l8, 250i32);
                        }
                    }
                }
            }
            'blk_8: {
                if s_i32_0 != 0 {
                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, l4, host)?;
                    l4 = s_i64_0;
                    continue 'blk_2;
                } else {
                }
            }
            'blk_9: {
                if ops::i32_eq(l8, 270i32) != 0 {
                    l9 = 1114382i64;
                    l10 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l11 = s_i32_2;
                    ops::i64_store(vm, 0, l11, 0u32, l9)?;
                    ops::i64_store(vm, 0, l11, 8u32, l10)?;
                    l12 = 1114383i64;
                    l13 = 0i64;
                    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l14 = s_i32_3;
                    ops::i64_store(vm, 0, l14, 0u32, l12)?;
                    ops::i64_store(vm, 0, l14, 8u32, l13)?;
                    s_i64_0 = dispatch.call_p_i32_i64_i32_i32_ret_i64(vm, c_map, 6usize, l0, l4, l11, l14, host)?;
                    l4 = s_i64_0;
                    continue 'blk_2;
                } else {
                }
            }
            'blk_10: {
                if ops::i32_eq(l8, 260i32) != 0 {
                    l15 = 1114372i64;
                    l16 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l17 = s_i32_2;
                    ops::i64_store(vm, 0, l17, 0u32, l15)?;
                    ops::i64_store(vm, 0, l17, 8u32, l16)?;
                    l18 = 1114373i64;
                    l19 = 0i64;
                    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l20 = s_i32_3;
                    ops::i64_store(vm, 0, l20, 0u32, l18)?;
                    ops::i64_store(vm, 0, l20, 8u32, l19)?;
                    s_i64_0 = dispatch.call_p_i32_i64_i32_i32_ret_i64(vm, c_map, 6usize, l0, l4, l17, l20, host)?;
                    l4 = s_i64_0;
                    continue 'blk_2;
                } else {
                }
            }
            'blk_11: {
                if ops::i32_eq(l8, 203i32) != 0 {
                    l4 = ops::i64_add(l4, 1i64);
                    'blk_12: {
                        'blk_13: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_eqz(ops::i64_lt_u(l4, l2)) != 0 {
                                break 'blk_12;
                            }
                            l21 = 1114112i64;
                            l22 = 0i64;
                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l23 = s_i32_2;
                            ops::i64_store(vm, 0, l23, 0u32, l21)?;
                            ops::i64_store(vm, 0, l23, 8u32, l22)?;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l0, l4, l23, host)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
                            l24 = s_i32_0;
                            l4 = ops::i64_add(l4, 1i64);
                            'blk_14: {
                                if ops::i32_eq(l24, 204i32) != 0 {
                                    break 'blk_12;
                                } else {
                                }
                            }
                            continue 'blk_13;
                            break 'blk_13;
                        }
                    }
                    continue 'blk_2;
                } else {
                }
            }
            'blk_15: {
                if ops::i32_eq(l8, 2203i32) != 0 {
                    l25 = ops::i64_add(l4, 2i64);
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l0, l25, host)?;
                    l26 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l26, 0u32)?;
                    'blk_16: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l26, 4u32)?;
                            l27 = s_i32_0;
                            s_i64_0 = ops::i64_load(vm, 0, l27, 8u32)?;
                            l25 = s_i64_0;
                        } else {
                        }
                    }
                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 8usize, l0, l25, host)?;
                    l28 = s_i64_0;
                    'blk_17: {
                        if ops::i64_lt_u(l28, l2) != 0 {
                            s_i64_0 = l28;
                        } else {
                            s_i64_0 = l2;
                        }
                    }
                    l29 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 9usize, l0, l25, l29, host)?;
                    'blk_18: {
                        if s_i32_0 != 0 {
                            l30 = 1i32;
                            vm.set_mapped_i32(g_map, 0usize, l3)?;
                            return Ok(l30);
                        } else {
                        }
                    }
                    l25 = l28;
                    'blk_19: {
                        if ops::i64_lt_u(l25, l2) != 0 {
                            l31 = 1114112i64;
                            l32 = 0i64;
                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l33 = s_i32_2;
                            ops::i64_store(vm, 0, l33, 0u32, l31)?;
                            ops::i64_store(vm, 0, l33, 8u32, l32)?;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l0, l25, l33, host)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
                            s_i32_0 = ops::i32_eq(s_i32_0, 270i32);
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    'blk_20: {
                        if s_i32_0 != 0 {
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 10usize, l0, l25, host)?;
                            l34 = s_i32_0;
                            s_i64_0 = ops::i64_load(vm, 0, l34, 8u32)?;
                            l25 = s_i64_0;
                        } else {
                        }
                    }
                    'blk_21: {
                        'blk_22: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_eqz(ops::i64_lt_u(l25, l2)) != 0 {
                                break 'blk_21;
                            }
                            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, l25, host)?;
                            l25 = s_i64_0;
                            'blk_23: {
                                if ops::i64_ge_u(l25, l2) != 0 {
                                    break 'blk_21;
                                } else {
                                }
                            }
                            l35 = 1114112i64;
                            l36 = 0i64;
                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l37 = s_i32_2;
                            ops::i64_store(vm, 0, l37, 0u32, l35)?;
                            ops::i64_store(vm, 0, l37, 8u32, l36)?;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l0, l25, l37, host)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
                            l38 = s_i32_0;
                            'blk_24: {
                                if ops::i32_eq(l38, 274i32) != 0 {
                                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, ops::i64_add(l25, 1i64), host)?;
                                    l25 = s_i64_0;
                                } else {
                                    'blk_25: {
                                        if ops::i32_ne(l38, 2205i32) != 0 {
                                            break 'blk_21;
                                        } else {
                                        }
                                    }
                                }
                            }
                            'blk_26: {
                                if ops::i64_ge_u(l25, l2) != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    l39 = 1114112i64;
                                    l40 = 0i64;
                                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l41 = s_i32_2;
                                    ops::i64_store(vm, 0, l41, 0u32, l39)?;
                                    ops::i64_store(vm, 0, l41, 8u32, l40)?;
                                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l0, l25, l41, host)?;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
                                    s_i32_0 = ops::i32_ne(s_i32_0, 2205i32);
                                }
                            }
                            'blk_27: {
                                if s_i32_0 != 0 {
                                    break 'blk_21;
                                } else {
                                }
                            }
                            l25 = ops::i64_add(l25, 1i64);
                            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 8usize, l0, l25, host)?;
                            l42 = s_i64_0;
                            'blk_28: {
                                if ops::i64_lt_u(l42, l2) != 0 {
                                    s_i64_0 = l42;
                                } else {
                                    s_i64_0 = l2;
                                }
                            }
                            l43 = s_i64_0;
                            s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 9usize, l0, l25, l43, host)?;
                            'blk_29: {
                                if s_i32_0 != 0 {
                                    l44 = 1i32;
                                    vm.set_mapped_i32(g_map, 0usize, l3)?;
                                    return Ok(l44);
                                } else {
                                }
                            }
                            l25 = l42;
                            'blk_30: {
                                if ops::i64_lt_u(l25, l2) != 0 {
                                    l45 = 1114112i64;
                                    l46 = 0i64;
                                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l47 = s_i32_2;
                                    ops::i64_store(vm, 0, l47, 0u32, l45)?;
                                    ops::i64_store(vm, 0, l47, 8u32, l46)?;
                                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l0, l25, l47, host)?;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
                                    s_i32_0 = ops::i32_eq(s_i32_0, 270i32);
                                } else {
                                    s_i32_0 = 0i32;
                                }
                            }
                            'blk_31: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 10usize, l0, l25, host)?;
                                    l48 = s_i32_0;
                                    s_i64_0 = ops::i64_load(vm, 0, l48, 8u32)?;
                                    l25 = s_i64_0;
                                } else {
                                }
                            }
                            continue 'blk_22;
                            break 'blk_22;
                        }
                    }
                    l49 = 1116315i64;
                    l50 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l51 = s_i32_2;
                    ops::i64_store(vm, 0, l51, 0u32, l49)?;
                    ops::i64_store(vm, 0, l51, 8u32, l50)?;
                    l52 = 1116316i64;
                    l53 = 0i64;
                    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l54 = s_i32_3;
                    ops::i64_store(vm, 0, l54, 0u32, l52)?;
                    ops::i64_store(vm, 0, l54, 8u32, l53)?;
                    s_i64_0 = dispatch.call_p_i32_i64_i32_i32_ret_i64(vm, c_map, 6usize, l0, l4, l51, l54, host)?;
                    l4 = s_i64_0;
                    continue 'blk_2;
                } else {
                }
            }
            vm.deduct_1(host)?;
            'blk_32: {
                if ops::i32_eq(l8, 2240i32) != 0 {
                    l55 = 1116352i64;
                    l56 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l57 = s_i32_2;
                    ops::i64_store(vm, 0, l57, 0u32, l55)?;
                    ops::i64_store(vm, 0, l57, 8u32, l56)?;
                    l58 = 1116353i64;
                    l59 = 0i64;
                    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l60 = s_i32_3;
                    ops::i64_store(vm, 0, l60, 0u32, l58)?;
                    ops::i64_store(vm, 0, l60, 8u32, l59)?;
                    s_i64_0 = dispatch.call_p_i32_i64_i32_i32_ret_i64(vm, c_map, 6usize, l0, l4, l57, l60, host)?;
                    l4 = s_i64_0;
                    continue 'blk_2;
                } else {
                }
            }
            'blk_33: {
                if ops::i32_eq(l8, 2199i32) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = ops::i32_eq(l8, 2200i32);
                }
            }
            'blk_34: {
                if s_i32_0 != 0 {
                    l61 = ops::i64_add(l4, 1i64);
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l0, l61, host)?;
                    l62 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l62, 0u32)?;
                    'blk_35: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l62, 4u32)?;
                            l63 = s_i32_0;
                            s_i64_0 = ops::i64_load(vm, 0, l63, 8u32)?;
                            l61 = s_i64_0;
                        } else {
                        }
                    }
                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 8usize, l0, l61, host)?;
                    l64 = s_i64_0;
                    'blk_36: {
                        if ops::i64_lt_u(l64, l2) != 0 {
                            s_i64_0 = l64;
                        } else {
                            s_i64_0 = l2;
                        }
                    }
                    l65 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 9usize, l0, l61, l65, host)?;
                    'blk_37: {
                        if s_i32_0 != 0 {
                            l66 = 1i32;
                            vm.set_mapped_i32(g_map, 0usize, l3)?;
                            return Ok(l66);
                        } else {
                        }
                    }
                    l4 = l64;
                    continue 'blk_2;
                } else {
                }
            }
            'blk_38: {
                if ops::i32_eq(l8, 2223i32) != 0 {
                    l67 = ops::i64_add(l4, 3i64);
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l0, l67, host)?;
                    l68 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l68, 0u32)?;
                    'blk_39: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l68, 4u32)?;
                            l69 = s_i32_0;
                            s_i64_0 = ops::i64_load(vm, 0, l69, 8u32)?;
                            l67 = s_i64_0;
                        } else {
                        }
                    }
                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 8usize, l0, l67, host)?;
                    l70 = s_i64_0;
                    'blk_40: {
                        if ops::i64_lt_u(l70, l2) != 0 {
                            s_i64_0 = l70;
                        } else {
                            s_i64_0 = l2;
                        }
                    }
                    l71 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 9usize, l0, l67, l71, host)?;
                    'blk_41: {
                        if s_i32_0 != 0 {
                            l72 = 1i32;
                            vm.set_mapped_i32(g_map, 0usize, l3)?;
                            return Ok(l72);
                        } else {
                        }
                    }
                    l4 = l70;
                    continue 'blk_2;
                } else {
                }
            }
            'blk_42: {
                if ops::i32_eq(l8, 2217i32) != 0 {
                    l73 = 1116329i64;
                    l74 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l75 = s_i32_2;
                    ops::i64_store(vm, 0, l75, 0u32, l73)?;
                    ops::i64_store(vm, 0, l75, 8u32, l74)?;
                    l76 = 1116330i64;
                    l77 = 0i64;
                    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l78 = s_i32_3;
                    ops::i64_store(vm, 0, l78, 0u32, l76)?;
                    ops::i64_store(vm, 0, l78, 8u32, l77)?;
                    s_i64_0 = dispatch.call_p_i32_i64_i32_i32_ret_i64(vm, c_map, 6usize, l0, l4, l75, l78, host)?;
                    l79 = s_i64_0;
                    s_i32_0 = l0;
                    s_i64_1 = l4;
                    'blk_43: {
                        if ops::i64_lt_u(l79, l2) != 0 {
                            s_i64_2 = l79;
                        } else {
                            s_i64_2 = l2;
                        }
                    }
                    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 9usize, s_i32_0, s_i64_1, s_i64_2, host)?;
                    'blk_44: {
                        if s_i32_0 != 0 {
                            l80 = 1i32;
                            vm.set_mapped_i32(g_map, 0usize, l3)?;
                            return Ok(l80);
                        } else {
                        }
                    }
                    l4 = l79;
                    continue 'blk_2;
                } else {
                }
            }
            'blk_45: {
                if ops::i32_eq(l8, 2224i32) != 0 {
                    l81 = 1116336i64;
                    l82 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l83 = s_i32_2;
                    ops::i64_store(vm, 0, l83, 0u32, l81)?;
                    ops::i64_store(vm, 0, l83, 8u32, l82)?;
                    l84 = 1116337i64;
                    l85 = 0i64;
                    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l86 = s_i32_3;
                    ops::i64_store(vm, 0, l86, 0u32, l84)?;
                    ops::i64_store(vm, 0, l86, 8u32, l85)?;
                    s_i64_0 = dispatch.call_p_i32_i64_i32_i32_ret_i64(vm, c_map, 6usize, l0, l4, l83, l86, host)?;
                    l87 = s_i64_0;
                    s_i32_0 = l0;
                    s_i64_1 = l4;
                    'blk_46: {
                        if ops::i64_lt_u(l87, l2) != 0 {
                            s_i64_2 = l87;
                        } else {
                            s_i64_2 = l2;
                        }
                    }
                    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 9usize, s_i32_0, s_i64_1, s_i64_2, host)?;
                    'blk_47: {
                        if s_i32_0 != 0 {
                            l88 = 1i32;
                            vm.set_mapped_i32(g_map, 0usize, l3)?;
                            return Ok(l88);
                        } else {
                        }
                    }
                    l4 = l87;
                    continue 'blk_2;
                } else {
                }
            }
            'blk_48: {
                if ops::i32_eq(l8, 2230i32) != 0 {
                    l89 = 1116342i64;
                    l90 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l91 = s_i32_2;
                    ops::i64_store(vm, 0, l91, 0u32, l89)?;
                    ops::i64_store(vm, 0, l91, 8u32, l90)?;
                    vm.deduct_1(host)?;
                    l92 = 1116343i64;
                    l93 = 0i64;
                    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l94 = s_i32_3;
                    ops::i64_store(vm, 0, l94, 0u32, l92)?;
                    ops::i64_store(vm, 0, l94, 8u32, l93)?;
                    s_i64_0 = dispatch.call_p_i32_i64_i32_i32_ret_i64(vm, c_map, 6usize, l0, l4, l91, l94, host)?;
                    l95 = s_i64_0;
                    s_i32_0 = l0;
                    s_i64_1 = l4;
                    'blk_49: {
                        if ops::i64_lt_u(l95, l2) != 0 {
                            s_i64_2 = l95;
                        } else {
                            s_i64_2 = l2;
                        }
                    }
                    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 9usize, s_i32_0, s_i64_1, s_i64_2, host)?;
                    'blk_50: {
                        if s_i32_0 != 0 {
                            l96 = 1i32;
                            vm.set_mapped_i32(g_map, 0usize, l3)?;
                            return Ok(l96);
                        } else {
                        }
                    }
                    l4 = l95;
                    continue 'blk_2;
                } else {
                }
            }
            l4 = ops::i64_add(l4, 1i64);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l97 = 0i32;
    vm.set_mapped_i32(g_map, 0usize, l3)?;
    return Ok(l97);
    }

    #[inline(never)]
    pub fn f_5d042f3955db(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = p2;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i64 = 0i64;
    let mut l8: i64 = 0i64;
    let mut l9: i64 = 0i64;
    let mut l10: i32 = 0i32;
    let mut l11: i32 = 0i32;
    let mut l12: i32 = 0i32;
    let mut l13: i64 = 0i64;
    let mut l14: i64 = 0i64;
    let mut l15: i32 = 0i32;
    let mut l16: i32 = 0i32;
    let mut l17: i64 = 0i64;
    let mut l18: i64 = 0i64;
    let mut l19: i32 = 0i32;
    let mut l20: i64 = 0i64;
    let mut l21: i64 = 0i64;
    let mut l22: i32 = 0i32;
    let mut l23: i64 = 0i64;
    let mut l24: i64 = 0i64;
    let mut l25: i32 = 0i32;
    let mut l26: i64 = 0i64;
    let mut l27: i64 = 0i64;
    let mut l28: i32 = 0i32;
    let mut l29: i64 = 0i64;
    let mut l30: i64 = 0i64;
    let mut l31: i64 = 0i64;
    let mut l32: i32 = 0i32;
    let mut l33: i32 = 0i32;
    let mut l34: i32 = 0i32;
    let mut l35: i64 = 0i64;
    let mut l36: i64 = 0i64;
    let mut l37: i64 = 0i64;
    let mut l38: i32 = 0i32;
    let mut l39: i32 = 0i32;
    let mut l40: i32 = 0i32;
    let mut l41: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l3 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, 8i64, host)?;
    l4 = s_i32_0;
    l5 = 0i32;
    l6 = 0i32;
    l7 = l1;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l7, l2)) != 0 {
                break 'blk_1;
            }
            l8 = 1114112i64;
            l9 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l10 = s_i32_2;
            ops::i64_store(vm, 0, l10, 0u32, l8)?;
            ops::i64_store(vm, 0, l10, 8u32, l9)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l0, l7, l10, host)?;
            l11 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l11, host)?;
            l12 = s_i32_0;
            'blk_3: {
                if ops::i32_eq(l12, 255i32) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = ops::i32_eq(l12, 2239i32);
                }
            }
            'blk_4: {
                if s_i32_0 != 0 {
                    'blk_5: {
                        if ops::i32_eq(l12, 2239i32) != 0 {
                            l5 = 1i32;
                        } else {
                        }
                    }
                    s_i64_0 = dispatch.call_p_i32_i64_i64_ret_i64(vm, c_map, 5usize, l0, l7, l2, host)?;
                    l7 = s_i64_0;
                    l6 = 0i32;
                    continue 'blk_2;
                } else {
                }
            }
            'blk_6: {
                if ops::i32_eq(l12, 246i32) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = ops::i32_eq(l12, 247i32);
                }
            }
            'blk_7: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    'blk_8: {
                        if ops::i32_eq(l12, 249i32) != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_0 = ops::i32_eq(l12, 250i32);
                        }
                    }
                }
            }
            'blk_9: {
                if s_i32_0 != 0 {
                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 6usize, l0, l7, host)?;
                    l7 = s_i64_0;
                    l6 = 0i32;
                    continue 'blk_2;
                } else {
                }
            }
            'blk_10: {
                if ops::i32_eq(l12, 203i32) != 0 {
                    l7 = ops::i64_add(l7, 1i64);
                    'blk_11: {
                        'blk_12: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_eqz(ops::i64_lt_u(l7, l2)) != 0 {
                                break 'blk_11;
                            }
                            l13 = 1114112i64;
                            l14 = 0i64;
                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l15 = s_i32_2;
                            ops::i64_store(vm, 0, l15, 0u32, l13)?;
                            ops::i64_store(vm, 0, l15, 8u32, l14)?;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l0, l7, l15, host)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
                            l16 = s_i32_0;
                            l7 = ops::i64_add(l7, 1i64);
                            'blk_13: {
                                if ops::i32_eq(l16, 204i32) != 0 {
                                    break 'blk_11;
                                } else {
                                }
                            }
                            continue 'blk_12;
                            break 'blk_12;
                        }
                    }
                    l6 = 0i32;
                    continue 'blk_2;
                } else {
                }
            }
            'blk_14: {
                if ops::i32_eq(l12, 270i32) != 0 {
                    l17 = 1114382i64;
                    l18 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l19 = s_i32_2;
                    ops::i64_store(vm, 0, l19, 0u32, l17)?;
                    ops::i64_store(vm, 0, l19, 8u32, l18)?;
                    l20 = 1114383i64;
                    l21 = 0i64;
                    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l22 = s_i32_3;
                    ops::i64_store(vm, 0, l22, 0u32, l20)?;
                    ops::i64_store(vm, 0, l22, 8u32, l21)?;
                    s_i64_0 = dispatch.call_p_i32_i64_i32_i32_ret_i64(vm, c_map, 7usize, l0, l7, l19, l22, host)?;
                    l7 = s_i64_0;
                    l6 = 0i32;
                    continue 'blk_2;
                } else {
                }
            }
            'blk_15: {
                if ops::i32_eq(l12, 260i32) != 0 {
                    l5 = 1i32;
                    l23 = 1114372i64;
                    l24 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l25 = s_i32_2;
                    ops::i64_store(vm, 0, l25, 0u32, l23)?;
                    ops::i64_store(vm, 0, l25, 8u32, l24)?;
                    l26 = 1114373i64;
                    l27 = 0i64;
                    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l28 = s_i32_3;
                    ops::i64_store(vm, 0, l28, 0u32, l26)?;
                    ops::i64_store(vm, 0, l28, 8u32, l27)?;
                    s_i64_0 = dispatch.call_p_i32_i64_i32_i32_ret_i64(vm, c_map, 7usize, l0, l7, l25, l28, host)?;
                    l7 = s_i64_0;
                    l6 = 0i32;
                    continue 'blk_2;
                } else {
                }
            }
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            'blk_16: {
                if ops::i32_ne(l12, s_i32_1) != 0 {
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l12, 0i32, host)?;
                    'blk_17: {
                        if s_i32_0 != 0 {
                            l5 = 1i32;
                        } else {
                        }
                    }
                    'blk_18: {
                        if ops::i32_eq(l12, 2199i32) != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_0 = ops::i32_eq(l12, 2200i32);
                        }
                    }
                    'blk_19: {
                        if s_i32_0 != 0 {
                            l29 = ops::i64_add(l7, 1i64);
                            'blk_20: {
                                if ops::i64_lt_u(l29, l2) != 0 {
                                    l30 = 1114112i64;
                                    l31 = 0i64;
                                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l32 = s_i32_2;
                                    ops::i64_store(vm, 0, l32, 0u32, l30)?;
                                    ops::i64_store(vm, 0, l32, 8u32, l31)?;
                                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l0, l29, l32, host)?;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
                                    s_i32_0 = ops::i32_ne(s_i32_0, 316i32);
                                } else {
                                    s_i32_0 = 0i32;
                                }
                            }
                            'blk_21: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l0, l29, host)?;
                                    l33 = s_i32_0;
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l33, 0u32)?;
                                    'blk_22: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = ops::i32_load(vm, 0, l33, 4u32)?;
                                            l34 = s_i32_0;
                                            s_i32_1 = ops::i32_load(vm, 0, l34, 0u32)?;
                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l4, s_i32_1, host)?;
                                        } else {
                                        }
                                    }
                                } else {
                                }
                            }
                        } else {
                            'blk_23: {
                                if ops::i32_eq(l12, 2203i32) != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    'blk_24: {
                                        if ops::i32_eq(l12, 2217i32) != 0 {
                                            s_i32_0 = 1i32;
                                        } else {
                                            'blk_25: {
                                                if ops::i32_eq(l12, 2224i32) != 0 {
                                                    s_i32_0 = 1i32;
                                                } else {
                                                    s_i32_0 = ops::i32_eq(l12, 2230i32);
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                            'blk_26: {
                                if s_i32_0 != 0 {
                                    l35 = ops::i64_add(l7, 2i64);
                                    'blk_27: {
                                        if ops::i64_lt_u(l35, l2) != 0 {
                                            l36 = 1114112i64;
                                            l37 = 0i64;
                                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                            l38 = s_i32_2;
                                            ops::i64_store(vm, 0, l38, 0u32, l36)?;
                                            ops::i64_store(vm, 0, l38, 8u32, l37)?;
                                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l0, l35, l38, host)?;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
                                            s_i32_0 = ops::i32_ne(s_i32_0, 316i32);
                                        } else {
                                            s_i32_0 = 0i32;
                                        }
                                    }
                                    'blk_28: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l0, l35, host)?;
                                            l39 = s_i32_0;
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l39, 0u32)?;
                                            'blk_29: {
                                                if s_i32_0 != 0 {
                                                    s_i32_0 = ops::i32_load(vm, 0, l39, 4u32)?;
                                                    l40 = s_i32_0;
                                                    s_i32_1 = ops::i32_load(vm, 0, l40, 0u32)?;
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l4, s_i32_1, host)?;
                                                } else {
                                                }
                                            }
                                        } else {
                                        }
                                    }
                                } else {
                                    'blk_30: {
                                        if ops::i32_eq(l12, 2223i32) != 0 {
                                            l41 = ops::i64_add(l7, 3i64);
                                            'blk_31: {
                                                if ops::i64_lt_u(l41, l2) != 0 {
                                                    l42 = 1114112i64;
                                                    l43 = 0i64;
                                                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                    l44 = s_i32_2;
                                                    ops::i64_store(vm, 0, l44, 0u32, l42)?;
                                                    ops::i64_store(vm, 0, l44, 8u32, l43)?;
                                                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l0, l41, l44, host)?;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
                                                    s_i32_0 = ops::i32_ne(s_i32_0, 316i32);
                                                } else {
                                                    s_i32_0 = 0i32;
                                                }
                                            }
                                            'blk_32: {
                                                if s_i32_0 != 0 {
                                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l0, l41, host)?;
                                                    l45 = s_i32_0;
                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l45, 0u32)?;
                                                    'blk_33: {
                                                        if s_i32_0 != 0 {
                                                            s_i32_0 = ops::i32_load(vm, 0, l45, 4u32)?;
                                                            l46 = s_i32_0;
                                                            s_i32_1 = ops::i32_load(vm, 0, l46, 0u32)?;
                                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l4, s_i32_1, host)?;
                                                        } else {
                                                        }
                                                    }
                                                } else {
                                                }
                                            }
                                        } else {
                                        }
                                    }
                                }
                            }
                        }
                    }
                    l6 = ops::i32_eq(l12, 6i32);
                    l7 = ops::i64_add(l7, 1i64);
                    continue 'blk_2;
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l11, host)?;
            l47 = s_i32_0;
            vm.deduct_1(host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            'blk_34: {
                if ops::i32_ne(l47, s_i32_1) != 0 {
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, l47, l6, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_35: {
                if s_i32_0 != 0 {
                    l5 = 1i32;
                } else {
                }
            }
            l6 = 0i32;
            l7 = ops::i64_add(l7, 1i64);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, l4, host)?;
    l48 = s_i32_0;
    l49 = l5;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
    l50 = s_i32_0;
    ops::i32_store(vm, 0, l50, 0u32, l48)?;
    ops::i32_store8(vm, 0, l50, 4u32, l49)?;
    l51 = l50;
    vm.set_mapped_i32(g_map, 0usize, l3)?;
    return Ok(l51);
    }

    #[inline(never)]
    pub fn f_03084a5de02a(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i64 = 0i64;
    let mut l3: i64 = 0i64;
    let mut l4: i64 = 0i64;
    let mut l5: i32 = 0i32;
    let mut l6: i64 = 0i64;
    let mut l7: i64 = 0i64;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut l10: i64 = 0i64;
    let mut l11: i32 = 0i32;
    let mut l12: i32 = 0i32;
    let mut l13: i32 = 0i32;
    let mut l14: i64 = 0i64;
    let mut l15: i64 = 0i64;
    let mut l16: i32 = 0i32;
    let mut l17: i64 = 0i64;
    let mut l18: i64 = 0i64;
    let mut l19: i32 = 0i32;
    let mut l20: i32 = 0i32;
    let mut l21: i32 = 0i32;
    let mut l22: i64 = 0i64;
    let mut l23: i64 = 0i64;
    let mut l24: i32 = 0i32;
    let mut l25: i32 = 0i32;
    let mut l26: i64 = 0i64;
    let mut l27: i64 = 0i64;
    let mut l28: i32 = 0i32;
    let mut l29: i64 = 0i64;
    let mut l30: i64 = 0i64;
    let mut l31: i32 = 0i32;
    let mut l32: i64 = 0i64;
    let mut l33: i64 = 0i64;
    let mut l34: i32 = 0i32;
    let mut l35: i64 = 0i64;
    let mut l36: i64 = 0i64;
    let mut l37: i32 = 0i32;
    let mut l38: i64 = 0i64;
    let mut l39: i64 = 0i64;
    let mut l40: i32 = 0i32;
    let mut l41: i64 = 0i64;
    let mut l42: i64 = 0i64;
    let mut l43: i32 = 0i32;
    let mut l44: i32 = 0i32;
    let mut l45: i32 = 0i32;
    let mut l46: i64 = 0i64;
    let mut l47: i64 = 0i64;
    let mut l48: i32 = 0i32;
    let mut l49: i64 = 0i64;
    let mut l50: i64 = 0i64;
    let mut l51: i32 = 0i32;
    let mut l52: i32 = 0i32;
    let mut l53: i64 = 0i64;
    let mut l54: i64 = 0i64;
    let mut l55: i64 = 0i64;
    let mut l56: i64 = 0i64;
    let mut l57: i32 = 0i32;
    let mut l58: i64 = 0i64;
    let mut l59: i64 = 0i64;
    let mut l60: i32 = 0i32;
    let mut l61: i64 = 0i64;
    let mut l62: i64 = 0i64;
    let mut l63: i32 = 0i32;
    let mut l64: i64 = 0i64;
    let mut l65: i64 = 0i64;
    let mut l66: i32 = 0i32;
    let mut l67: i32 = 0i32;
    let mut l68: i32 = 0i32;
    let mut l69: i64 = 0i64;
    let mut l70: i64 = 0i64;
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
    let mut l81: i64 = 0i64;
    let mut l82: i64 = 0i64;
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
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l2 = ops::i64_extend_i32_u(s_i32_0);
    'blk_1: {
        if ops::i64_eq(l2, 0i64) != 0 {
            s_i32_0 = 1i32;
        } else {
            l3 = 1114112i64;
            l4 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l5 = s_i32_2;
            ops::i64_store(vm, 0, l5, 0u32, l3)?;
            ops::i64_store(vm, 0, l5, 8u32, l4)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, 0i64, l5, host)?;
            l6 = 1116315i64;
            l7 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l8 = s_i32_1;
            ops::i64_store(vm, 0, l8, 0u32, l6)?;
            ops::i64_store(vm, 0, l8, 8u32, l7)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, l8, host)?;
            s_i32_0 = ops::i32_eqz(s_i32_0);
        }
    }
    'blk_2: {
        if s_i32_0 != 0 {
            l9 = l0;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l9);
        } else {
        }
    }
    l10 = 2i64;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l0, l10, host)?;
    l11 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l11, 0u32)?;
    'blk_3: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l11, 4u32)?;
            l12 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l12, 8u32)?;
            l10 = s_i64_0;
        } else {
            l13 = l0;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l13);
        }
    }
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 5usize, l0, l10, host)?;
    l10 = s_i64_0;
    'blk_4: {
        if ops::i64_ge_u(l10, l2) != 0 {
            s_i32_0 = 1i32;
        } else {
            l14 = 1114112i64;
            l15 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l16 = s_i32_2;
            ops::i64_store(vm, 0, l16, 0u32, l14)?;
            ops::i64_store(vm, 0, l16, 8u32, l15)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l10, l16, host)?;
            l17 = 1114382i64;
            l18 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l19 = s_i32_1;
            ops::i64_store(vm, 0, l19, 0u32, l17)?;
            ops::i64_store(vm, 0, l19, 8u32, l18)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, l19, host)?;
            s_i32_0 = ops::i32_eqz(s_i32_0);
        }
    }
    'blk_5: {
        if s_i32_0 != 0 {
            l20 = l0;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l20);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l0, l10, host)?;
    l21 = s_i32_0;
    s_i64_0 = ops::i64_load(vm, 0, l21, 8u32)?;
    l10 = s_i64_0;
    'blk_6: {
        'blk_7: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l10, l2)) != 0 {
                break 'blk_6;
            }
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 7usize, l0, l10, host)?;
            l10 = s_i64_0;
            'blk_8: {
                if ops::i64_ge_u(l10, l2) != 0 {
                    break 'blk_6;
                } else {
                }
            }
            l22 = 1114112i64;
            l23 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l24 = s_i32_2;
            ops::i64_store(vm, 0, l24, 0u32, l22)?;
            ops::i64_store(vm, 0, l24, 8u32, l23)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l10, l24, host)?;
            l25 = s_i32_0;
            l26 = 1114386i64;
            l27 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l28 = s_i32_1;
            ops::i64_store(vm, 0, l28, 0u32, l26)?;
            ops::i64_store(vm, 0, l28, 8u32, l27)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l25, l28, host)?;
            'blk_9: {
                if s_i32_0 != 0 {
                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 7usize, l0, ops::i64_add(l10, 1i64), host)?;
                    l10 = s_i64_0;
                } else {
                    l29 = 1116317i64;
                    l30 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l31 = s_i32_1;
                    ops::i64_store(vm, 0, l31, 0u32, l29)?;
                    ops::i64_store(vm, 0, l31, 8u32, l30)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l25, l31, host)?;
                    'blk_10: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            break 'blk_6;
                        } else {
                        }
                    }
                }
            }
            'blk_11: {
                if ops::i64_ge_u(l10, l2) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    l32 = 1114112i64;
                    l33 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l34 = s_i32_2;
                    ops::i64_store(vm, 0, l34, 0u32, l32)?;
                    ops::i64_store(vm, 0, l34, 8u32, l33)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l10, l34, host)?;
                    l35 = 1116317i64;
                    l36 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l37 = s_i32_1;
                    ops::i64_store(vm, 0, l37, 0u32, l35)?;
                    ops::i64_store(vm, 0, l37, 8u32, l36)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, l37, host)?;
                    s_i32_0 = ops::i32_eqz(s_i32_0);
                }
            }
            'blk_12: {
                if s_i32_0 != 0 {
                    break 'blk_6;
                } else {
                }
            }
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 5usize, l0, ops::i64_add(l10, 1i64), host)?;
            l10 = s_i64_0;
            'blk_13: {
                if ops::i64_ge_u(l10, l2) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    l38 = 1114112i64;
                    l39 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l40 = s_i32_2;
                    ops::i64_store(vm, 0, l40, 0u32, l38)?;
                    ops::i64_store(vm, 0, l40, 8u32, l39)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l10, l40, host)?;
                    l41 = 1114382i64;
                    l42 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l43 = s_i32_1;
                    ops::i64_store(vm, 0, l43, 0u32, l41)?;
                    ops::i64_store(vm, 0, l43, 8u32, l42)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, l43, host)?;
                    s_i32_0 = ops::i32_eqz(s_i32_0);
                }
            }
            'blk_14: {
                if s_i32_0 != 0 {
                    l44 = l0;
                    vm.set_mapped_i32(g_map, 0usize, l1)?;
                    return Ok(l44);
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l0, l10, host)?;
            l45 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l45, 8u32)?;
            l10 = s_i64_0;
            continue 'blk_7;
            break 'blk_7;
        }
    }
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 7usize, l0, l10, host)?;
    l10 = s_i64_0;
    'blk_15: {
        if ops::i64_ge_u(l10, l2) != 0 {
            s_i32_0 = 1i32;
        } else {
            l46 = 1114112i64;
            l47 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l48 = s_i32_2;
            ops::i64_store(vm, 0, l48, 0u32, l46)?;
            ops::i64_store(vm, 0, l48, 8u32, l47)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l10, l48, host)?;
            l49 = 1116318i64;
            l50 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l51 = s_i32_1;
            ops::i64_store(vm, 0, l51, 0u32, l49)?;
            ops::i64_store(vm, 0, l51, 8u32, l50)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, l51, host)?;
            s_i32_0 = ops::i32_eqz(s_i32_0);
        }
    }
    'blk_16: {
        if s_i32_0 != 0 {
            l52 = l0;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l52);
        } else {
        }
    }
    l53 = l10;
    l54 = l53;
    'blk_17: {
        'blk_18: loop {
            vm.deduct_1(host)?;
            'blk_19: {
                if ops::i64_lt_u(l54, l2) != 0 {
                    l55 = 1114112i64;
                    l56 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l57 = s_i32_2;
                    ops::i64_store(vm, 0, l57, 0u32, l55)?;
                    ops::i64_store(vm, 0, l57, 8u32, l56)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l54, l57, host)?;
                    l58 = 1116318i64;
                    l59 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l60 = s_i32_1;
                    ops::i64_store(vm, 0, l60, 0u32, l58)?;
                    ops::i64_store(vm, 0, l60, 8u32, l59)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, l60, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            if ops::i32_eqz(s_i32_0) != 0 {
                break 'blk_17;
            }
            l61 = 1116318i64;
            l62 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l63 = s_i32_2;
            ops::i64_store(vm, 0, l63, 0u32, l61)?;
            ops::i64_store(vm, 0, l63, 8u32, l62)?;
            l64 = 1116319i64;
            l65 = 0i64;
            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l66 = s_i32_3;
            ops::i64_store(vm, 0, l66, 0u32, l64)?;
            ops::i64_store(vm, 0, l66, 8u32, l65)?;
            s_i64_0 = dispatch.call_p_i32_i64_i32_i32_ret_i64(vm, c_map, 8usize, l0, l54, l63, l66, host)?;
            l54 = s_i64_0;
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 7usize, l0, l54, host)?;
            l54 = s_i64_0;
            continue 'blk_18;
            break 'blk_18;
        }
    }
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 9usize, l2, host)?;
    l67 = s_i32_0;
    l68 = l0;
    l69 = 0i64;
    l70 = l53;
    'blk_20: {
        if ops::i64_le_u(l69, l70) != 0 {
            s_i32_1 = ops::i32_load(vm, 0, l68, 4u32)?;
            s_i32_0 = ops::i64_le_u(l70, ops::i64_extend_i32_u(s_i32_1));
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_21: {
        if s_i32_0 != 0 {
            l71 = 1i32;
            s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 10usize, l68, l69, l70, host)?;
            l72 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
            l73 = s_i32_0;
            ops::i32_store8(vm, 0, l73, 0u32, l71)?;
            ops::i32_store(vm, 0, l73, 4u32, l72)?;
            s_i32_0 = l73;
        } else {
            l74 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l75 = s_i32_0;
            ops::i32_store(vm, 0, l75, 0u32, ops::i32_add(l75, 16i32))?;
            ops::i32_store(vm, 0, l75, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l75, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l75, 12u32, 1i32)?;
            l76 = l75;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
            l77 = s_i32_0;
            ops::i32_store8(vm, 0, l77, 0u32, l74)?;
            ops::i32_store(vm, 0, l77, 4u32, l76)?;
            s_i32_0 = l77;
        }
    }
    l78 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l78, 0u32)?;
    'blk_22: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l78, 4u32)?;
            l79 = s_i32_0;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 11usize, l67, l79, host)?;
        } else {
        }
    }
    l80 = l0;
    l81 = l54;
    l82 = l2;
    'blk_23: {
        if ops::i64_le_u(l81, l82) != 0 {
            s_i32_1 = ops::i32_load(vm, 0, l80, 4u32)?;
            s_i32_0 = ops::i64_le_u(l82, ops::i64_extend_i32_u(s_i32_1));
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_24: {
        if s_i32_0 != 0 {
            l83 = 1i32;
            vm.deduct_1(host)?;
            s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 10usize, l80, l81, l82, host)?;
            l84 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
            l85 = s_i32_0;
            ops::i32_store8(vm, 0, l85, 0u32, l83)?;
            ops::i32_store(vm, 0, l85, 4u32, l84)?;
            s_i32_0 = l85;
        } else {
            l86 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l87 = s_i32_0;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l87, 0u32, ops::i32_add(l87, 16i32))?;
            ops::i32_store(vm, 0, l87, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l87, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l87, 12u32, 1i32)?;
            l88 = l87;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
            l89 = s_i32_0;
            ops::i32_store8(vm, 0, l89, 0u32, l86)?;
            ops::i32_store(vm, 0, l89, 4u32, l88)?;
            s_i32_0 = l89;
        }
    }
    l90 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l90, 0u32)?;
    'blk_25: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l90, 4u32)?;
            l91 = s_i32_0;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 11usize, l67, l91, host)?;
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, l67, host)?;
    l92 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l92);
    }

    #[inline(never)]
    pub fn f_9edb828502bf(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = p3;
    let mut l4: i32 = p4;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i64 = 0i64;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut l10: i32 = 0i32;
    let mut l11: i32 = 0i32;
    let mut l12: i32 = 0i32;
    let mut l13: i64 = 0i64;
    let mut l14: i64 = 0i64;
    let mut l15: i32 = 0i32;
    let mut l16: i32 = 0i32;
    let mut l17: i64 = 0i64;
    let mut l18: i64 = 0i64;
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
    let mut l35: i64 = 0i64;
    let mut l36: i64 = 0i64;
    let mut l37: i64 = 0i64;
    let mut l38: i32 = 0i32;
    let mut l39: i64 = 0i64;
    let mut l40: i64 = 0i64;
    let mut l41: i32 = 0i32;
    let mut l42: i64 = 0i64;
    let mut l43: i64 = 0i64;
    let mut l44: i32 = 0i32;
    let mut l45: i64 = 0i64;
    let mut l46: i64 = 0i64;
    let mut l47: i32 = 0i32;
    let mut l48: i32 = 0i32;
    let mut l49: i64 = 0i64;
    let mut l50: i64 = 0i64;
    let mut l51: i64 = 0i64;
    let mut l52: i32 = 0i32;
    let mut l53: i64 = 0i64;
    let mut l54: i64 = 0i64;
    let mut l55: i32 = 0i32;
    let mut l56: i64 = 0i64;
    let mut l57: i64 = 0i64;
    let mut l58: i32 = 0i32;
    let mut l59: i64 = 0i64;
    let mut l60: i64 = 0i64;
    let mut l61: i32 = 0i32;
    let mut l62: i32 = 0i32;
    let mut l63: i64 = 0i64;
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
    let mut l78: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l5 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l2, host)?;
    l6 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l6, 4u32)?;
    l7 = ops::i64_extend_i32_u(s_i32_0);
    'blk_1: {
        if ops::i64_eq(l7, 0i64) != 0 {
            l8 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l9 = s_i32_0;
            ops::i32_store(vm, 0, l9, 0u32, ops::i32_add(l9, 16i32))?;
            ops::i32_store(vm, 0, l9, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l9, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l9, 12u32, 1i32)?;
            l10 = l9;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l11 = s_i32_0;
            ops::i32_store8(vm, 0, l11, 0u32, l8)?;
            ops::i32_store(vm, 0, l11, 4u32, l10)?;
            l12 = l11;
            vm.set_mapped_i32(g_map, 0usize, l5)?;
            return Ok(l12);
        } else {
        }
    }
    l13 = 1114112i64;
    l14 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l15 = s_i32_2;
    ops::i64_store(vm, 0, l15, 0u32, l13)?;
    ops::i64_store(vm, 0, l15, 8u32, l14)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l6, 0i64, l15, host)?;
    l16 = s_i32_0;
    l17 = 1116304i64;
    l18 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l19 = s_i32_1;
    ops::i64_store(vm, 0, l19, 0u32, l17)?;
    ops::i64_store(vm, 0, l19, 8u32, l18)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l16, l19, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            l20 = 1116333i64;
            l21 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l22 = s_i32_1;
            ops::i64_store(vm, 0, l22, 0u32, l20)?;
            ops::i64_store(vm, 0, l22, 8u32, l21)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l16, l22, host)?;
        }
    }
    'blk_3: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_i32_i32_ret_i32(vm, c_map, 5usize, l6, 0i64, 0i32, 0i32, host)?;
            l23 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l23, 0u32)?;
            'blk_4: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l24 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l25 = s_i32_0;
                    ops::i32_store(vm, 0, l25, 0u32, ops::i32_add(l25, 16i32))?;
                    ops::i32_store(vm, 0, l25, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l25, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l25, 12u32, 1i32)?;
                    l26 = l25;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                    l27 = s_i32_0;
                    ops::i32_store8(vm, 0, l27, 0u32, l24)?;
                    ops::i32_store(vm, 0, l27, 4u32, l26)?;
                    l28 = l27;
                    vm.set_mapped_i32(g_map, 0usize, l5)?;
                    return Ok(l28);
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l23, 4u32)?;
            l29 = s_i32_0;
            'blk_5: {
                if l4 != 0 {
                    s_i32_0 = ops::i32_load8_u(vm, 0, l29, 0u32)?;
                    s_i32_0 = ops::i32_ne(s_i32_0, l3);
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_6: {
                if s_i32_0 != 0 {
                    l30 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l31 = s_i32_0;
                    ops::i32_store(vm, 0, l31, 0u32, ops::i32_add(l31, 16i32))?;
                    ops::i32_store(vm, 0, l31, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l31, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l31, 12u32, 1i32)?;
                    l32 = l31;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                    l33 = s_i32_0;
                    ops::i32_store8(vm, 0, l33, 0u32, l30)?;
                    ops::i32_store(vm, 0, l33, 4u32, l32)?;
                    l34 = l33;
                    vm.set_mapped_i32(g_map, 0usize, l5)?;
                    return Ok(l34);
                } else {
                }
            }
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 6usize, l6, 1i64, host)?;
            l35 = s_i64_0;
            'blk_7: {
                if ops::i64_lt_u(l35, l7) != 0 {
                    l36 = 1114112i64;
                    l37 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l38 = s_i32_2;
                    ops::i64_store(vm, 0, l38, 0u32, l36)?;
                    ops::i64_store(vm, 0, l38, 8u32, l37)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l6, l35, l38, host)?;
                    l39 = 1114428i64;
                    l40 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l41 = s_i32_1;
                    ops::i64_store(vm, 0, l41, 0u32, l39)?;
                    ops::i64_store(vm, 0, l41, 8u32, l40)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, l41, host)?;
                    'blk_8: {
                        if s_i32_0 != 0 {
                            l35 = ops::i64_add(l35, 1i64);
                        } else {
                            l42 = 1114112i64;
                            l43 = 0i64;
                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l44 = s_i32_2;
                            ops::i64_store(vm, 0, l44, 0u32, l42)?;
                            ops::i64_store(vm, 0, l44, 8u32, l43)?;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l6, l35, l44, host)?;
                            l45 = 1116306i64;
                            l46 = 0i64;
                            vm.deduct_1(host)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l47 = s_i32_1;
                            ops::i64_store(vm, 0, l47, 0u32, l45)?;
                            ops::i64_store(vm, 0, l47, 8u32, l46)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, l47, host)?;
                            'blk_9: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l6, ops::i64_add(l35, 1i64), host)?;
                                    l48 = s_i32_0;
                                    s_i64_0 = ops::i64_load(vm, 0, l48, 8u32)?;
                                    l35 = s_i64_0;
                                } else {
                                }
                            }
                        }
                    }
                } else {
                }
            }
            l49 = l35;
            'blk_10: {
                'blk_11: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_eqz(ops::i64_lt_u(l35, l7)) != 0 {
                        break 'blk_10;
                    }
                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 6usize, l6, l35, host)?;
                    l35 = s_i64_0;
                    'blk_12: {
                        if ops::i64_ge_u(l35, l7) != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            l50 = 1114112i64;
                            l51 = 0i64;
                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l52 = s_i32_2;
                            ops::i64_store(vm, 0, l52, 0u32, l50)?;
                            ops::i64_store(vm, 0, l52, 8u32, l51)?;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l6, l35, l52, host)?;
                            l53 = 1116307i64;
                            l54 = 0i64;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l55 = s_i32_1;
                            ops::i64_store(vm, 0, l55, 0u32, l53)?;
                            ops::i64_store(vm, 0, l55, 8u32, l54)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, l55, host)?;
                            s_i32_0 = ops::i32_eqz(s_i32_0);
                        }
                    }
                    'blk_13: {
                        if s_i32_0 != 0 {
                            break 'blk_10;
                        } else {
                        }
                    }
                    l56 = 1116307i64;
                    l57 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l58 = s_i32_2;
                    ops::i64_store(vm, 0, l58, 0u32, l56)?;
                    ops::i64_store(vm, 0, l58, 8u32, l57)?;
                    l59 = 1116308i64;
                    l60 = 0i64;
                    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l61 = s_i32_3;
                    ops::i64_store(vm, 0, l61, 0u32, l59)?;
                    ops::i64_store(vm, 0, l61, 8u32, l60)?;
                    s_i64_0 = dispatch.call_p_i32_i64_i32_i32_ret_i64(vm, c_map, 8usize, l6, l35, l58, l61, host)?;
                    l35 = s_i64_0;
                    continue 'blk_11;
                    break 'blk_11;
                }
            }
            l62 = l6;
            l63 = l49;
            l64 = l35;
            'blk_14: {
                if ops::i64_le_u(l63, l64) != 0 {
                    s_i32_1 = ops::i32_load(vm, 0, l62, 4u32)?;
                    vm.deduct_1(host)?;
                    s_i32_0 = ops::i64_le_u(l64, ops::i64_extend_i32_u(s_i32_1));
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_15: {
                if s_i32_0 != 0 {
                    l65 = 1i32;
                    vm.deduct_1(host)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 9usize, l62, l63, l64, host)?;
                    l66 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                    l67 = s_i32_0;
                    ops::i32_store8(vm, 0, l67, 0u32, l65)?;
                    ops::i32_store(vm, 0, l67, 4u32, l66)?;
                    s_i32_0 = l67;
                } else {
                    l68 = 0i32;
                    vm.deduct_1(host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l69 = s_i32_0;
                    ops::i32_store(vm, 0, l69, 0u32, ops::i32_add(l69, 16i32))?;
                    ops::i32_store(vm, 0, l69, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l69, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l69, 12u32, 1i32)?;
                    l70 = l69;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                    l71 = s_i32_0;
                    ops::i32_store8(vm, 0, l71, 0u32, l68)?;
                    ops::i32_store(vm, 0, l71, 4u32, l70)?;
                    s_i32_0 = l71;
                }
            }
            l72 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l72, 0u32)?;
            'blk_16: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l72, 4u32)?;
                    l73 = s_i32_0;
                    s_i32_0 = l73;
                } else {
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l74 = s_i32_0;
                    ops::i32_store(vm, 0, l74, 0u32, ops::i32_add(l74, 16i32))?;
                    ops::i32_store(vm, 0, l74, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l74, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l74, 12u32, 1i32)?;
                    s_i32_0 = l74;
                }
            }
            l75 = s_i32_0;
            l76 = l6;
            l77 = l35;
            l78 = ops::i64_sub(l7, 1i64);
            'blk_17: {
                if ops::i64_le_u(l77, l78) != 0 {
                    s_i32_1 = ops::i32_load(vm, 0, l76, 4u32)?;
                    s_i32_0 = ops::i64_le_u(l78, ops::i64_extend_i32_u(s_i32_1));
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_18: {
                if s_i32_0 != 0 {
                    l79 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 9usize, l76, l77, l78, host)?;
                    l80 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                    l81 = s_i32_0;
                    ops::i32_store8(vm, 0, l81, 0u32, l79)?;
                    ops::i32_store(vm, 0, l81, 4u32, l80)?;
                    s_i32_0 = l81;
                } else {
                    l82 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l83 = s_i32_0;
                    ops::i32_store(vm, 0, l83, 0u32, ops::i32_add(l83, 16i32))?;
                    ops::i32_store(vm, 0, l83, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l83, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l83, 12u32, 1i32)?;
                    l84 = l83;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                    l85 = s_i32_0;
                    ops::i32_store8(vm, 0, l85, 0u32, l82)?;
                    ops::i32_store(vm, 0, l85, 4u32, l84)?;
                    s_i32_0 = l85;
                }
            }
            l86 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l86, 0u32)?;
            'blk_19: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l86, 4u32)?;
                    l87 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l87, host)?;
                } else {
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l88 = s_i32_0;
                    ops::i32_store(vm, 0, l88, 0u32, ops::i32_add(l88, 16i32))?;
                    ops::i32_store(vm, 0, l88, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l88, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l88, 12u32, 1i32)?;
                    s_i32_0 = l88;
                }
            }
            l89 = s_i32_0;
            l90 = l0;
            l91 = l1;
            s_i32_0 = ops::i32_load8_u(vm, 0, l29, 0u32)?;
            l92 = s_i32_0;
            l93 = 1i32;
            s_i32_0 = ops::i32_load8_u(vm, 0, l29, 3u32)?;
            l94 = s_i32_0;
            l95 = 2i32;
            s_i32_0 = ops::i32_load(vm, 0, l29, 20u32)?;
            l96 = s_i32_0;
            l97 = l75;
            s_i32_0 = ops::i32_load(vm, 0, l29, 28u32)?;
            l98 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l29, 32u32)?;
            l99 = s_i32_0;
            l100 = l89;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 32i32, host)?;
            l101 = s_i32_0;
            ops::i32_store(vm, 0, l101, 0u32, l90)?;
            ops::i32_store(vm, 0, l101, 4u32, l91)?;
            ops::i32_store8(vm, 0, l101, 8u32, l92)?;
            ops::i32_store8(vm, 0, l101, 9u32, l93)?;
            ops::i32_store8(vm, 0, l101, 10u32, l94)?;
            ops::i32_store8(vm, 0, l101, 11u32, l95)?;
            ops::i32_store(vm, 0, l101, 12u32, l96)?;
            ops::i32_store(vm, 0, l101, 16u32, l97)?;
            ops::i32_store(vm, 0, l101, 20u32, l98)?;
            ops::i32_store(vm, 0, l101, 24u32, l99)?;
            ops::i32_store(vm, 0, l101, 28u32, l100)?;
            l102 = l101;
            l103 = 1i32;
            l104 = l102;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
            l105 = s_i32_0;
            ops::i32_store(vm, 0, l105, 0u32, ops::i32_add(l105, 16i32))?;
            ops::i32_store(vm, 0, l105, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l105, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l105, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l105, 16u32, l104)?;
            l106 = l105;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l107 = s_i32_0;
            ops::i32_store8(vm, 0, l107, 0u32, l103)?;
            ops::i32_store(vm, 0, l107, 4u32, l106)?;
            l108 = l107;
            vm.set_mapped_i32(g_map, 0usize, l5)?;
            return Ok(l108);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 11usize, l6, 0i64, host)?;
    l109 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l109, 0u32)?;
    'blk_20: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l110 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l111 = s_i32_0;
            ops::i32_store(vm, 0, l111, 0u32, ops::i32_add(l111, 16i32))?;
            ops::i32_store(vm, 0, l111, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l111, 8u32, 0i32)?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l111, 12u32, 1i32)?;
            l112 = l111;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l113 = s_i32_0;
            ops::i32_store8(vm, 0, l113, 0u32, l110)?;
            ops::i32_store(vm, 0, l113, 4u32, l112)?;
            l114 = l113;
            vm.set_mapped_i32(g_map, 0usize, l5)?;
            return Ok(l114);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 12usize, l6, 0i64, l7, host)?;
    l115 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l115, 4u32)?;
    l116 = s_i32_0;
    'blk_21: {
        if l4 != 0 {
            s_i32_0 = ops::i32_ne(l116, l3);
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_22: {
        if s_i32_0 != 0 {
            l117 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            vm.deduct_1(host)?;
            l118 = s_i32_0;
            ops::i32_store(vm, 0, l118, 0u32, ops::i32_add(l118, 16i32))?;
            ops::i32_store(vm, 0, l118, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l118, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l118, 12u32, 1i32)?;
            l119 = l118;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l120 = s_i32_0;
            ops::i32_store8(vm, 0, l120, 0u32, l117)?;
            ops::i32_store(vm, 0, l120, 4u32, l119)?;
            l121 = l120;
            vm.set_mapped_i32(g_map, 0usize, l5)?;
            return Ok(l121);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l115, 0u32)?;
    l122 = s_i32_0;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, l122, l1, host)?;
    'blk_23: {
        if ops::i32_eqz(s_i32_0) != 0 {
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 14usize, l122, l1, host)?;
            l122 = s_i32_0;
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, l6, host)?;
    l123 = s_i32_0;
    l124 = l0;
    l125 = l1;
    l126 = l116;
    s_i32_0 = ops::i32_load8_u(vm, 0, l109, 1u32)?;
    l127 = s_i32_0;
    s_i32_2 = ops::i32_load(vm, 0, l123, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 16usize, l123, 0i64, ops::i64_extend_i32_u(s_i32_2), host)?;
    l128 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l109, 2u32)?;
    l129 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l130 = s_i32_0;
    ops::i32_store(vm, 0, l130, 0u32, ops::i32_add(l130, 16i32))?;
    ops::i32_store(vm, 0, l130, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l130, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l130, 12u32, 1i32)?;
    l131 = l130;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l132 = s_i32_0;
    ops::i32_store(vm, 0, l132, 0u32, ops::i32_add(l132, 16i32))?;
    ops::i32_store(vm, 0, l132, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l132, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l132, 12u32, 1i32)?;
    l133 = l132;
    l134 = l122;
    s_i32_2 = ops::i32_load(vm, 0, l123, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 17usize, l123, 0i64, ops::i64_extend_i32_u(s_i32_2), host)?;
    l135 = s_i32_0;
    l136 = l123;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 32i32, host)?;
    l137 = s_i32_0;
    ops::i32_store(vm, 0, l137, 0u32, l124)?;
    ops::i32_store(vm, 0, l137, 4u32, l125)?;
    ops::i32_store8(vm, 0, l137, 8u32, l126)?;
    ops::i32_store8(vm, 0, l137, 9u32, l127)?;
    ops::i32_store8(vm, 0, l137, 10u32, l128)?;
    ops::i32_store8(vm, 0, l137, 11u32, l129)?;
    ops::i32_store(vm, 0, l137, 12u32, l131)?;
    ops::i32_store(vm, 0, l137, 16u32, l133)?;
    ops::i32_store(vm, 0, l137, 20u32, l134)?;
    ops::i32_store(vm, 0, l137, 24u32, l135)?;
    ops::i32_store(vm, 0, l137, 28u32, l136)?;
    l138 = l137;
    l139 = 1i32;
    l140 = l138;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
    l141 = s_i32_0;
    ops::i32_store(vm, 0, l141, 0u32, ops::i32_add(l141, 16i32))?;
    ops::i32_store(vm, 0, l141, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l141, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l141, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l141, 16u32, l140)?;
    l142 = l141;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
    l143 = s_i32_0;
    ops::i32_store8(vm, 0, l143, 0u32, l139)?;
    ops::i32_store(vm, 0, l143, 4u32, l142)?;
    l144 = l143;
    vm.set_mapped_i32(g_map, 0usize, l5)?;
    return Ok(l144);
    }

    #[inline(never)]
    pub fn f_4930d1b6b671(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l3 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l1, host)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l4, 0u32)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l5 = l0;
            l6 = 1i32;
            l7 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l8 = s_i32_0;
            ops::i32_store(vm, 0, l8, 0u32, l5)?;
            ops::i32_store8(vm, 0, l8, 4u32, l6)?;
            ops::i32_store(vm, 0, l8, 8u32, l7)?;
            l9 = l8;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(l9);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l4, 4u32)?;
    l10 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 3usize, l0, l10, l2, host)?;
    l11 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l11, 0u32)?;
    l12 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l12, 0u32)?;
    l13 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l12, 4u32)?;
    'blk_2: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l14 = l13;
            l15 = 0i32;
            s_i32_0 = ops::i32_load(vm, 0, l12, 12u32)?;
            l16 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l17 = s_i32_0;
            ops::i32_store(vm, 0, l17, 0u32, l14)?;
            ops::i32_store8(vm, 0, l17, 4u32, l15)?;
            ops::i32_store(vm, 0, l17, 8u32, l16)?;
            l18 = l17;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(l18);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l12, 8u32)?;
    l19 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l19, 4u32)?;
    'blk_3: {
        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
            l20 = l13;
            l21 = 1i32;
            l22 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l23 = s_i32_0;
            ops::i32_store(vm, 0, l23, 0u32, l20)?;
            ops::i32_store8(vm, 0, l23, 4u32, l21)?;
            ops::i32_store(vm, 0, l23, 8u32, l22)?;
            l24 = l23;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(l24);
        } else {
        }
    }
    'blk_4: {
        if l2 != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l19, host)?;
        } else {
            s_i32_0 = l19;
        }
    }
    l25 = s_i32_0;
    s_i32_1 = ops::i32_load(vm, 0, l11, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 5usize, l10, s_i32_1, l25, host)?;
    l26 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l26, host)?;
    l27 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 7usize, l10, l27, l1, host)?;
    l28 = s_i32_0;
    l29 = l13;
    l30 = 1i32;
    l31 = l28;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
    l32 = s_i32_0;
    ops::i32_store(vm, 0, l32, 0u32, l29)?;
    ops::i32_store8(vm, 0, l32, 4u32, l30)?;
    ops::i32_store(vm, 0, l32, 8u32, l31)?;
    l33 = l32;
    vm.set_mapped_i32(g_map, 0usize, l3)?;
    return Ok(l33);
    }

    #[inline(never)]
    pub fn f_23ef1daf59a8(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i64 = 0i64;
    let mut l4: i64 = 0i64;
    let mut l5: i32 = 0i32;
    let mut l6: i64 = 0i64;
    let mut l7: i64 = 0i64;
    let mut l8: i32 = 0i32;
    let mut l9: i64 = 0i64;
    let mut l10: i64 = 0i64;
    let mut l11: i32 = 0i32;
    let mut l12: i64 = 0i64;
    let mut l13: i64 = 0i64;
    let mut l14: i32 = 0i32;
    let mut l15: i64 = 0i64;
    let mut l16: i64 = 0i64;
    let mut l17: i32 = 0i32;
    let mut l18: i64 = 0i64;
    let mut l19: i64 = 0i64;
    let mut l20: i32 = 0i32;
    let mut l21: i64 = 0i64;
    let mut l22: i64 = 0i64;
    let mut l23: i32 = 0i32;
    let mut l24: i64 = 0i64;
    let mut l25: i64 = 0i64;
    let mut l26: i32 = 0i32;
    let mut l27: i32 = 0i32;
    let mut l28: i64 = 0i64;
    let mut l29: i64 = 0i64;
    let mut l30: i32 = 0i32;
    let mut l31: i64 = 0i64;
    let mut l32: i64 = 0i64;
    let mut l33: i32 = 0i32;
    let mut l34: i64 = 0i64;
    let mut l35: i64 = 0i64;
    let mut l36: i32 = 0i32;
    let mut l37: i64 = 0i64;
    let mut l38: i64 = 0i64;
    let mut l39: i32 = 0i32;
    let mut l40: i64 = 0i64;
    let mut l41: i64 = 0i64;
    let mut l42: i32 = 0i32;
    let mut l43: i32 = 0i32;
    let mut l44: i64 = 0i64;
    let mut l45: i64 = 0i64;
    let mut l46: i32 = 0i32;
    let mut l47: i64 = 0i64;
    let mut l48: i64 = 0i64;
    let mut l49: i32 = 0i32;
    let mut l50: i64 = 0i64;
    let mut l51: i64 = 0i64;
    let mut l52: i32 = 0i32;
    let mut l53: i64 = 0i64;
    let mut l54: i64 = 0i64;
    let mut l55: i32 = 0i32;
    let mut l56: i64 = 0i64;
    let mut l57: i64 = 0i64;
    let mut l58: i32 = 0i32;
    let mut l59: i32 = 0i32;
    let mut l60: i64 = 0i64;
    let mut l61: i64 = 0i64;
    let mut l62: i32 = 0i32;
    let mut l63: i64 = 0i64;
    let mut l64: i64 = 0i64;
    let mut l65: i32 = 0i32;
    let mut l66: i64 = 0i64;
    let mut l67: i64 = 0i64;
    let mut l68: i32 = 0i32;
    let mut l69: i64 = 0i64;
    let mut l70: i64 = 0i64;
    let mut l71: i32 = 0i32;
    let mut l72: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, 28i64, host)?;
    l2 = s_i32_0;
    l3 = 1116304i64;
    l4 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l5 = s_i32_1;
    ops::i64_store(vm, 0, l5, 0u32, l3)?;
    ops::i64_store(vm, 0, l5, 8u32, l4)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l2, l5, host)?;
    l6 = 1114428i64;
    l7 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l8 = s_i32_1;
    ops::i64_store(vm, 0, l8, 0u32, l6)?;
    ops::i64_store(vm, 0, l8, 8u32, l7)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l2, l8, host)?;
    l9 = 1116315i64;
    l10 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l11 = s_i32_1;
    ops::i64_store(vm, 0, l11, 0u32, l9)?;
    ops::i64_store(vm, 0, l11, 8u32, l10)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l2, l11, host)?;
    l12 = 1114630i64;
    l13 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l14 = s_i32_1;
    ops::i64_store(vm, 0, l14, 0u32, l12)?;
    ops::i64_store(vm, 0, l14, 8u32, l13)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l2, l14, host)?;
    l15 = 1114428i64;
    l16 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l17 = s_i32_1;
    ops::i64_store(vm, 0, l17, 0u32, l15)?;
    ops::i64_store(vm, 0, l17, 8u32, l16)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l2, l17, host)?;
    l18 = 1116688i64;
    l19 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l20 = s_i32_1;
    ops::i64_store(vm, 0, l20, 0u32, l18)?;
    ops::i64_store(vm, 0, l20, 8u32, l19)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l2, l20, host)?;
    l21 = 2228427i64;
    l22 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l23 = s_i32_1;
    ops::i64_store(vm, 0, l23, 0u32, l21)?;
    ops::i64_store(vm, 0, l23, 8u32, l22)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l2, l23, host)?;
    l24 = 1114382i64;
    l25 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l26 = s_i32_1;
    ops::i64_store(vm, 0, l26, 0u32, l24)?;
    ops::i64_store(vm, 0, l26, 8u32, l25)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l2, l26, host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
    l27 = s_i32_1;
    ops::i32_store(vm, 0, l27, 0u32, ops::i32_add(l27, 16i32))?;
    ops::i32_store(vm, 0, l27, 4u32, 4i32)?;
    ops::i32_store(vm, 0, l27, 8u32, 4i32)?;
    ops::i32_store(vm, 0, l27, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l27, 16u32, 115i32)?;
    ops::i32_store8(vm, 0, l27, 17u32, 116i32)?;
    ops::i32_store8(vm, 0, l27, 18u32, 101i32)?;
    ops::i32_store8(vm, 0, l27, 19u32, 112i32)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l27, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l2, s_i32_1, host)?;
    l28 = 1114383i64;
    l29 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l30 = s_i32_1;
    ops::i64_store(vm, 0, l30, 0u32, l28)?;
    ops::i64_store(vm, 0, l30, 8u32, l29)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l2, l30, host)?;
    l31 = 1116317i64;
    l32 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l33 = s_i32_1;
    ops::i64_store(vm, 0, l33, 0u32, l31)?;
    ops::i64_store(vm, 0, l33, 8u32, l32)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l2, l33, host)?;
    l34 = 1116688i64;
    l35 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l36 = s_i32_1;
    ops::i64_store(vm, 0, l36, 0u32, l34)?;
    ops::i64_store(vm, 0, l36, 8u32, l35)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l2, l36, host)?;
    l37 = 2228427i64;
    l38 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l39 = s_i32_1;
    ops::i64_store(vm, 0, l39, 0u32, l37)?;
    ops::i64_store(vm, 0, l39, 8u32, l38)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l2, l39, host)?;
    l40 = 1114382i64;
    l41 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l42 = s_i32_1;
    ops::i64_store(vm, 0, l42, 0u32, l40)?;
    ops::i64_store(vm, 0, l42, 8u32, l41)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l2, l42, host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 21i32, host)?;
    l43 = s_i32_1;
    ops::i32_store(vm, 0, l43, 0u32, ops::i32_add(l43, 16i32))?;
    vm.deduct_1(host)?;
    ops::i32_store(vm, 0, l43, 4u32, 5i32)?;
    ops::i32_store(vm, 0, l43, 8u32, 5i32)?;
    ops::i32_store(vm, 0, l43, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l43, 16u32, 105i32)?;
    ops::i32_store8(vm, 0, l43, 17u32, 110i32)?;
    ops::i32_store8(vm, 0, l43, 18u32, 112i32)?;
    ops::i32_store8(vm, 0, l43, 19u32, 117i32)?;
    ops::i32_store8(vm, 0, l43, 20u32, 116i32)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l43, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l2, s_i32_1, host)?;
    l44 = 1114383i64;
    l45 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l46 = s_i32_1;
    ops::i64_store(vm, 0, l46, 0u32, l44)?;
    ops::i64_store(vm, 0, l46, 8u32, l45)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l2, l46, host)?;
    l47 = 1116323i64;
    l48 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l49 = s_i32_1;
    ops::i64_store(vm, 0, l49, 0u32, l47)?;
    ops::i64_store(vm, 0, l49, 8u32, l48)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l2, l49, host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l0, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l2, s_i32_1, host)?;
    l50 = 1116314i64;
    l51 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l52 = s_i32_1;
    ops::i64_store(vm, 0, l52, 0u32, l50)?;
    ops::i64_store(vm, 0, l52, 8u32, l51)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l2, l52, host)?;
    l53 = 1114428i64;
    l54 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l55 = s_i32_1;
    ops::i64_store(vm, 0, l55, 0u32, l53)?;
    ops::i64_store(vm, 0, l55, 8u32, l54)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l2, l55, host)?;
    l56 = 1114382i64;
    l57 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l58 = s_i32_1;
    ops::i64_store(vm, 0, l58, 0u32, l56)?;
    ops::i64_store(vm, 0, l58, 8u32, l57)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l2, l58, host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 21i32, host)?;
    l59 = s_i32_1;
    ops::i32_store(vm, 0, l59, 0u32, ops::i32_add(l59, 16i32))?;
    ops::i32_store(vm, 0, l59, 4u32, 5i32)?;
    ops::i32_store(vm, 0, l59, 8u32, 5i32)?;
    ops::i32_store(vm, 0, l59, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l59, 16u32, 105i32)?;
    ops::i32_store8(vm, 0, l59, 17u32, 110i32)?;
    ops::i32_store8(vm, 0, l59, 18u32, 112i32)?;
    ops::i32_store8(vm, 0, l59, 19u32, 117i32)?;
    ops::i32_store8(vm, 0, l59, 20u32, 116i32)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l59, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l2, s_i32_1, host)?;
    l60 = 1114383i64;
    l61 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l62 = s_i32_1;
    ops::i64_store(vm, 0, l62, 0u32, l60)?;
    ops::i64_store(vm, 0, l62, 8u32, l61)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l2, l62, host)?;
    l63 = 1116324i64;
    l64 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l65 = s_i32_1;
    ops::i64_store(vm, 0, l65, 0u32, l63)?;
    ops::i64_store(vm, 0, l65, 8u32, l64)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l2, l65, host)?;
    l66 = 1116316i64;
    l67 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l68 = s_i32_1;
    ops::i64_store(vm, 0, l68, 0u32, l66)?;
    ops::i64_store(vm, 0, l68, 8u32, l67)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l2, l68, host)?;
    l69 = 1116305i64;
    l70 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l71 = s_i32_1;
    ops::i64_store(vm, 0, l71, 0u32, l69)?;
    ops::i64_store(vm, 0, l71, 8u32, l70)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l2, l71, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l2, host)?;
    l72 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l72);
    }

    #[inline(never)]
    pub fn f_0dbfad11de06(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 36u32)?;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, ops::i64_extend_i32_u(s_i32_0), host)?;
    l3 = s_i32_0;
    s_i32_1 = ops::i32_load(vm, 0, l0, 36u32)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l3, s_i32_1, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 20u32)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 24u32)?;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, ops::i64_extend_i32_u(s_i32_0), host)?;
    l5 = s_i32_0;
    s_i32_1 = ops::i32_load(vm, 0, l0, 24u32)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l5, s_i32_1, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 28u32)?;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, ops::i64_extend_i32_u(s_i32_0), host)?;
    l6 = s_i32_0;
    s_i32_1 = ops::i32_load(vm, 0, l0, 28u32)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l6, s_i32_1, host)?;
    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 3usize, host)?;
    l7 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 28u32)?;
    l8 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l8, 0u32)?;
    l9 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l8, 4u32)?;
    l10 = s_i32_0;
    l11 = 0i32;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l11, l10) != 0 {
                break 'blk_1;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l9, ops::i32_mul(l11, 4i32)), 0u32)?;
            l12 = s_i32_0;
            'blk_3: {
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l7, l12, host)?;
                l7 = s_i32_0;
            }
            l11 = ops::i32_add(l11, 1i32);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l0, 32u32)?;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, ops::i64_extend_i32_u(s_i32_0), host)?;
    l13 = s_i32_0;
    s_i32_1 = ops::i32_load(vm, 0, l0, 32u32)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l13, s_i32_1, host)?;
    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 3usize, host)?;
    l14 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 32u32)?;
    l15 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l15, 0u32)?;
    l16 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l15, 4u32)?;
    l17 = s_i32_0;
    l18 = 0i32;
    'blk_4: {
        'blk_5: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l18, l17) != 0 {
                break 'blk_4;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l16, ops::i32_mul(l18, 4i32)), 0u32)?;
            l19 = s_i32_0;
            'blk_6: {
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l14, l19, host)?;
                l14 = s_i32_0;
            }
            l18 = ops::i32_add(l18, 1i32);
            continue 'blk_5;
            break 'blk_5;
        }
    }
    s_i32_0 = ops::i32_load8_u(vm, 0, l0, 3u32)?;
    l20 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l0, 0u32)?;
    l21 = s_i32_0;
    l22 = l1;
    s_i32_0 = ops::i32_load(vm, 0, l22, 0u32)?;
    l23 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l22, 4u32)?;
    l24 = s_i32_0;
    l25 = 0i32;
    'blk_7: {
        'blk_8: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l25, l24) != 0 {
                break 'blk_7;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l23, ops::i32_mul(l25, 4i32)), 0u32)?;
            l26 = s_i32_0;
            'blk_9: {
                s_i32_0 = ops::i32_load8_u(vm, 0, l26, 3u32)?;
                'blk_10: {
                    if s_i32_0 != 0 {
                        l20 = 1i32;
                    } else {
                    }
                }
                s_i32_0 = ops::i32_load8_u(vm, 0, l26, 0u32)?;
                'blk_11: {
                    if s_i32_0 != 0 {
                        l21 = 1i32;
                    } else {
                    }
                }
                s_i32_1 = ops::i32_load(vm, 0, l26, 36u32)?;
                dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l3, s_i32_1, host)?;
                s_i32_0 = ops::i32_load(vm, 0, l26, 20u32)?;
                l27 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l27, 0u32)?;
                l28 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l27, 4u32)?;
                l29 = s_i32_0;
                l30 = 0i32;
                'blk_12: {
                    'blk_13: loop {
                        vm.deduct_1(host)?;
                        if ops::i32_ge_u(l30, l29) != 0 {
                            break 'blk_12;
                        }
                        s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l28, ops::i32_mul(l30, 4i32)), 0u32)?;
                        l31 = s_i32_0;
                        'blk_14: {
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l4, l31, host)?;
                            l4 = s_i32_0;
                        }
                        l30 = ops::i32_add(l30, 1i32);
                        continue 'blk_13;
                        break 'blk_13;
                    }
                }
                s_i32_1 = ops::i32_load(vm, 0, l26, 24u32)?;
                dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l5, s_i32_1, host)?;
                s_i32_0 = ops::i32_load(vm, 0, l26, 28u32)?;
                l32 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l32, 0u32)?;
                l33 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l32, 4u32)?;
                l34 = s_i32_0;
                l35 = 0i32;
                'blk_15: {
                    'blk_16: loop {
                        vm.deduct_1(host)?;
                        if ops::i32_ge_u(l35, l34) != 0 {
                            break 'blk_15;
                        }
                        s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l33, ops::i32_mul(l35, 4i32)), 0u32)?;
                        l36 = s_i32_0;
                        'blk_17: {
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l7, l36, host)?;
                            'blk_18: {
                                if ops::i32_eqz(s_i32_0) != 0 {
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l7, l36, host)?;
                                    l7 = s_i32_0;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l6, l36, host)?;
                                } else {
                                }
                            }
                        }
                        l35 = ops::i32_add(l35, 1i32);
                        continue 'blk_16;
                        break 'blk_16;
                    }
                }
                s_i32_0 = ops::i32_load(vm, 0, l26, 32u32)?;
                l37 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l37, 0u32)?;
                l38 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l37, 4u32)?;
                l39 = s_i32_0;
                l40 = 0i32;
                'blk_19: {
                    'blk_20: loop {
                        vm.deduct_1(host)?;
                        if ops::i32_ge_u(l40, l39) != 0 {
                            break 'blk_19;
                        }
                        s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l38, ops::i32_mul(l40, 4i32)), 0u32)?;
                        l41 = s_i32_0;
                        'blk_21: {
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l14, l41, host)?;
                            'blk_22: {
                                if ops::i32_eqz(s_i32_0) != 0 {
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l14, l41, host)?;
                                    l14 = s_i32_0;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l13, l41, host)?;
                                } else {
                                }
                            }
                        }
                        l40 = ops::i32_add(l40, 1i32);
                        continue 'blk_20;
                        break 'blk_20;
                    }
                }
            }
            l25 = ops::i32_add(l25, 1i32);
            continue 'blk_8;
            break 'blk_8;
        }
    }
    'blk_23: {
        if ops::i32_eqz(l20) != 0 {
            s_i32_0 = l21;
        } else {
            s_i32_0 = 0i32;
        }
    }
    l42 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l0, 1u32)?;
    l43 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l0, 2u32)?;
    l44 = s_i32_0;
    l45 = l20;
    s_i32_0 = ops::i32_load8_u(vm, 0, l0, 4u32)?;
    l46 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l0, 5u32)?;
    l47 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 8u32)?;
    l48 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 12u32)?;
    l49 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 16u32)?;
    l50 = s_i32_0;
    l51 = l4;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l5, host)?;
    l52 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l6, host)?;
    l53 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l13, host)?;
    l54 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l3, host)?;
    l55 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 16i32, host)?;
    l56 = s_i32_0;
    ops::i32_store(vm, 0, l56, 0u32, ops::i32_add(l56, 16i32))?;
    ops::i32_store(vm, 0, l56, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l56, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l56, 12u32, 1i32)?;
    l57 = l56;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 44i32, host)?;
    l58 = s_i32_0;
    ops::i32_store8(vm, 0, l58, 0u32, l42)?;
    ops::i32_store8(vm, 0, l58, 1u32, l43)?;
    ops::i32_store8(vm, 0, l58, 2u32, l44)?;
    ops::i32_store8(vm, 0, l58, 3u32, l45)?;
    ops::i32_store8(vm, 0, l58, 4u32, l46)?;
    ops::i32_store8(vm, 0, l58, 5u32, l47)?;
    ops::i32_store(vm, 0, l58, 8u32, l48)?;
    ops::i32_store(vm, 0, l58, 12u32, l49)?;
    ops::i32_store(vm, 0, l58, 16u32, l50)?;
    ops::i32_store(vm, 0, l58, 20u32, l51)?;
    ops::i32_store(vm, 0, l58, 24u32, l52)?;
    ops::i32_store(vm, 0, l58, 28u32, l53)?;
    ops::i32_store(vm, 0, l58, 32u32, l54)?;
    ops::i32_store(vm, 0, l58, 36u32, l55)?;
    ops::i32_store(vm, 0, l58, 40u32, l57)?;
    l59 = l58;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l59);
    }

    #[inline(never)]
    pub fn f_dd326bd32986(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = p2;
    let mut l3: i32 = 0i32;
    let mut l4: i64 = 0i64;
    let mut l5: i64 = 0i64;
    let mut l6: i64 = 0i64;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut l10: i64 = 0i64;
    let mut l11: i64 = 0i64;
    let mut l12: i32 = 0i32;
    let mut l13: i64 = 0i64;
    let mut l14: i64 = 0i64;
    let mut l15: i32 = 0i32;
    let mut l16: i64 = 0i64;
    let mut l17: i64 = 0i64;
    let mut l18: i32 = 0i32;
    let mut l19: i64 = 0i64;
    let mut l20: i64 = 0i64;
    let mut l21: i32 = 0i32;
    let mut l22: i64 = 0i64;
    let mut l23: i64 = 0i64;
    let mut l24: i32 = 0i32;
    let mut l25: i32 = 0i32;
    let mut l26: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l3 = s_i32_0;
    l4 = l1;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l4, l2)) != 0 {
                break 'blk_1;
            }
            l5 = 1114112i64;
            l6 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l7 = s_i32_2;
            ops::i64_store(vm, 0, l7, 0u32, l5)?;
            ops::i64_store(vm, 0, l7, 8u32, l6)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l4, l7, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
            l8 = s_i32_0;
            'blk_3: {
                if ops::i32_eq(l8, 255i32) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = ops::i32_eq(l8, 2239i32);
                }
            }
            'blk_4: {
                if s_i32_0 != 0 {
                    s_i64_0 = dispatch.call_p_i32_i64_i64_ret_i64(vm, c_map, 4usize, l0, l4, l2, host)?;
                    l4 = s_i64_0;
                    continue 'blk_2;
                } else {
                }
            }
            'blk_5: {
                if ops::i32_eq(l8, 2577i32) != 0 {
                    l9 = 1i32;
                    vm.set_mapped_i32(g_map, 0usize, l3)?;
                    return Ok(l9);
                } else {
                }
            }
            'blk_6: {
                if ops::i32_eq(l8, 246i32) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = ops::i32_eq(l8, 247i32);
                }
            }
            'blk_7: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    'blk_8: {
                        if ops::i32_eq(l8, 249i32) != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_0 = ops::i32_eq(l8, 250i32);
                        }
                    }
                }
            }
            'blk_9: {
                if s_i32_0 != 0 {
                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 5usize, l0, l4, host)?;
                    l4 = s_i64_0;
                    continue 'blk_2;
                } else {
                }
            }
            'blk_10: {
                if ops::i32_eq(l8, 270i32) != 0 {
                    l10 = 1114382i64;
                    l11 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l12 = s_i32_2;
                    ops::i64_store(vm, 0, l12, 0u32, l10)?;
                    ops::i64_store(vm, 0, l12, 8u32, l11)?;
                    l13 = 1114383i64;
                    l14 = 0i64;
                    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l15 = s_i32_3;
                    ops::i64_store(vm, 0, l15, 0u32, l13)?;
                    ops::i64_store(vm, 0, l15, 8u32, l14)?;
                    s_i64_0 = dispatch.call_p_i32_i64_i32_i32_ret_i64(vm, c_map, 6usize, l0, l4, l12, l15, host)?;
                    l4 = s_i64_0;
                    continue 'blk_2;
                } else {
                }
            }
            'blk_11: {
                if ops::i32_eq(l8, 260i32) != 0 {
                    l16 = 1114372i64;
                    l17 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l18 = s_i32_2;
                    ops::i64_store(vm, 0, l18, 0u32, l16)?;
                    ops::i64_store(vm, 0, l18, 8u32, l17)?;
                    l19 = 1114373i64;
                    l20 = 0i64;
                    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l21 = s_i32_3;
                    ops::i64_store(vm, 0, l21, 0u32, l19)?;
                    ops::i64_store(vm, 0, l21, 8u32, l20)?;
                    s_i64_0 = dispatch.call_p_i32_i64_i32_i32_ret_i64(vm, c_map, 6usize, l0, l4, l18, l21, host)?;
                    l4 = s_i64_0;
                    continue 'blk_2;
                } else {
                }
            }
            'blk_12: {
                if ops::i32_eq(l8, 203i32) != 0 {
                    l4 = ops::i64_add(l4, 1i64);
                    'blk_13: {
                        'blk_14: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_eqz(ops::i64_lt_u(l4, l2)) != 0 {
                                break 'blk_13;
                            }
                            l22 = 1114112i64;
                            l23 = 0i64;
                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l24 = s_i32_2;
                            ops::i64_store(vm, 0, l24, 0u32, l22)?;
                            ops::i64_store(vm, 0, l24, 8u32, l23)?;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l4, l24, host)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                            l25 = s_i32_0;
                            l4 = ops::i64_add(l4, 1i64);
                            'blk_15: {
                                if ops::i32_eq(l25, 204i32) != 0 {
                                    break 'blk_13;
                                } else {
                                }
                            }
                            continue 'blk_14;
                            break 'blk_14;
                        }
                    }
                    continue 'blk_2;
                } else {
                }
            }
            l4 = ops::i64_add(l4, 1i64);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l26 = 0i32;
    vm.set_mapped_i32(g_map, 0usize, l3)?;
    return Ok(l26);
    }

    #[inline(never)]
    pub fn f_0e9906df573d(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l35: i64 = 0i64;
    let mut l36: i64 = 0i64;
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
    let mut l79: i64 = 0i64;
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
    let mut l91: i64 = 0i64;
    let mut l92: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l3 = s_i32_0;
    l4 = l0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, 16i64, host)?;
    l5 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l7 = s_i32_0;
    ops::i32_store(vm, 0, l7, 0u32, ops::i32_add(l7, 16i32))?;
    ops::i32_store(vm, 0, l7, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l7, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l7, 12u32, 1i32)?;
    l6 = l7;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l9 = s_i32_0;
    ops::i32_store(vm, 0, l9, 0u32, ops::i32_add(l9, 16i32))?;
    ops::i32_store(vm, 0, l9, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l9, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l9, 12u32, 1i32)?;
    l8 = l9;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, 8i64, host)?;
    l10 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, 16i64, host)?;
    l11 = s_i32_0;
    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 3usize, host)?;
    l12 = s_i32_0;
    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 3usize, host)?;
    l13 = s_i32_0;
    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 3usize, host)?;
    l14 = s_i32_0;
    l15 = l1;
    s_i32_0 = ops::i32_load(vm, 0, l15, 0u32)?;
    l16 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l15, 4u32)?;
    l17 = s_i32_0;
    l18 = 0i32;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l18, l17) != 0 {
                break 'blk_1;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l16, ops::i32_mul(l18, 4i32)), 0u32)?;
            l19 = s_i32_0;
            'blk_3: {
                s_i32_0 = ops::i32_load8_u(vm, 0, l19, 0u32)?;
                'blk_4: {
                    if s_i32_0 != 0 {
                        s_i32_0 = ops::i32_load(vm, 0, l19, 12u32)?;
                        s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
                        'blk_5: {
                            if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                                s_i32_1 = ops::i32_load(vm, 0, l19, 12u32)?;
                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l8, s_i32_1, host)?;
                                s_i32_0 = ops::i32_eqz(s_i32_0);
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
                        s_i32_1 = ops::i32_load(vm, 0, l19, 12u32)?;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l8, s_i32_1, host)?;
                        l8 = s_i32_0;
                        s_i32_1 = ops::i32_load(vm, 0, l19, 12u32)?;
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l10, s_i32_1, host)?;
                    } else {
                    }
                }
                s_i32_0 = ops::i32_load(vm, 0, l19, 28u32)?;
                l20 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l20, 0u32)?;
                l21 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l20, 4u32)?;
                l22 = s_i32_0;
                l23 = 0i32;
                'blk_7: {
                    'blk_8: loop {
                        vm.deduct_1(host)?;
                        if ops::i32_ge_u(l23, l22) != 0 {
                            break 'blk_7;
                        }
                        s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l21, ops::i32_mul(l23, 4i32)), 0u32)?;
                        l24 = s_i32_0;
                        'blk_9: {
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l13, l24, host)?;
                            l13 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l14, l24, host)?;
                            l14 = s_i32_0;
                        }
                        l23 = ops::i32_add(l23, 1i32);
                        continue 'blk_8;
                        break 'blk_8;
                    }
                }
                s_i32_0 = ops::i32_load(vm, 0, l19, 20u32)?;
                l25 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l25, 0u32)?;
                l26 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l25, 4u32)?;
                l27 = s_i32_0;
                l28 = 0i32;
                'blk_10: {
                    'blk_11: loop {
                        vm.deduct_1(host)?;
                        if ops::i32_ge_u(l28, l27) != 0 {
                            break 'blk_10;
                        }
                        s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l26, ops::i32_mul(l28, 4i32)), 0u32)?;
                        l29 = s_i32_0;
                        'blk_12: {
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l8, l29, host)?;
                            'blk_13: {
                                if ops::i32_eqz(s_i32_0) != 0 {
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l8, l29, host)?;
                                    l8 = s_i32_0;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l10, l29, host)?;
                                } else {
                                }
                            }
                        }
                        l28 = ops::i32_add(l28, 1i32);
                        continue 'blk_11;
                        break 'blk_11;
                    }
                }
                s_i32_0 = ops::i32_load(vm, 0, l19, 32u32)?;
                l30 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l30, 0u32)?;
                l31 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l30, 4u32)?;
                l32 = s_i32_0;
                l33 = 0i32;
                'blk_14: {
                    'blk_15: loop {
                        vm.deduct_1(host)?;
                        if ops::i32_ge_u(l33, l32) != 0 {
                            break 'blk_14;
                        }
                        s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l31, ops::i32_mul(l33, 4i32)), 0u32)?;
                        l34 = s_i32_0;
                        'blk_16: {
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l12, l34, host)?;
                            'blk_17: {
                                if ops::i32_eqz(s_i32_0) != 0 {
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l12, l34, host)?;
                                    l12 = s_i32_0;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l11, l34, host)?;
                                } else {
                                }
                            }
                        }
                        l33 = ops::i32_add(l33, 1i32);
                        continue 'blk_15;
                        break 'blk_15;
                    }
                }
            }
            l18 = ops::i32_add(l18, 1i32);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l35 = 0i64;
    l36 = 0i64;
    'blk_18: {
        'blk_19: loop {
            vm.deduct_1(host)?;
            s_i32_1 = ops::i32_load(vm, 0, l10, 4u32)?;
            'blk_20: {
                if ops::i64_lt_u(l35, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_1 = ops::i32_load(vm, 0, l11, 4u32)?;
                    s_i32_0 = ops::i64_lt_u(l36, ops::i64_extend_i32_u(s_i32_1));
                }
            }
            if ops::i32_eqz(s_i32_0) != 0 {
                break 'blk_18;
            }
            'blk_21: {
                'blk_22: loop {
                    vm.deduct_1(host)?;
                    s_i32_1 = ops::i32_load(vm, 0, l10, 4u32)?;
                    if ops::i32_eqz(ops::i64_lt_u(l35, ops::i64_extend_i32_u(s_i32_1))) != 0 {
                        break 'blk_21;
                    }
                    l37 = l35;
                    s_i32_1 = ops::i32_load(vm, 0, l10, 4u32)?;
                    'blk_23: {
                        if ops::i64_lt_u(l37, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                            l38 = 1i32;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l10, l37, host)?;
                            l39 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                            l40 = s_i32_0;
                            ops::i32_store8(vm, 0, l40, 0u32, l38)?;
                            ops::i32_store(vm, 0, l40, 4u32, l39)?;
                            s_i32_0 = l40;
                        } else {
                            l41 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l42 = s_i32_0;
                            ops::i32_store(vm, 0, l42, 0u32, ops::i32_add(l42, 16i32))?;
                            ops::i32_store(vm, 0, l42, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l42, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l42, 12u32, 1i32)?;
                            l43 = l42;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                            l44 = s_i32_0;
                            ops::i32_store8(vm, 0, l44, 0u32, l41)?;
                            ops::i32_store(vm, 0, l44, 4u32, l43)?;
                            s_i32_0 = l44;
                        }
                    }
                    l45 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l45, 0u32)?;
                    'blk_24: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l45, 4u32)?;
                            l46 = s_i32_0;
                            s_i32_0 = l46;
                        } else {
                            break 'blk_21;
                        }
                    }
                    l47 = s_i32_0;
                    l35 = ops::i64_add(l35, 1i64);
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l6, l47, host)?;
                    'blk_25: {
                        if s_i32_0 != 0 {
                            continue 'blk_22;
                        } else {
                        }
                    }
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l6, l47, host)?;
                    l6 = s_i32_0;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l47, host)?;
                    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 11usize, l4, s_i32_1, l2, host)?;
                    l48 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l48, 0u32)?;
                    l4 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l48, 4u32)?;
                    'blk_26: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l49 = l48;
                            l50 = l14;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                            l51 = s_i32_0;
                            ops::i32_store(vm, 0, l51, 0u32, l49)?;
                            ops::i32_store(vm, 0, l51, 4u32, l50)?;
                            l52 = l51;
                            vm.set_mapped_i32(g_map, 0usize, l3)?;
                            return Ok(l52);
                        } else {
                        }
                    }
                    s_i32_0 = ops::i32_load(vm, 0, l48, 8u32)?;
                    l53 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l53, 0u32)?;
                    l54 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l53, 4u32)?;
                    l55 = s_i32_0;
                    l56 = 0i32;
                    'blk_27: {
                        'blk_28: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_ge_u(l56, l55) != 0 {
                                break 'blk_27;
                            }
                            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l54, ops::i32_mul(l56, 4i32)), 0u32)?;
                            l57 = s_i32_0;
                            'blk_29: {
                                l58 = 0i32;
                                l59 = l1;
                                s_i32_0 = ops::i32_load(vm, 0, l59, 0u32)?;
                                l60 = s_i32_0;
                                s_i32_0 = ops::i32_load(vm, 0, l59, 4u32)?;
                                l61 = s_i32_0;
                                l62 = 0i32;
                                'blk_30: {
                                    'blk_31: loop {
                                        vm.deduct_1(host)?;
                                        if ops::i32_ge_u(l62, l61) != 0 {
                                            break 'blk_30;
                                        }
                                        s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l60, ops::i32_mul(l62, 4i32)), 0u32)?;
                                        l63 = s_i32_0;
                                        'blk_32: {
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l63, 0u32)?;
                                            s_i32_1 = ops::i32_load8_u(vm, 0, l57, 0u32)?;
                                            'blk_33: {
                                                if ops::i32_eq(s_i32_0, s_i32_1) != 0 {
                                                    s_i32_0 = ops::i32_load(vm, 0, l63, 12u32)?;
                                                    s_i32_1 = ops::i32_load(vm, 0, l57, 12u32)?;
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, s_i32_0, s_i32_1, host)?;
                                                } else {
                                                    s_i32_0 = 0i32;
                                                }
                                            }
                                            'blk_34: {
                                                if s_i32_0 != 0 {
                                                    l58 = 1i32;
                                                    break 'blk_30;
                                                } else {
                                                }
                                            }
                                        }
                                        l62 = ops::i32_add(l62, 1i32);
                                        continue 'blk_31;
                                        break 'blk_31;
                                    }
                                }
                                'blk_35: {
                                    if l58 != 0 {
                                        break 'blk_29;
                                    } else {
                                    }
                                }
                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l5, l57, host)?;
                                s_i32_0 = ops::i32_load(vm, 0, l57, 28u32)?;
                                l64 = s_i32_0;
                                s_i32_0 = ops::i32_load(vm, 0, l64, 0u32)?;
                                l65 = s_i32_0;
                                s_i32_0 = ops::i32_load(vm, 0, l64, 4u32)?;
                                l66 = s_i32_0;
                                l67 = 0i32;
                                'blk_36: {
                                    'blk_37: loop {
                                        vm.deduct_1(host)?;
                                        if ops::i32_ge_u(l67, l66) != 0 {
                                            break 'blk_36;
                                        }
                                        s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l65, ops::i32_mul(l67, 4i32)), 0u32)?;
                                        l68 = s_i32_0;
                                        'blk_38: {
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l13, l68, host)?;
                                            l13 = s_i32_0;
                                        }
                                        l67 = ops::i32_add(l67, 1i32);
                                        continue 'blk_37;
                                        break 'blk_37;
                                    }
                                }
                                s_i32_0 = ops::i32_load(vm, 0, l57, 20u32)?;
                                l69 = s_i32_0;
                                s_i32_0 = ops::i32_load(vm, 0, l69, 0u32)?;
                                l70 = s_i32_0;
                                s_i32_0 = ops::i32_load(vm, 0, l69, 4u32)?;
                                l71 = s_i32_0;
                                l72 = 0i32;
                                'blk_39: {
                                    'blk_40: loop {
                                        vm.deduct_1(host)?;
                                        if ops::i32_ge_u(l72, l71) != 0 {
                                            break 'blk_39;
                                        }
                                        s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l70, ops::i32_mul(l72, 4i32)), 0u32)?;
                                        l73 = s_i32_0;
                                        'blk_41: {
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l8, l73, host)?;
                                            'blk_42: {
                                                if ops::i32_eqz(s_i32_0) != 0 {
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l8, l73, host)?;
                                                    l8 = s_i32_0;
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l10, l73, host)?;
                                                } else {
                                                }
                                            }
                                        }
                                        l72 = ops::i32_add(l72, 1i32);
                                        continue 'blk_40;
                                        break 'blk_40;
                                    }
                                }
                                s_i32_0 = ops::i32_load(vm, 0, l57, 32u32)?;
                                l74 = s_i32_0;
                                s_i32_0 = ops::i32_load(vm, 0, l74, 0u32)?;
                                l75 = s_i32_0;
                                s_i32_0 = ops::i32_load(vm, 0, l74, 4u32)?;
                                l76 = s_i32_0;
                                l77 = 0i32;
                                'blk_43: {
                                    'blk_44: loop {
                                        vm.deduct_1(host)?;
                                        if ops::i32_ge_u(l77, l76) != 0 {
                                            break 'blk_43;
                                        }
                                        s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l75, ops::i32_mul(l77, 4i32)), 0u32)?;
                                        l78 = s_i32_0;
                                        'blk_45: {
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l12, l78, host)?;
                                            'blk_46: {
                                                if ops::i32_eqz(s_i32_0) != 0 {
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l12, l78, host)?;
                                                    l12 = s_i32_0;
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l11, l78, host)?;
                                                } else {
                                                }
                                            }
                                        }
                                        l77 = ops::i32_add(l77, 1i32);
                                        continue 'blk_44;
                                        break 'blk_44;
                                    }
                                }
                            }
                            l56 = ops::i32_add(l56, 1i32);
                            continue 'blk_28;
                            break 'blk_28;
                        }
                    }
                    continue 'blk_22;
                    break 'blk_22;
                }
            }
            s_i32_1 = ops::i32_load(vm, 0, l11, 4u32)?;
            'blk_47: {
                if ops::i64_lt_u(l36, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    l79 = l36;
                    s_i32_1 = ops::i32_load(vm, 0, l11, 4u32)?;
                    'blk_48: {
                        if ops::i64_lt_u(l79, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                            l80 = 1i32;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l11, l79, host)?;
                            l81 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                            l82 = s_i32_0;
                            ops::i32_store8(vm, 0, l82, 0u32, l80)?;
                            ops::i32_store(vm, 0, l82, 4u32, l81)?;
                            s_i32_0 = l82;
                        } else {
                            l83 = 0i32;
                            l84 = 0i64;
                            l85 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l86 = s_i32_0;
                            ops::i64_store(vm, 0, l86, 0u32, l84)?;
                            ops::i64_store(vm, 0, l86, 8u32, l85)?;
                            l87 = l86;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                            l88 = s_i32_0;
                            ops::i32_store8(vm, 0, l88, 0u32, l83)?;
                            ops::i32_store(vm, 0, l88, 4u32, l87)?;
                            s_i32_0 = l88;
                        }
                    }
                    l89 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l89, 0u32)?;
                    'blk_49: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l89, 4u32)?;
                            l90 = s_i32_0;
                            s_i32_0 = l90;
                        } else {
                            l91 = 0i64;
                            l92 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l93 = s_i32_0;
                            ops::i64_store(vm, 0, l93, 0u32, l91)?;
                            ops::i64_store(vm, 0, l93, 8u32, l92)?;
                            s_i32_0 = l93;
                        }
                    }
                    l94 = s_i32_0;
                    l36 = ops::i64_add(l36, 1i64);
                    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 13usize, l4, l94, l2, l13, host)?;
                    l95 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l95, 0u32)?;
                    l4 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l95, 4u32)?;
                    'blk_50: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l96 = l4;
                            l97 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l98 = s_i32_0;
                            ops::i32_store(vm, 0, l98, 0u32, ops::i32_add(l98, 16i32))?;
                            ops::i32_store(vm, 0, l98, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l98, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l98, 12u32, 1i32)?;
                            l99 = l98;
                            s_i32_0 = ops::i32_load(vm, 0, l95, 8u32)?;
                            l100 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l101 = s_i32_0;
                            ops::i32_store(vm, 0, l101, 0u32, l96)?;
                            ops::i32_store8(vm, 0, l101, 4u32, l97)?;
                            ops::i32_store(vm, 0, l101, 8u32, l99)?;
                            ops::i32_store(vm, 0, l101, 12u32, l100)?;
                            l102 = l101;
                            l103 = l14;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                            l104 = s_i32_0;
                            ops::i32_store(vm, 0, l104, 0u32, l102)?;
                            ops::i32_store(vm, 0, l104, 4u32, l103)?;
                            l105 = l104;
                            vm.set_mapped_i32(g_map, 0usize, l3)?;
                            return Ok(l105);
                        } else {
                        }
                    }
                    s_i32_0 = ops::i32_load8_u(vm, 0, l95, 12u32)?;
                    'blk_51: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l95, 16u32)?;
                            l106 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l8, l106, host)?;
                            'blk_52: {
                                if ops::i32_eqz(s_i32_0) != 0 {
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l8, l106, host)?;
                                    l8 = s_i32_0;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l10, l106, host)?;
                                } else {
                                }
                            }
                        } else {
                            s_i32_0 = ops::i32_load(vm, 0, l95, 20u32)?;
                            l107 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l107, 0u32)?;
                            l108 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l107, 4u32)?;
                            l109 = s_i32_0;
                            l110 = 0i32;
                            'blk_53: {
                                'blk_54: loop {
                                    vm.deduct_1(host)?;
                                    if ops::i32_ge_u(l110, l109) != 0 {
                                        break 'blk_53;
                                    }
                                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l108, ops::i32_mul(l110, 4i32)), 0u32)?;
                                    l111 = s_i32_0;
                                    'blk_55: {
                                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l5, l111, host)?;
                                        s_i32_0 = ops::i32_load(vm, 0, l111, 28u32)?;
                                        l112 = s_i32_0;
                                        s_i32_0 = ops::i32_load(vm, 0, l112, 0u32)?;
                                        l113 = s_i32_0;
                                        s_i32_0 = ops::i32_load(vm, 0, l112, 4u32)?;
                                        l114 = s_i32_0;
                                        l115 = 0i32;
                                        'blk_56: {
                                            'blk_57: loop {
                                                vm.deduct_1(host)?;
                                                if ops::i32_ge_u(l115, l114) != 0 {
                                                    break 'blk_56;
                                                }
                                                s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l113, ops::i32_mul(l115, 4i32)), 0u32)?;
                                                l116 = s_i32_0;
                                                'blk_58: {
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l13, l116, host)?;
                                                    l13 = s_i32_0;
                                                }
                                                l115 = ops::i32_add(l115, 1i32);
                                                continue 'blk_57;
                                                break 'blk_57;
                                            }
                                        }
                                        s_i32_0 = ops::i32_load(vm, 0, l111, 20u32)?;
                                        l117 = s_i32_0;
                                        s_i32_0 = ops::i32_load(vm, 0, l117, 0u32)?;
                                        l118 = s_i32_0;
                                        s_i32_0 = ops::i32_load(vm, 0, l117, 4u32)?;
                                        l119 = s_i32_0;
                                        l120 = 0i32;
                                        'blk_59: {
                                            'blk_60: loop {
                                                vm.deduct_1(host)?;
                                                if ops::i32_ge_u(l120, l119) != 0 {
                                                    break 'blk_59;
                                                }
                                                s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l118, ops::i32_mul(l120, 4i32)), 0u32)?;
                                                l121 = s_i32_0;
                                                'blk_61: {
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l8, l121, host)?;
                                                    'blk_62: {
                                                        if ops::i32_eqz(s_i32_0) != 0 {
                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l8, l121, host)?;
                                                            l8 = s_i32_0;
                                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l10, l121, host)?;
                                                        } else {
                                                        }
                                                    }
                                                }
                                                l120 = ops::i32_add(l120, 1i32);
                                                continue 'blk_60;
                                                break 'blk_60;
                                            }
                                        }
                                        s_i32_0 = ops::i32_load(vm, 0, l111, 32u32)?;
                                        l122 = s_i32_0;
                                        s_i32_0 = ops::i32_load(vm, 0, l122, 0u32)?;
                                        l123 = s_i32_0;
                                        s_i32_0 = ops::i32_load(vm, 0, l122, 4u32)?;
                                        l124 = s_i32_0;
                                        l125 = 0i32;
                                        'blk_63: {
                                            'blk_64: loop {
                                                vm.deduct_1(host)?;
                                                if ops::i32_ge_u(l125, l124) != 0 {
                                                    break 'blk_63;
                                                }
                                                s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l123, ops::i32_mul(l125, 4i32)), 0u32)?;
                                                l126 = s_i32_0;
                                                'blk_65: {
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l12, l126, host)?;
                                                    'blk_66: {
                                                        if ops::i32_eqz(s_i32_0) != 0 {
                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l12, l126, host)?;
                                                            l12 = s_i32_0;
                                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l11, l126, host)?;
                                                        } else {
                                                        }
                                                    }
                                                }
                                                l125 = ops::i32_add(l125, 1i32);
                                                continue 'blk_64;
                                                break 'blk_64;
                                            }
                                        }
                                    }
                                    l110 = ops::i32_add(l110, 1i32);
                                    continue 'blk_54;
                                    break 'blk_54;
                                }
                            }
                        }
                    }
                } else {
                }
            }
            continue 'blk_19;
            break 'blk_19;
        }
    }
    l127 = l4;
    l128 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, l5, host)?;
    l129 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l130 = s_i32_0;
    ops::i32_store(vm, 0, l130, 0u32, ops::i32_add(l130, 16i32))?;
    ops::i32_store(vm, 0, l130, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l130, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l130, 12u32, 1i32)?;
    l131 = l130;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l132 = s_i32_0;
    ops::i32_store(vm, 0, l132, 0u32, l127)?;
    ops::i32_store8(vm, 0, l132, 4u32, l128)?;
    ops::i32_store(vm, 0, l132, 8u32, l129)?;
    ops::i32_store(vm, 0, l132, 12u32, l131)?;
    l133 = l132;
    l134 = l14;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
    l135 = s_i32_0;
    ops::i32_store(vm, 0, l135, 0u32, l133)?;
    ops::i32_store(vm, 0, l135, 4u32, l134)?;
    l136 = l135;
    vm.set_mapped_i32(g_map, 0usize, l3)?;
    return Ok(l136);
    }

    #[inline(never)]
    pub fn f_79710f45bed5(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = p2;
    let mut l3: i32 = 0i32;
    let mut l4: i64 = 0i64;
    let mut l5: i64 = 0i64;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i64 = 0i64;
    let mut l9: i64 = 0i64;
    let mut l10: i64 = 0i64;
    let mut l11: i32 = 0i32;
    let mut l12: i64 = 0i64;
    let mut l13: i64 = 0i64;
    let mut l14: i64 = 0i64;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l3 = s_i32_0;
    l4 = 1114112i64;
    l5 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l6 = s_i32_2;
    ops::i64_store(vm, 0, l6, 0u32, l4)?;
    ops::i64_store(vm, 0, l6, 8u32, l5)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l1, l6, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
    l7 = s_i32_0;
    l8 = ops::i64_add(l1, 1i64);
    'blk_1: {
        if ops::i32_eq(l7, 2239i32) != 0 {
            'blk_2: {
                if ops::i64_lt_u(l8, l2) != 0 {
                    l9 = 1114112i64;
                    l10 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l11 = s_i32_2;
                    ops::i64_store(vm, 0, l11, 0u32, l9)?;
                    ops::i64_store(vm, 0, l11, 8u32, l10)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l8, l11, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                    s_i32_0 = ops::i32_eq(s_i32_0, 255i32);
                } else {
                    s_i32_0 = 0i32;
                }
            }
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_3: {
        if s_i32_0 != 0 {
            s_i64_0 = 3i64;
        } else {
            s_i64_0 = 2i64;
        }
    }
    l12 = s_i64_0;
    l13 = ops::i64_add(l1, l12);
    'blk_4: {
        if ops::i64_gt_u(l13, l2) != 0 {
            s_i64_0 = l2;
        } else {
            s_i64_0 = l13;
        }
    }
    l14 = s_i64_0;
    vm.set_mapped_i32(g_map, 0usize, l3)?;
    return Ok(l14);
    }

    #[inline(never)]
    pub fn f_8be9a98c2b1e(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i64 = 0i64;
    let mut l3: i32 = 0i32;
    let mut l4: i64 = 0i64;
    let mut l5: i64 = 0i64;
    let mut l6: i32 = 0i32;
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
    let mut l20: i32 = 0i32;
    let mut l21: i64 = 0i64;
    let mut l22: i64 = 0i64;
    let mut l23: i32 = 0i32;
    let mut l24: i64 = 0i64;
    let mut l25: i64 = 0i64;
    let mut l26: i32 = 0i32;
    let mut l27: i64 = 0i64;
    let mut l28: i64 = 0i64;
    let mut l29: i32 = 0i32;
    let mut l30: i64 = 0i64;
    let mut l31: i64 = 0i64;
    let mut l32: i32 = 0i32;
    let mut l33: i64 = 0i64;
    let mut l34: i32 = 0i32;
    let mut l35: i64 = 0i64;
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
    let mut l47: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l2 = ops::i64_extend_i32_u(s_i32_0);
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, l2, host)?;
    l3 = s_i32_0;
    l4 = 0i64;
    l5 = 0i64;
    l6 = 0i32;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l5, l2)) != 0 {
                break 'blk_1;
            }
            l7 = 1114112i64;
            l8 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l9 = s_i32_2;
            ops::i64_store(vm, 0, l9, 0u32, l7)?;
            ops::i64_store(vm, 0, l9, 8u32, l8)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l0, l5, l9, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
            l10 = s_i32_0;
            'blk_3: {
                if ops::i32_eq(l10, 255i32) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = ops::i32_eq(l10, 2239i32);
                }
            }
            'blk_4: {
                if s_i32_0 != 0 {
                    s_i64_0 = dispatch.call_p_i32_i64_i64_ret_i64(vm, c_map, 5usize, l0, l5, l2, host)?;
                    l5 = s_i64_0;
                    continue 'blk_2;
                } else {
                }
            }
            'blk_5: {
                if ops::i32_eq(l10, 203i32) != 0 {
                    l5 = ops::i64_add(l5, 1i64);
                    'blk_6: {
                        'blk_7: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_eqz(ops::i64_lt_u(l5, l2)) != 0 {
                                break 'blk_6;
                            }
                            l11 = 1114112i64;
                            l12 = 0i64;
                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l13 = s_i32_2;
                            ops::i64_store(vm, 0, l13, 0u32, l11)?;
                            ops::i64_store(vm, 0, l13, 8u32, l12)?;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l0, l5, l13, host)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
                            l14 = s_i32_0;
                            l5 = ops::i64_add(l5, 1i64);
                            'blk_8: {
                                if ops::i32_eq(l14, 204i32) != 0 {
                                    break 'blk_6;
                                } else {
                                }
                            }
                            continue 'blk_7;
                            break 'blk_7;
                        }
                    }
                    continue 'blk_2;
                } else {
                }
            }
            'blk_9: {
                if ops::i32_eq(l10, 246i32) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = ops::i32_eq(l10, 247i32);
                }
            }
            'blk_10: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    'blk_11: {
                        if ops::i32_eq(l10, 249i32) != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_0 = ops::i32_eq(l10, 250i32);
                        }
                    }
                }
            }
            'blk_12: {
                if s_i32_0 != 0 {
                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 6usize, l0, l5, host)?;
                    l5 = s_i64_0;
                    continue 'blk_2;
                } else {
                }
            }
            'blk_13: {
                if ops::i32_eq(l10, 260i32) != 0 {
                    l15 = 1114372i64;
                    l16 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l17 = s_i32_2;
                    ops::i64_store(vm, 0, l17, 0u32, l15)?;
                    ops::i64_store(vm, 0, l17, 8u32, l16)?;
                    l18 = 1114373i64;
                    l19 = 0i64;
                    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l20 = s_i32_3;
                    ops::i64_store(vm, 0, l20, 0u32, l18)?;
                    ops::i64_store(vm, 0, l20, 8u32, l19)?;
                    s_i64_0 = dispatch.call_p_i32_i64_i32_i32_ret_i64(vm, c_map, 7usize, l0, l5, l17, l20, host)?;
                    l5 = s_i64_0;
                    continue 'blk_2;
                } else {
                }
            }
            'blk_14: {
                if ops::i32_eq(l10, 270i32) != 0 {
                    l21 = 1114382i64;
                    l22 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l23 = s_i32_2;
                    ops::i64_store(vm, 0, l23, 0u32, l21)?;
                    ops::i64_store(vm, 0, l23, 8u32, l22)?;
                    l24 = 1114383i64;
                    l25 = 0i64;
                    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l26 = s_i32_3;
                    ops::i64_store(vm, 0, l26, 0u32, l24)?;
                    ops::i64_store(vm, 0, l26, 8u32, l25)?;
                    s_i64_0 = dispatch.call_p_i32_i64_i32_i32_ret_i64(vm, c_map, 7usize, l0, l5, l23, l26, host)?;
                    l5 = s_i64_0;
                    continue 'blk_2;
                } else {
                }
            }
            'blk_15: {
                if ops::i32_eq(l10, 2203i32) != 0 {
                    l27 = 1116315i64;
                    l28 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l29 = s_i32_2;
                    ops::i64_store(vm, 0, l29, 0u32, l27)?;
                    ops::i64_store(vm, 0, l29, 8u32, l28)?;
                    l30 = 1116316i64;
                    l31 = 0i64;
                    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l32 = s_i32_3;
                    ops::i64_store(vm, 0, l32, 0u32, l30)?;
                    ops::i64_store(vm, 0, l32, 8u32, l31)?;
                    s_i64_0 = dispatch.call_p_i32_i64_i32_i32_ret_i64(vm, c_map, 7usize, l0, l5, l29, l32, host)?;
                    l33 = s_i64_0;
                    l34 = l0;
                    l35 = l4;
                    l36 = l5;
                    'blk_16: {
                        if ops::i64_le_u(l35, l36) != 0 {
                            s_i32_1 = ops::i32_load(vm, 0, l34, 4u32)?;
                            s_i32_0 = ops::i64_le_u(l36, ops::i64_extend_i32_u(s_i32_1));
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    'blk_17: {
                        if s_i32_0 != 0 {
                            l37 = 1i32;
                            s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 8usize, l34, l35, l36, host)?;
                            l38 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                            l39 = s_i32_0;
                            ops::i32_store8(vm, 0, l39, 0u32, l37)?;
                            ops::i32_store(vm, 0, l39, 4u32, l38)?;
                            s_i32_0 = l39;
                        } else {
                            l40 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l41 = s_i32_0;
                            ops::i32_store(vm, 0, l41, 0u32, ops::i32_add(l41, 16i32))?;
                            ops::i32_store(vm, 0, l41, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l41, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l41, 12u32, 1i32)?;
                            l42 = l41;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                            l43 = s_i32_0;
                            ops::i32_store8(vm, 0, l43, 0u32, l40)?;
                            ops::i32_store(vm, 0, l43, 4u32, l42)?;
                            s_i32_0 = l43;
                        }
                    }
                    l44 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l44, 0u32)?;
                    'blk_18: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l44, 4u32)?;
                            l45 = s_i32_0;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l3, l45, host)?;
                        } else {
                        }
                    }
                    l46 = l0;
                    l47 = l5;
                    l48 = l33;
                    'blk_19: {
                        if ops::i64_le_u(l47, l48) != 0 {
                            s_i32_1 = ops::i32_load(vm, 0, l46, 4u32)?;
                            s_i32_0 = ops::i64_le_u(l48, ops::i64_extend_i32_u(s_i32_1));
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    'blk_20: {
                        if s_i32_0 != 0 {
                            l49 = 1i32;
                            vm.deduct_1(host)?;
                            s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 8usize, l46, l47, l48, host)?;
                            l50 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                            l51 = s_i32_0;
                            ops::i32_store8(vm, 0, l51, 0u32, l49)?;
                            ops::i32_store(vm, 0, l51, 4u32, l50)?;
                            s_i32_0 = l51;
                        } else {
                            l52 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            vm.deduct_1(host)?;
                            l53 = s_i32_0;
                            ops::i32_store(vm, 0, l53, 0u32, ops::i32_add(l53, 16i32))?;
                            ops::i32_store(vm, 0, l53, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l53, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l53, 12u32, 1i32)?;
                            l54 = l53;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                            l55 = s_i32_0;
                            ops::i32_store8(vm, 0, l55, 0u32, l52)?;
                            ops::i32_store(vm, 0, l55, 4u32, l54)?;
                            s_i32_0 = l55;
                        }
                    }
                    l56 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l56, 0u32)?;
                    'blk_21: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l56, 4u32)?;
                            l57 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l57, host)?;
                            l58 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l58, 4u32)?;
                            s_i32_1 = ops::i32_load(vm, 0, l57, 4u32)?;
                            'blk_22: {
                                if ops::i64_ne(ops::i64_extend_i32_u(s_i32_0), ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                    l6 = 1i32;
                                } else {
                                }
                            }
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l3, l58, host)?;
                        } else {
                        }
                    }
                    l4 = l33;
                    l5 = l33;
                    continue 'blk_2;
                } else {
                }
            }
            l5 = ops::i64_add(l5, 1i64);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    'blk_23: {
        if ops::i32_eqz(l6) != 0 {
            l59 = l0;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l59);
        } else {
        }
    }
    l60 = l0;
    l61 = l4;
    l62 = l2;
    'blk_24: {
        if ops::i64_le_u(l61, l62) != 0 {
            s_i32_1 = ops::i32_load(vm, 0, l60, 4u32)?;
            s_i32_0 = ops::i64_le_u(l62, ops::i64_extend_i32_u(s_i32_1));
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_25: {
        if s_i32_0 != 0 {
            l63 = 1i32;
            s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 8usize, l60, l61, l62, host)?;
            l64 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l65 = s_i32_0;
            ops::i32_store8(vm, 0, l65, 0u32, l63)?;
            ops::i32_store(vm, 0, l65, 4u32, l64)?;
            s_i32_0 = l65;
        } else {
            l66 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l67 = s_i32_0;
            ops::i32_store(vm, 0, l67, 0u32, ops::i32_add(l67, 16i32))?;
            ops::i32_store(vm, 0, l67, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l67, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l67, 12u32, 1i32)?;
            l68 = l67;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l69 = s_i32_0;
            ops::i32_store8(vm, 0, l69, 0u32, l66)?;
            ops::i32_store(vm, 0, l69, 4u32, l68)?;
            s_i32_0 = l69;
        }
    }
    l70 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l70, 0u32)?;
    'blk_26: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l70, 4u32)?;
            l71 = s_i32_0;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l3, l71, host)?;
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l3, host)?;
    l72 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l72);
    }

    #[inline(never)]
    pub fn f_d5383ce4afb3(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l29: i64 = 0i64;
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
    let mut l43: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l4 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l3, host)?;
    l5 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, 16i64, host)?;
    l6 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, 16i64, host)?;
    l7 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, 32i64, host)?;
    l8 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l10 = s_i32_0;
    ops::i32_store(vm, 0, l10, 0u32, ops::i32_add(l10, 16i32))?;
    ops::i32_store(vm, 0, l10, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l10, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l10, 12u32, 1i32)?;
    l9 = l10;
    l11 = 0i32;
    l12 = l5;
    s_i32_0 = ops::i32_load(vm, 0, l12, 0u32)?;
    l13 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l12, 4u32)?;
    l14 = s_i32_0;
    l15 = 0i32;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l15, l14) != 0 {
                break 'blk_1;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l13, ops::i32_mul(l15, 4i32)), 0u32)?;
            l16 = s_i32_0;
            'blk_3: {
                s_i32_0 = ops::i32_load(vm, 0, l16, 12u32)?;
                l17 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l17, 0u32)?;
                l18 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l17, 4u32)?;
                l19 = s_i32_0;
                l20 = 0i32;
                'blk_4: {
                    'blk_5: loop {
                        vm.deduct_1(host)?;
                        if ops::i32_ge_u(l20, l19) != 0 {
                            break 'blk_4;
                        }
                        s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l18, ops::i32_mul(l20, 4i32)), 0u32)?;
                        l21 = s_i32_0;
                        'blk_6: {
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l9, l21, host)?;
                            l9 = s_i32_0;
                        }
                        l20 = ops::i32_add(l20, 1i32);
                        continue 'blk_5;
                        break 'blk_5;
                    }
                }
                s_i32_1 = ops::i32_load(vm, 0, l16, 16u32)?;
                dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l6, s_i32_1, host)?;
                s_i32_1 = ops::i32_load(vm, 0, l16, 20u32)?;
                dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l7, s_i32_1, host)?;
                s_i32_1 = ops::i32_load(vm, 0, l16, 24u32)?;
                dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l8, s_i32_1, host)?;
                s_i32_0 = ops::i32_load8_u(vm, 0, l16, 10u32)?;
                'blk_7: {
                    if s_i32_0 != 0 {
                        l11 = 1i32;
                    } else {
                    }
                }
            }
            l15 = ops::i32_add(l15, 1i32);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l6, host)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, l0, host)?;
    l22 = s_i32_0;
    l23 = l2;
    l24 = 0i32;
    l25 = 1i32;
    l26 = l11;
    l27 = 1i32;
    l28 = 1i32;
    l29 = 0i64;
    l30 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l31 = s_i32_0;
    ops::i64_store(vm, 0, l31, 0u32, l29)?;
    ops::i64_store(vm, 0, l31, 8u32, l30)?;
    l32 = l31;
    l33 = l0;
    l34 = l1;
    l35 = l9;
    l36 = l22;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l7, host)?;
    l37 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l8, host)?;
    l38 = s_i32_0;
    l39 = l5;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l40 = s_i32_0;
    ops::i32_store(vm, 0, l40, 0u32, ops::i32_add(l40, 16i32))?;
    ops::i32_store(vm, 0, l40, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l40, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l40, 12u32, 1i32)?;
    l41 = l40;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 44i32, host)?;
    l42 = s_i32_0;
    ops::i32_store8(vm, 0, l42, 0u32, l23)?;
    ops::i32_store8(vm, 0, l42, 1u32, l24)?;
    ops::i32_store8(vm, 0, l42, 2u32, l25)?;
    ops::i32_store8(vm, 0, l42, 3u32, l26)?;
    ops::i32_store8(vm, 0, l42, 4u32, l27)?;
    ops::i32_store8(vm, 0, l42, 5u32, l28)?;
    ops::i32_store(vm, 0, l42, 8u32, l32)?;
    ops::i32_store(vm, 0, l42, 12u32, l33)?;
    ops::i32_store(vm, 0, l42, 16u32, l34)?;
    ops::i32_store(vm, 0, l42, 20u32, l35)?;
    ops::i32_store(vm, 0, l42, 24u32, l36)?;
    ops::i32_store(vm, 0, l42, 28u32, l37)?;
    ops::i32_store(vm, 0, l42, 32u32, l38)?;
    ops::i32_store(vm, 0, l42, 36u32, l39)?;
    ops::i32_store(vm, 0, l42, 40u32, l41)?;
    l43 = l42;
    vm.set_mapped_i32(g_map, 0usize, l4)?;
    return Ok(l43);
    }

    #[inline(never)]
    pub fn f_db945305a864(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l33: i64 = 0i64;
    let mut l34: i32 = 0i32;
    let mut l35: i32 = 0i32;
    let mut l36: i64 = 0i64;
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
    let mut l59: i64 = 0i64;
    let mut l60: i64 = 0i64;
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
    let mut l110: i64 = 0i64;
    let mut l111: i32 = 0i32;
    let mut l112: i64 = 0i64;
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
    let mut l148: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_4: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 1usize, host)?;
    l2 = s_i32_0;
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
                s_i32_0 = ops::i32_load(vm, 0, l7, 36u32)?;
                l8 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l8, 0u32)?;
                l9 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l8, 4u32)?;
                l10 = s_i32_0;
                l11 = 0i32;
                'blk_4: {
                    'blk_5: loop {
                        vm.deduct_1(host)?;
                        if ops::i32_ge_u(l11, l10) != 0 {
                            break 'blk_4;
                        }
                        s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l9, ops::i32_mul(l11, 4i32)), 0u32)?;
                        l12 = s_i32_0;
                        'blk_6: {
                            s_i32_0 = ops::i32_load8_u(vm, 0, l12, 8u32)?;
                            'blk_7: {
                                if s_i32_0 != 0 {
                                    s_i32_1 = ops::i32_load(vm, 0, l12, 4u32)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l2, s_i32_1, host)?;
                                    l2 = s_i32_0;
                                } else {
                                }
                            }
                        }
                        l11 = ops::i32_add(l11, 1i32);
                        continue 'blk_5;
                        break 'blk_5;
                    }
                }
            }
            l6 = ops::i32_add(l6, 1i32);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l13 = 1i32;
    l14 = 0i32;
    'blk_8: {
        'blk_9: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(l13) != 0 {
                break 'blk_8;
            }
            l13 = 0i32;
            l15 = l0;
            s_i32_0 = ops::i32_load(vm, 0, l15, 0u32)?;
            l16 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l15, 4u32)?;
            l17 = s_i32_0;
            l18 = 0i32;
            'blk_10: {
                'blk_11: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l18, l17) != 0 {
                        break 'blk_10;
                    }
                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l16, ops::i32_mul(l18, 4i32)), 0u32)?;
                    l19 = s_i32_0;
                    'blk_12: {
                        s_i32_0 = ops::i32_load(vm, 0, l19, 36u32)?;
                        l20 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l20, 0u32)?;
                        l21 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l20, 4u32)?;
                        l22 = s_i32_0;
                        l23 = 0i32;
                        'blk_13: {
                            'blk_14: loop {
                                vm.deduct_1(host)?;
                                if ops::i32_ge_u(l23, l22) != 0 {
                                    break 'blk_13;
                                }
                                s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l21, ops::i32_mul(l23, 4i32)), 0u32)?;
                                l24 = s_i32_0;
                                'blk_15: {
                                    s_i32_0 = ops::i32_load(vm, 0, l24, 4u32)?;
                                    l25 = s_i32_0;
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l24, 10u32)?;
                                    'blk_16: {
                                        if ops::i32_eqz(s_i32_0) != 0 {
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l2, l25, host)?;
                                            s_i32_0 = ops::i32_eqz(s_i32_0);
                                        } else {
                                            s_i32_0 = 0i32;
                                        }
                                    }
                                    'blk_17: {
                                        if s_i32_0 != 0 {
                                            l26 = 0i32;
                                            s_i32_0 = ops::i32_load(vm, 0, l24, 24u32)?;
                                            l27 = s_i32_0;
                                            s_i32_0 = ops::i32_load(vm, 0, l27, 0u32)?;
                                            l28 = s_i32_0;
                                            s_i32_0 = ops::i32_load(vm, 0, l27, 4u32)?;
                                            l29 = s_i32_0;
                                            l30 = 0i32;
                                            'blk_18: {
                                                'blk_19: loop {
                                                    vm.deduct_1(host)?;
                                                    if ops::i32_ge_u(l30, l29) != 0 {
                                                        break 'blk_18;
                                                    }
                                                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l28, ops::i32_mul(l30, 4i32)), 0u32)?;
                                                    l31 = s_i32_0;
                                                    'blk_20: {
                                                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l2, l31, host)?;
                                                        'blk_21: {
                                                            if s_i32_0 != 0 {
                                                                l26 = 1i32;
                                                                break 'blk_18;
                                                            } else {
                                                            }
                                                        }
                                                    }
                                                    l30 = ops::i32_add(l30, 1i32);
                                                    continue 'blk_19;
                                                    break 'blk_19;
                                                }
                                            }
                                            'blk_22: {
                                                if l26 != 0 {
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l2, l25, host)?;
                                                    l2 = s_i32_0;
                                                    l13 = 1i32;
                                                    l14 = 1i32;
                                                } else {
                                                }
                                            }
                                        } else {
                                        }
                                    }
                                }
                                l23 = ops::i32_add(l23, 1i32);
                                continue 'blk_14;
                                break 'blk_14;
                            }
                        }
                    }
                    l18 = ops::i32_add(l18, 1i32);
                    continue 'blk_11;
                    break 'blk_11;
                }
            }
            continue 'blk_9;
            break 'blk_9;
        }
    }
    'blk_23: {
        if ops::i32_eqz(l14) != 0 {
            l32 = l0;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l32);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l33 = ops::i64_extend_i32_u(s_i32_0);
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, 0i32, l33, host)?;
    l34 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 5usize, l33, host)?;
    l35 = s_i32_0;
    l36 = 0i64;
    'blk_24: {
        'blk_25: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l36, l33)) != 0 {
                break 'blk_24;
            }
            l37 = l36;
            s_i32_1 = ops::i32_load(vm, 0, l34, 4u32)?;
            'blk_26: {
                if ops::i64_lt_u(l37, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    l38 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l34, l37, host)?;
                    l39 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 4i32, host)?;
                    l40 = s_i32_0;
                    ops::i32_store8(vm, 0, l40, 0u32, l38)?;
                    ops::i32_store8(vm, 0, l40, 1u32, l39)?;
                    s_i32_0 = l40;
                } else {
                    l41 = 0i32;
                    l42 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 4i32, host)?;
                    l43 = s_i32_0;
                    ops::i32_store8(vm, 0, l43, 0u32, l41)?;
                    ops::i32_store8(vm, 0, l43, 1u32, l42)?;
                    s_i32_0 = l43;
                }
            }
            l44 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l44, 0u32)?;
            'blk_27: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load8_u(vm, 0, l44, 1u32)?;
                    l45 = s_i32_0;
                    s_i32_0 = l45;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            l46 = s_i32_0;
            'blk_28: {
                if l46 != 0 {
                    l36 = ops::i64_add(l36, 1i64);
                    continue 'blk_25;
                } else {
                }
            }
            l47 = l0;
            l48 = l36;
            s_i32_1 = ops::i32_load(vm, 0, l47, 4u32)?;
            'blk_29: {
                if ops::i64_lt_u(l48, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    l49 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 8usize, l47, l48, host)?;
                    l50 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 8i32, host)?;
                    l51 = s_i32_0;
                    ops::i32_store8(vm, 0, l51, 0u32, l49)?;
                    ops::i32_store(vm, 0, l51, 4u32, l50)?;
                    s_i32_0 = l51;
                } else {
                    l52 = 0i32;
                    l53 = 0i32;
                    l54 = 0i32;
                    l55 = 0i32;
                    l56 = 0i32;
                    l57 = 0i32;
                    l58 = 0i32;
                    l59 = 0i64;
                    l60 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                    l61 = s_i32_0;
                    ops::i64_store(vm, 0, l61, 0u32, l59)?;
                    ops::i64_store(vm, 0, l61, 8u32, l60)?;
                    l62 = l61;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                    l63 = s_i32_0;
                    ops::i32_store(vm, 0, l63, 0u32, ops::i32_add(l63, 16i32))?;
                    ops::i32_store(vm, 0, l63, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l63, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l63, 12u32, 1i32)?;
                    l64 = l63;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                    l65 = s_i32_0;
                    ops::i32_store(vm, 0, l65, 0u32, ops::i32_add(l65, 16i32))?;
                    ops::i32_store(vm, 0, l65, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l65, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l65, 12u32, 1i32)?;
                    l66 = l65;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                    l67 = s_i32_0;
                    ops::i32_store(vm, 0, l67, 0u32, ops::i32_add(l67, 16i32))?;
                    ops::i32_store(vm, 0, l67, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l67, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l67, 12u32, 1i32)?;
                    l68 = l67;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                    l69 = s_i32_0;
                    ops::i32_store(vm, 0, l69, 0u32, ops::i32_add(l69, 16i32))?;
                    ops::i32_store(vm, 0, l69, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l69, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l69, 12u32, 1i32)?;
                    l70 = l69;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                    l71 = s_i32_0;
                    ops::i32_store(vm, 0, l71, 0u32, ops::i32_add(l71, 16i32))?;
                    ops::i32_store(vm, 0, l71, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l71, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l71, 12u32, 1i32)?;
                    l72 = l71;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                    l73 = s_i32_0;
                    ops::i32_store(vm, 0, l73, 0u32, ops::i32_add(l73, 16i32))?;
                    ops::i32_store(vm, 0, l73, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l73, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l73, 12u32, 1i32)?;
                    l74 = l73;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                    l75 = s_i32_0;
                    ops::i32_store(vm, 0, l75, 0u32, ops::i32_add(l75, 16i32))?;
                    ops::i32_store(vm, 0, l75, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l75, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l75, 12u32, 1i32)?;
                    l76 = l75;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                    l77 = s_i32_0;
                    ops::i32_store(vm, 0, l77, 0u32, ops::i32_add(l77, 16i32))?;
                    ops::i32_store(vm, 0, l77, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l77, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l77, 12u32, 1i32)?;
                    l78 = l77;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 44i32, host)?;
                    l79 = s_i32_0;
                    ops::i32_store8(vm, 0, l79, 0u32, l53)?;
                    ops::i32_store8(vm, 0, l79, 1u32, l54)?;
                    ops::i32_store8(vm, 0, l79, 2u32, l55)?;
                    ops::i32_store8(vm, 0, l79, 3u32, l56)?;
                    ops::i32_store8(vm, 0, l79, 4u32, l57)?;
                    vm.deduct_1(host)?;
                    ops::i32_store8(vm, 0, l79, 5u32, l58)?;
                    ops::i32_store(vm, 0, l79, 8u32, l62)?;
                    ops::i32_store(vm, 0, l79, 12u32, l64)?;
                    ops::i32_store(vm, 0, l79, 16u32, l66)?;
                    ops::i32_store(vm, 0, l79, 20u32, l68)?;
                    ops::i32_store(vm, 0, l79, 24u32, l70)?;
                    ops::i32_store(vm, 0, l79, 28u32, l72)?;
                    ops::i32_store(vm, 0, l79, 32u32, l74)?;
                    ops::i32_store(vm, 0, l79, 36u32, l76)?;
                    ops::i32_store(vm, 0, l79, 40u32, l78)?;
                    l80 = l79;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 8i32, host)?;
                    l81 = s_i32_0;
                    ops::i32_store8(vm, 0, l81, 0u32, l52)?;
                    ops::i32_store(vm, 0, l81, 4u32, l80)?;
                    s_i32_0 = l81;
                }
            }
            l82 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l82, 0u32)?;
            'blk_30: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l82, 4u32)?;
                    l83 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l83, 4u32)?;
                    'blk_31: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            s_i32_0 = ops::i32_load8_u(vm, 0, l83, 0u32)?;
                            l84 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l83, 36u32)?;
                            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
                            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 5usize, ops::i64_extend_i32_u(s_i32_0), host)?;
                            l85 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l83, 36u32)?;
                            l86 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l86, 0u32)?;
                            l87 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l86, 4u32)?;
                            l88 = s_i32_0;
                            l89 = 0i32;
                            'blk_32: {
                                'blk_33: loop {
                                    vm.deduct_1(host)?;
                                    if ops::i32_ge_u(l89, l88) != 0 {
                                        break 'blk_32;
                                    }
                                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l87, ops::i32_mul(l89, 4i32)), 0u32)?;
                                    l90 = s_i32_0;
                                    'blk_34: {
                                        s_i32_1 = ops::i32_load(vm, 0, l90, 4u32)?;
                                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l2, s_i32_1, host)?;
                                        'blk_35: {
                                            if s_i32_0 != 0 {
                                                l84 = 1i32;
                                                l91 = l90;
                                                l92 = 1i32;
                                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 32i32, host)?;
                                                l93 = s_i32_1;
                                                vm.memory_copy(0, 0, l93, l91, 32i32, host)?;
                                                ops::i32_store8(vm, 0, l93, 8u32, l92)?;
                                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l85, l93, host)?;
                                            } else {
                                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l85, l90, host)?;
                                            }
                                        }
                                    }
                                    l89 = ops::i32_add(l89, 1i32);
                                    continue 'blk_33;
                                    break 'blk_33;
                                }
                            }
                            l94 = l83;
                            l95 = l84;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 44i32, host)?;
                            l96 = s_i32_1;
                            vm.memory_copy(0, 0, l96, l94, 44i32, host)?;
                            ops::i32_store8(vm, 0, l96, 0u32, l95)?;
                            l97 = l96;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l85, host)?;
                            l98 = s_i32_1;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 44i32, host)?;
                            l99 = s_i32_1;
                            vm.memory_copy(0, 0, l99, l97, 44i32, host)?;
                            ops::i32_store(vm, 0, l99, 36u32, l98)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l35, l99, host)?;
                        } else {
                            s_i32_0 = ops::i32_load8_u(vm, 0, l83, 0u32)?;
                            'blk_36: {
                                if s_i32_0 != 0 {
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l35, l83, host)?;
                                } else {
                                    s_i32_0 = ops::i32_load(vm, 0, l83, 36u32)?;
                                    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
                                    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 5usize, ops::i64_extend_i32_u(s_i32_0), host)?;
                                    l100 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 5usize, 4i64, host)?;
                                    l101 = s_i32_0;
                                    s_i32_0 = ops::i32_load(vm, 0, l83, 36u32)?;
                                    l102 = s_i32_0;
                                    s_i32_0 = ops::i32_load(vm, 0, l102, 0u32)?;
                                    l103 = s_i32_0;
                                    s_i32_0 = ops::i32_load(vm, 0, l102, 4u32)?;
                                    l104 = s_i32_0;
                                    l105 = 0i32;
                                    'blk_37: {
                                        'blk_38: loop {
                                            vm.deduct_1(host)?;
                                            if ops::i32_ge_u(l105, l104) != 0 {
                                                break 'blk_37;
                                            }
                                            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l103, ops::i32_mul(l105, 4i32)), 0u32)?;
                                            l106 = s_i32_0;
                                            'blk_39: {
                                                s_i32_1 = ops::i32_load(vm, 0, l106, 4u32)?;
                                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l2, s_i32_1, host)?;
                                                'blk_40: {
                                                    if s_i32_0 != 0 {
                                                        l107 = l106;
                                                        l108 = 1i32;
                                                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 32i32, host)?;
                                                        l109 = s_i32_1;
                                                        vm.memory_copy(0, 0, l109, l107, 32i32, host)?;
                                                        ops::i32_store8(vm, 0, l109, 8u32, l108)?;
                                                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l101, l109, host)?;
                                                    } else {
                                                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l100, l106, host)?;
                                                    }
                                                }
                                            }
                                            l105 = ops::i32_add(l105, 1i32);
                                            continue 'blk_38;
                                            break 'blk_38;
                                        }
                                    }
                                    s_i32_0 = ops::i32_load(vm, 0, l101, 4u32)?;
                                    'blk_41: {
                                        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l35, l83, host)?;
                                        } else {
                                            l110 = ops::i64_add(l36, 1i64);
                                            'blk_42: {
                                                'blk_43: loop {
                                                    vm.deduct_1(host)?;
                                                    if ops::i32_eqz(ops::i64_lt_u(l110, l33)) != 0 {
                                                        break 'blk_42;
                                                    }
                                                    l111 = l0;
                                                    l112 = l110;
                                                    s_i32_1 = ops::i32_load(vm, 0, l111, 4u32)?;
                                                    'blk_44: {
                                                        if ops::i64_lt_u(l112, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                            l113 = 1i32;
                                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 8usize, l111, l112, host)?;
                                                            l114 = s_i32_0;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 8i32, host)?;
                                                            l115 = s_i32_0;
                                                            ops::i32_store8(vm, 0, l115, 0u32, l113)?;
                                                            ops::i32_store(vm, 0, l115, 4u32, l114)?;
                                                            s_i32_0 = l115;
                                                        } else {
                                                            l116 = 0i32;
                                                            l117 = 0i32;
                                                            l118 = 0i32;
                                                            l119 = 0i32;
                                                            l120 = 0i32;
                                                            l121 = 0i32;
                                                            l122 = 0i32;
                                                            l123 = 0i64;
                                                            l124 = 0i64;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                                                            l125 = s_i32_0;
                                                            ops::i64_store(vm, 0, l125, 0u32, l123)?;
                                                            ops::i64_store(vm, 0, l125, 8u32, l124)?;
                                                            l126 = l125;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                                                            l127 = s_i32_0;
                                                            ops::i32_store(vm, 0, l127, 0u32, ops::i32_add(l127, 16i32))?;
                                                            ops::i32_store(vm, 0, l127, 4u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l127, 8u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l127, 12u32, 1i32)?;
                                                            l128 = l127;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                                                            l129 = s_i32_0;
                                                            ops::i32_store(vm, 0, l129, 0u32, ops::i32_add(l129, 16i32))?;
                                                            ops::i32_store(vm, 0, l129, 4u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l129, 8u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l129, 12u32, 1i32)?;
                                                            l130 = l129;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                                                            l131 = s_i32_0;
                                                            ops::i32_store(vm, 0, l131, 0u32, ops::i32_add(l131, 16i32))?;
                                                            ops::i32_store(vm, 0, l131, 4u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l131, 8u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l131, 12u32, 1i32)?;
                                                            l132 = l131;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                                                            l133 = s_i32_0;
                                                            ops::i32_store(vm, 0, l133, 0u32, ops::i32_add(l133, 16i32))?;
                                                            ops::i32_store(vm, 0, l133, 4u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l133, 8u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l133, 12u32, 1i32)?;
                                                            l134 = l133;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                                                            l135 = s_i32_0;
                                                            ops::i32_store(vm, 0, l135, 0u32, ops::i32_add(l135, 16i32))?;
                                                            ops::i32_store(vm, 0, l135, 4u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l135, 8u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l135, 12u32, 1i32)?;
                                                            l136 = l135;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                                                            l137 = s_i32_0;
                                                            ops::i32_store(vm, 0, l137, 0u32, ops::i32_add(l137, 16i32))?;
                                                            ops::i32_store(vm, 0, l137, 4u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l137, 8u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l137, 12u32, 1i32)?;
                                                            l138 = l137;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                                                            l139 = s_i32_0;
                                                            ops::i32_store(vm, 0, l139, 0u32, ops::i32_add(l139, 16i32))?;
                                                            ops::i32_store(vm, 0, l139, 4u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l139, 8u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l139, 12u32, 1i32)?;
                                                            l140 = l139;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 16i32, host)?;
                                                            l141 = s_i32_0;
                                                            ops::i32_store(vm, 0, l141, 0u32, ops::i32_add(l141, 16i32))?;
                                                            ops::i32_store(vm, 0, l141, 4u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l141, 8u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l141, 12u32, 1i32)?;
                                                            l142 = l141;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 44i32, host)?;
                                                            l143 = s_i32_0;
                                                            ops::i32_store8(vm, 0, l143, 0u32, l117)?;
                                                            ops::i32_store8(vm, 0, l143, 1u32, l118)?;
                                                            ops::i32_store8(vm, 0, l143, 2u32, l119)?;
                                                            ops::i32_store8(vm, 0, l143, 3u32, l120)?;
                                                            ops::i32_store8(vm, 0, l143, 4u32, l121)?;
                                                            ops::i32_store8(vm, 0, l143, 5u32, l122)?;
                                                            ops::i32_store(vm, 0, l143, 8u32, l126)?;
                                                            ops::i32_store(vm, 0, l143, 12u32, l128)?;
                                                            ops::i32_store(vm, 0, l143, 16u32, l130)?;
                                                            ops::i32_store(vm, 0, l143, 20u32, l132)?;
                                                            ops::i32_store(vm, 0, l143, 24u32, l134)?;
                                                            ops::i32_store(vm, 0, l143, 28u32, l136)?;
                                                            ops::i32_store(vm, 0, l143, 32u32, l138)?;
                                                            ops::i32_store(vm, 0, l143, 36u32, l140)?;
                                                            ops::i32_store(vm, 0, l143, 40u32, l142)?;
                                                            l144 = l143;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 8i32, host)?;
                                                            l145 = s_i32_0;
                                                            ops::i32_store8(vm, 0, l145, 0u32, l116)?;
                                                            ops::i32_store(vm, 0, l145, 4u32, l144)?;
                                                            s_i32_0 = l145;
                                                        }
                                                    }
                                                    vm.deduct_1(host)?;
                                                    l146 = s_i32_0;
                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l146, 0u32)?;
                                                    'blk_45: {
                                                        if s_i32_0 != 0 {
                                                            s_i32_0 = ops::i32_load(vm, 0, l146, 4u32)?;
                                                            l147 = s_i32_0;
                                                            s_i32_0 = ops::i32_load8_u(vm, 0, l147, 4u32)?;
                                                            'blk_46: {
                                                                if s_i32_0 != 0 {
                                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l147, 0u32)?;
                                                                    'blk_47: {
                                                                        if s_i32_0 != 0 {
                                                                            s_i32_0 = ops::i32_load(vm, 0, l147, 12u32)?;
                                                                            s_i32_1 = ops::i32_load(vm, 0, l83, 12u32)?;
                                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, s_i32_0, s_i32_1, host)?;
                                                                        } else {
                                                                            s_i32_0 = 0i32;
                                                                        }
                                                                    }
                                                                } else {
                                                                    s_i32_0 = 0i32;
                                                                }
                                                            }
                                                            'blk_48: {
                                                                if s_i32_0 != 0 {
                                                                    l148 = l110;
                                                                    l149 = 1i32;
                                                                    s_i32_1 = ops::i32_load(vm, 0, l34, 4u32)?;
                                                                    'blk_49: {
                                                                        if ops::i64_lt_u(l148, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                                            dispatch.call_p_i32_i64_i32_ret_void(vm, c_map, 12usize, l34, l148, l149, host)?;
                                                                            l150 = 1i32;
                                                                            l151 = 0i32;
                                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 4i32, host)?;
                                                                            l152 = s_i32_0;
                                                                            ops::i32_store8(vm, 0, l152, 0u32, l150)?;
                                                                            ops::i32_store8(vm, 0, l152, 1u32, l151)?;
                                                                            s_i32_0 = l152;
                                                                        } else {
                                                                            l153 = 0i32;
                                                                            l154 = 2i32;
                                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, 4i32, host)?;
                                                                            l155 = s_i32_0;
                                                                            ops::i32_store8(vm, 0, l155, 0u32, l153)?;
                                                                            ops::i32_store8(vm, 0, l155, 1u32, l154)?;
                                                                            s_i32_0 = l155;
                                                                        }
                                                                    }
                                                                    l156 = s_i32_0;
                                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l156, 0u32)?;
                                                                    'blk_50: {
                                                                        if s_i32_0 != 0 {
                                                                        } else {
                                                                            s_i32_0 = ops::i32_load8_u(vm, 0, l156, 1u32)?;
                                                                            l157 = s_i32_0;
                                                                        }
                                                                    }
                                                                    s_i32_1 = ops::i32_load(vm, 0, l147, 36u32)?;
                                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 13usize, l101, s_i32_1, host)?;
                                                                } else {
                                                                }
                                                            }
                                                        } else {
                                                        }
                                                    }
                                                    l110 = ops::i64_add(l110, 1i64);
                                                    continue 'blk_43;
                                                    break 'blk_43;
                                                }
                                            }
                                            s_i32_0 = ops::i32_load(vm, 0, l100, 4u32)?;
                                            'blk_51: {
                                                if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                                                    s_i32_1 = ops::i32_load(vm, 0, l83, 12u32)?;
                                                    s_i32_2 = ops::i32_load(vm, 0, l83, 16u32)?;
                                                    s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l100, host)?;
                                                    s_i32_1 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 14usize, s_i32_1, s_i32_2, 0i32, s_i32_4, host)?;
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l35, s_i32_1, host)?;
                                                } else {
                                                }
                                            }
                                            s_i32_1 = ops::i32_load(vm, 0, l83, 12u32)?;
                                            s_i32_2 = ops::i32_load(vm, 0, l83, 16u32)?;
                                            s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l101, host)?;
                                            s_i32_1 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 14usize, s_i32_1, s_i32_2, 1i32, s_i32_4, host)?;
                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l35, s_i32_1, host)?;
                                        }
                                    }
                                }
                            }
                        }
                    }
                } else {
                }
            }
            l36 = ops::i64_add(l36, 1i64);
            continue 'blk_25;
            break 'blk_25;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l35, host)?;
    l158 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l158);
    }

    #[inline(never)]
    pub fn f_672c77423a30(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i64 = 0i64;
    let mut l4: i64 = 0i64;
    let mut l5: i32 = 0i32;
    let mut l6: i64 = 0i64;
    let mut l7: i64 = 0i64;
    let mut l8: i32 = 0i32;
    let mut l9: i64 = 0i64;
    let mut l10: i64 = 0i64;
    let mut l11: i32 = 0i32;
    let mut l12: i64 = 0i64;
    let mut l13: i64 = 0i64;
    let mut l14: i32 = 0i32;
    let mut l15: i64 = 0i64;
    let mut l16: i64 = 0i64;
    let mut l17: i32 = 0i32;
    let mut l18: i64 = 0i64;
    let mut l19: i64 = 0i64;
    let mut l20: i32 = 0i32;
    let mut l21: i64 = 0i64;
    let mut l22: i64 = 0i64;
    let mut l23: i32 = 0i32;
    let mut l24: i32 = 0i32;
    let mut l25: i64 = 0i64;
    let mut l26: i64 = 0i64;
    let mut l27: i32 = 0i32;
    let mut l28: i64 = 0i64;
    let mut l29: i64 = 0i64;
    let mut l30: i32 = 0i32;
    let mut l31: i64 = 0i64;
    let mut l32: i64 = 0i64;
    let mut l33: i32 = 0i32;
    let mut l34: i32 = 0i32;
    let mut l35: i64 = 0i64;
    let mut l36: i64 = 0i64;
    let mut l37: i32 = 0i32;
    let mut l38: i64 = 0i64;
    let mut l39: i64 = 0i64;
    let mut l40: i32 = 0i32;
    let mut l41: i64 = 0i64;
    let mut l42: i64 = 0i64;
    let mut l43: i32 = 0i32;
    let mut l44: i32 = 0i32;
    let mut l45: i64 = 0i64;
    let mut l46: i64 = 0i64;
    let mut l47: i32 = 0i32;
    let mut l48: i64 = 0i64;
    let mut l49: i64 = 0i64;
    let mut l50: i32 = 0i32;
    let mut l51: i64 = 0i64;
    let mut l52: i64 = 0i64;
    let mut l53: i32 = 0i32;
    let mut l54: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, 28i64, host)?;
    l2 = s_i32_0;
    l3 = 1116333i64;
    l4 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l5 = s_i32_1;
    ops::i64_store(vm, 0, l5, 0u32, l3)?;
    ops::i64_store(vm, 0, l5, 8u32, l4)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l2, l5, host)?;
    l6 = 1114428i64;
    l7 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l8 = s_i32_1;
    ops::i64_store(vm, 0, l8, 0u32, l6)?;
    ops::i64_store(vm, 0, l8, 8u32, l7)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l2, l8, host)?;
    l9 = 1116315i64;
    l10 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l11 = s_i32_1;
    ops::i64_store(vm, 0, l11, 0u32, l9)?;
    ops::i64_store(vm, 0, l11, 8u32, l10)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l2, l11, host)?;
    l12 = 1114630i64;
    l13 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l14 = s_i32_1;
    ops::i64_store(vm, 0, l14, 0u32, l12)?;
    ops::i64_store(vm, 0, l14, 8u32, l13)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l2, l14, host)?;
    l15 = 1114428i64;
    l16 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l17 = s_i32_1;
    ops::i64_store(vm, 0, l17, 0u32, l15)?;
    ops::i64_store(vm, 0, l17, 8u32, l16)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l2, l17, host)?;
    l18 = 1116688i64;
    l19 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l20 = s_i32_1;
    ops::i64_store(vm, 0, l20, 0u32, l18)?;
    ops::i64_store(vm, 0, l20, 8u32, l19)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l2, l20, host)?;
    l21 = 2228427i64;
    l22 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l23 = s_i32_1;
    ops::i64_store(vm, 0, l23, 0u32, l21)?;
    ops::i64_store(vm, 0, l23, 8u32, l22)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l2, l23, host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
    l24 = s_i32_1;
    ops::i32_store(vm, 0, l24, 0u32, ops::i32_add(l24, 16i32))?;
    ops::i32_store(vm, 0, l24, 4u32, 4i32)?;
    ops::i32_store(vm, 0, l24, 8u32, 4i32)?;
    ops::i32_store(vm, 0, l24, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l24, 16u32, 115i32)?;
    ops::i32_store8(vm, 0, l24, 17u32, 116i32)?;
    ops::i32_store8(vm, 0, l24, 18u32, 101i32)?;
    ops::i32_store8(vm, 0, l24, 19u32, 112i32)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l24, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l2, s_i32_1, host)?;
    l25 = 1116317i64;
    l26 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l27 = s_i32_1;
    ops::i64_store(vm, 0, l27, 0u32, l25)?;
    ops::i64_store(vm, 0, l27, 8u32, l26)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l2, l27, host)?;
    l28 = 1116688i64;
    l29 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l30 = s_i32_1;
    ops::i64_store(vm, 0, l30, 0u32, l28)?;
    ops::i64_store(vm, 0, l30, 8u32, l29)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l2, l30, host)?;
    l31 = 2228427i64;
    l32 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l33 = s_i32_1;
    ops::i64_store(vm, 0, l33, 0u32, l31)?;
    ops::i64_store(vm, 0, l33, 8u32, l32)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l2, l33, host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 21i32, host)?;
    l34 = s_i32_1;
    ops::i32_store(vm, 0, l34, 0u32, ops::i32_add(l34, 16i32))?;
    ops::i32_store(vm, 0, l34, 4u32, 5i32)?;
    ops::i32_store(vm, 0, l34, 8u32, 5i32)?;
    ops::i32_store(vm, 0, l34, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l34, 16u32, 105i32)?;
    ops::i32_store8(vm, 0, l34, 17u32, 110i32)?;
    ops::i32_store8(vm, 0, l34, 18u32, 112i32)?;
    ops::i32_store8(vm, 0, l34, 19u32, 117i32)?;
    ops::i32_store8(vm, 0, l34, 20u32, 116i32)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l34, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l2, s_i32_1, host)?;
    l35 = 1116323i64;
    l36 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l37 = s_i32_1;
    ops::i64_store(vm, 0, l37, 0u32, l35)?;
    ops::i64_store(vm, 0, l37, 8u32, l36)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l2, l37, host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l0, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l2, s_i32_1, host)?;
    vm.deduct_1(host)?;
    l38 = 1116314i64;
    l39 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l40 = s_i32_1;
    ops::i64_store(vm, 0, l40, 0u32, l38)?;
    ops::i64_store(vm, 0, l40, 8u32, l39)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l2, l40, host)?;
    l41 = 1114428i64;
    l42 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l43 = s_i32_1;
    ops::i64_store(vm, 0, l43, 0u32, l41)?;
    ops::i64_store(vm, 0, l43, 8u32, l42)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l2, l43, host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 21i32, host)?;
    l44 = s_i32_1;
    ops::i32_store(vm, 0, l44, 0u32, ops::i32_add(l44, 16i32))?;
    ops::i32_store(vm, 0, l44, 4u32, 5i32)?;
    ops::i32_store(vm, 0, l44, 8u32, 5i32)?;
    ops::i32_store(vm, 0, l44, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l44, 16u32, 105i32)?;
    ops::i32_store8(vm, 0, l44, 17u32, 110i32)?;
    ops::i32_store8(vm, 0, l44, 18u32, 112i32)?;
    ops::i32_store8(vm, 0, l44, 19u32, 117i32)?;
    ops::i32_store8(vm, 0, l44, 20u32, 116i32)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l44, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l2, s_i32_1, host)?;
    l45 = 1116324i64;
    l46 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l47 = s_i32_1;
    ops::i64_store(vm, 0, l47, 0u32, l45)?;
    ops::i64_store(vm, 0, l47, 8u32, l46)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l2, l47, host)?;
    l48 = 1116316i64;
    l49 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l50 = s_i32_1;
    ops::i64_store(vm, 0, l50, 0u32, l48)?;
    ops::i64_store(vm, 0, l50, 8u32, l49)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l2, l50, host)?;
    l51 = 1116334i64;
    l52 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l53 = s_i32_1;
    ops::i64_store(vm, 0, l53, 0u32, l51)?;
    ops::i64_store(vm, 0, l53, 8u32, l52)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l2, l53, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l2, host)?;
    l54 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l54);
    }

    #[inline(never)]
    pub fn f_43b2d76d2f87(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i64 = 0i64;
    let mut l4: i64 = 0i64;
    let mut l5: i32 = 0i32;
    let mut l6: i64 = 0i64;
    let mut l7: i64 = 0i64;
    let mut l8: i32 = 0i32;
    let mut l9: i64 = 0i64;
    let mut l10: i64 = 0i64;
    let mut l11: i32 = 0i32;
    let mut l12: i32 = 0i32;
    let mut l13: i32 = 0i32;
    let mut l14: i32 = 0i32;
    let mut l15: i32 = 0i32;
    let mut l16: i32 = 0i32;
    let mut l17: i32 = 0i32;
    let mut l18: i64 = 0i64;
    let mut l19: i64 = 0i64;
    let mut l20: i32 = 0i32;
    let mut l21: i32 = 0i32;
    let mut l22: i64 = 0i64;
    let mut l23: i64 = 0i64;
    let mut l24: i32 = 0i32;
    let mut l25: i64 = 0i64;
    let mut l26: i64 = 0i64;
    let mut l27: i32 = 0i32;
    let mut l28: i32 = 0i32;
    let mut l29: i64 = 0i64;
    let mut l30: i64 = 0i64;
    let mut l31: i32 = 0i32;
    let mut l32: i64 = 0i64;
    let mut l33: i64 = 0i64;
    let mut l34: i32 = 0i32;
    let mut l35: i64 = 0i64;
    let mut l36: i64 = 0i64;
    let mut l37: i32 = 0i32;
    let mut l38: i64 = 0i64;
    let mut l39: i64 = 0i64;
    let mut l40: i32 = 0i32;
    let mut l41: i64 = 0i64;
    let mut l42: i64 = 0i64;
    let mut l43: i32 = 0i32;
    let mut l44: i64 = 0i64;
    let mut l45: i64 = 0i64;
    let mut l46: i32 = 0i32;
    let mut l47: i64 = 0i64;
    let mut l48: i64 = 0i64;
    let mut l49: i32 = 0i32;
    let mut l50: i32 = 0i32;
    let mut l51: i64 = 0i64;
    let mut l52: i64 = 0i64;
    let mut l53: i32 = 0i32;
    let mut l54: i64 = 0i64;
    let mut l55: i64 = 0i64;
    let mut l56: i32 = 0i32;
    let mut l57: i64 = 0i64;
    let mut l58: i64 = 0i64;
    let mut l59: i32 = 0i32;
    let mut l60: i32 = 0i32;
    let mut l61: i64 = 0i64;
    let mut l62: i64 = 0i64;
    let mut l63: i32 = 0i32;
    let mut l64: i64 = 0i64;
    let mut l65: i64 = 0i64;
    let mut l66: i32 = 0i32;
    let mut l67: i32 = 0i32;
    let mut l68: i64 = 0i64;
    let mut l69: i64 = 0i64;
    let mut l70: i32 = 0i32;
    let mut l71: i64 = 0i64;
    let mut l72: i64 = 0i64;
    let mut l73: i32 = 0i32;
    let mut l74: i32 = 0i32;
    let mut l75: i64 = 0i64;
    let mut l76: i64 = 0i64;
    let mut l77: i32 = 0i32;
    let mut l78: i64 = 0i64;
    let mut l79: i64 = 0i64;
    let mut l80: i32 = 0i32;
    let mut l81: i32 = 0i32;
    let mut l82: i64 = 0i64;
    let mut l83: i64 = 0i64;
    let mut l84: i32 = 0i32;
    let mut l85: i32 = 0i32;
    let mut l86: i64 = 0i64;
    let mut l87: i64 = 0i64;
    let mut l88: i32 = 0i32;
    let mut l89: i32 = 0i32;
    let mut l90: i64 = 0i64;
    let mut l91: i64 = 0i64;
    let mut l92: i32 = 0i32;
    let mut l93: i64 = 0i64;
    let mut l94: i64 = 0i64;
    let mut l95: i32 = 0i32;
    let mut l96: i64 = 0i64;
    let mut l97: i64 = 0i64;
    let mut l98: i32 = 0i32;
    let mut l99: i32 = 0i32;
    let mut l100: i64 = 0i64;
    let mut l101: i64 = 0i64;
    let mut l102: i32 = 0i32;
    let mut l103: i64 = 0i64;
    let mut l104: i64 = 0i64;
    let mut l105: i32 = 0i32;
    let mut l106: i64 = 0i64;
    let mut l107: i64 = 0i64;
    let mut l108: i32 = 0i32;
    let mut l109: i32 = 0i32;
    let mut l110: i64 = 0i64;
    let mut l111: i64 = 0i64;
    let mut l112: i32 = 0i32;
    let mut l113: i32 = 0i32;
    let mut l114: i64 = 0i64;
    let mut l115: i64 = 0i64;
    let mut l116: i32 = 0i32;
    let mut l117: i64 = 0i64;
    let mut l118: i64 = 0i64;
    let mut l119: i32 = 0i32;
    let mut l120: i64 = 0i64;
    let mut l121: i64 = 0i64;
    let mut l122: i32 = 0i32;
    let mut l123: i64 = 0i64;
    let mut l124: i64 = 0i64;
    let mut l125: i32 = 0i32;
    let mut l126: i64 = 0i64;
    let mut l127: i64 = 0i64;
    let mut l128: i32 = 0i32;
    let mut l129: i64 = 0i64;
    let mut l130: i64 = 0i64;
    let mut l131: i32 = 0i32;
    let mut l132: i64 = 0i64;
    let mut l133: i64 = 0i64;
    let mut l134: i32 = 0i32;
    let mut l135: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, 96i64, host)?;
    l2 = s_i32_0;
    l3 = 1116333i64;
    l4 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l5 = s_i32_1;
    ops::i64_store(vm, 0, l5, 0u32, l3)?;
    ops::i64_store(vm, 0, l5, 8u32, l4)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l2, l5, host)?;
    l6 = 1114428i64;
    l7 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l8 = s_i32_1;
    ops::i64_store(vm, 0, l8, 0u32, l6)?;
    ops::i64_store(vm, 0, l8, 8u32, l7)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l2, l8, host)?;
    l9 = 1116307i64;
    l10 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l11 = s_i32_1;
    ops::i64_store(vm, 0, l11, 0u32, l9)?;
    ops::i64_store(vm, 0, l11, 8u32, l10)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l2, l11, host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 19i32, host)?;
    l12 = s_i32_1;
    ops::i32_store(vm, 0, l12, 0u32, ops::i32_add(l12, 16i32))?;
    ops::i32_store(vm, 0, l12, 4u32, 3i32)?;
    ops::i32_store(vm, 0, l12, 8u32, 3i32)?;
    ops::i32_store(vm, 0, l12, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l12, 16u32, 115i32)?;
    ops::i32_store8(vm, 0, l12, 17u32, 116i32)?;
    ops::i32_store8(vm, 0, l12, 18u32, 100i32)?;
    l13 = l12;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 19i32, host)?;
    l14 = s_i32_1;
    ops::i32_store(vm, 0, l14, 0u32, ops::i32_add(l14, 16i32))?;
    ops::i32_store(vm, 0, l14, 4u32, 3i32)?;
    ops::i32_store(vm, 0, l14, 8u32, 3i32)?;
    ops::i32_store(vm, 0, l14, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l14, 16u32, 100i32)?;
    ops::i32_store8(vm, 0, l14, 17u32, 99i32)?;
    ops::i32_store8(vm, 0, l14, 18u32, 115i32)?;
    l15 = l14;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 24i32, host)?;
    l16 = s_i32_1;
    ops::i32_store(vm, 0, l16, 0u32, ops::i32_add(l16, 16i32))?;
    ops::i32_store(vm, 0, l16, 4u32, 2i32)?;
    ops::i32_store(vm, 0, l16, 8u32, 2i32)?;
    ops::i32_store(vm, 0, l16, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l16, 16u32, l13)?;
    ops::i32_store(vm, 0, l16, 20u32, l15)?;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l17 = s_i32_2;
    ops::i32_store(vm, 0, l17, 0u32, ops::i32_add(l17, 16i32))?;
    ops::i32_store(vm, 0, l17, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l17, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l17, 12u32, 1i32)?;
    s_i32_1 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 4usize, l16, l17, 0i32, 0i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l2, s_i32_1, host)?;
    l18 = 1116309i64;
    l19 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l20 = s_i32_1;
    ops::i64_store(vm, 0, l20, 0u32, l18)?;
    ops::i64_store(vm, 0, l20, 8u32, l19)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l2, l20, host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 29i32, host)?;
    l21 = s_i32_1;
    ops::i32_store(vm, 0, l21, 0u32, ops::i32_add(l21, 16i32))?;
    ops::i32_store(vm, 0, l21, 4u32, 13i32)?;
    ops::i32_store(vm, 0, l21, 8u32, 13i32)?;
    ops::i32_store(vm, 0, l21, 12u32, 1i32)?;
    ops::i64_store(vm, 0, l21, 16u32, 7152953590211110244i64)?;
    ops::i32_store8(vm, 0, l21, 24u32, 115i32)?;
    ops::i32_store8(vm, 0, l21, 25u32, 68i32)?;
    ops::i32_store8(vm, 0, l21, 26u32, 99i32)?;
    ops::i32_store8(vm, 0, l21, 27u32, 116i32)?;
    ops::i32_store8(vm, 0, l21, 28u32, 102i32)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l21, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l2, s_i32_1, host)?;
    l22 = 1114428i64;
    l23 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l24 = s_i32_1;
    ops::i64_store(vm, 0, l24, 0u32, l22)?;
    ops::i64_store(vm, 0, l24, 8u32, l23)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l2, l24, host)?;
    l25 = 1116309i64;
    l26 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l27 = s_i32_1;
    ops::i64_store(vm, 0, l27, 0u32, l25)?;
    ops::i64_store(vm, 0, l27, 8u32, l26)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l2, l27, host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 29i32, host)?;
    l28 = s_i32_1;
    ops::i32_store(vm, 0, l28, 0u32, ops::i32_add(l28, 16i32))?;
    ops::i32_store(vm, 0, l28, 4u32, 13i32)?;
    vm.deduct_1(host)?;
    ops::i32_store(vm, 0, l28, 8u32, 13i32)?;
    ops::i32_store(vm, 0, l28, 12u32, 1i32)?;
    ops::i64_store(vm, 0, l28, 16u32, 7152953590211112549i64)?;
    ops::i32_store8(vm, 0, l28, 24u32, 115i32)?;
    ops::i32_store8(vm, 0, l28, 25u32, 68i32)?;
    ops::i32_store8(vm, 0, l28, 26u32, 99i32)?;
    ops::i32_store8(vm, 0, l28, 27u32, 116i32)?;
    ops::i32_store8(vm, 0, l28, 28u32, 102i32)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l28, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l2, s_i32_1, host)?;
    l29 = 1114428i64;
    l30 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l31 = s_i32_1;
    ops::i64_store(vm, 0, l31, 0u32, l29)?;
    ops::i64_store(vm, 0, l31, 8u32, l30)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l2, l31, host)?;
    l32 = 1116308i64;
    l33 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l34 = s_i32_1;
    ops::i64_store(vm, 0, l34, 0u32, l32)?;
    ops::i64_store(vm, 0, l34, 8u32, l33)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l2, l34, host)?;
    l35 = 1116315i64;
    l36 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l37 = s_i32_1;
    ops::i64_store(vm, 0, l37, 0u32, l35)?;
    ops::i64_store(vm, 0, l37, 8u32, l36)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l2, l37, host)?;
    l38 = 1114630i64;
    l39 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l40 = s_i32_1;
    ops::i64_store(vm, 0, l40, 0u32, l38)?;
    ops::i64_store(vm, 0, l40, 8u32, l39)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l2, l40, host)?;
    l41 = 1114428i64;
    l42 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l43 = s_i32_1;
    ops::i64_store(vm, 0, l43, 0u32, l41)?;
    ops::i64_store(vm, 0, l43, 8u32, l42)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l2, l43, host)?;
    l44 = 1116688i64;
    l45 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l46 = s_i32_1;
    ops::i64_store(vm, 0, l46, 0u32, l44)?;
    ops::i64_store(vm, 0, l46, 8u32, l45)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l2, l46, host)?;
    l47 = 2228427i64;
    l48 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l49 = s_i32_1;
    ops::i64_store(vm, 0, l49, 0u32, l47)?;
    ops::i64_store(vm, 0, l49, 8u32, l48)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l2, l49, host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
    l50 = s_i32_1;
    ops::i32_store(vm, 0, l50, 0u32, ops::i32_add(l50, 16i32))?;
    ops::i32_store(vm, 0, l50, 4u32, 4i32)?;
    ops::i32_store(vm, 0, l50, 8u32, 4i32)?;
    ops::i32_store(vm, 0, l50, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l50, 16u32, 115i32)?;
    ops::i32_store8(vm, 0, l50, 17u32, 116i32)?;
    ops::i32_store8(vm, 0, l50, 18u32, 101i32)?;
    ops::i32_store8(vm, 0, l50, 19u32, 112i32)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l50, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l2, s_i32_1, host)?;
    l51 = 1116317i64;
    l52 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l53 = s_i32_1;
    ops::i64_store(vm, 0, l53, 0u32, l51)?;
    ops::i64_store(vm, 0, l53, 8u32, l52)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l2, l53, host)?;
    l54 = 1116688i64;
    l55 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l56 = s_i32_1;
    ops::i64_store(vm, 0, l56, 0u32, l54)?;
    ops::i64_store(vm, 0, l56, 8u32, l55)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l2, l56, host)?;
    l57 = 2228427i64;
    l58 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l59 = s_i32_1;
    ops::i64_store(vm, 0, l59, 0u32, l57)?;
    ops::i64_store(vm, 0, l59, 8u32, l58)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l2, l59, host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 21i32, host)?;
    l60 = s_i32_1;
    ops::i32_store(vm, 0, l60, 0u32, ops::i32_add(l60, 16i32))?;
    ops::i32_store(vm, 0, l60, 4u32, 5i32)?;
    ops::i32_store(vm, 0, l60, 8u32, 5i32)?;
    ops::i32_store(vm, 0, l60, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l60, 16u32, 105i32)?;
    ops::i32_store8(vm, 0, l60, 17u32, 110i32)?;
    ops::i32_store8(vm, 0, l60, 18u32, 112i32)?;
    ops::i32_store8(vm, 0, l60, 19u32, 117i32)?;
    ops::i32_store8(vm, 0, l60, 20u32, 116i32)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l60, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l2, s_i32_1, host)?;
    vm.deduct_1(host)?;
    l61 = 1116568i64;
    l62 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l63 = s_i32_1;
    ops::i64_store(vm, 0, l63, 0u32, l61)?;
    ops::i64_store(vm, 0, l63, 8u32, l62)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l2, l63, host)?;
    l64 = 1116323i64;
    l65 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l66 = s_i32_1;
    ops::i64_store(vm, 0, l66, 0u32, l64)?;
    ops::i64_store(vm, 0, l66, 8u32, l65)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l2, l66, host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 29i32, host)?;
    l67 = s_i32_1;
    ops::i32_store(vm, 0, l67, 0u32, ops::i32_add(l67, 16i32))?;
    ops::i32_store(vm, 0, l67, 4u32, 13i32)?;
    ops::i32_store(vm, 0, l67, 8u32, 13i32)?;
    ops::i32_store(vm, 0, l67, 12u32, 1i32)?;
    ops::i64_store(vm, 0, l67, 16u32, 7152953590211110244i64)?;
    ops::i32_store8(vm, 0, l67, 24u32, 115i32)?;
    ops::i32_store8(vm, 0, l67, 25u32, 68i32)?;
    ops::i32_store8(vm, 0, l67, 26u32, 99i32)?;
    ops::i32_store8(vm, 0, l67, 27u32, 116i32)?;
    ops::i32_store8(vm, 0, l67, 28u32, 102i32)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l67, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l2, s_i32_1, host)?;
    l68 = 1116314i64;
    l69 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l70 = s_i32_1;
    ops::i64_store(vm, 0, l70, 0u32, l68)?;
    ops::i64_store(vm, 0, l70, 8u32, l69)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l2, l70, host)?;
    l71 = 1114428i64;
    l72 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l73 = s_i32_1;
    ops::i64_store(vm, 0, l73, 0u32, l71)?;
    ops::i64_store(vm, 0, l73, 8u32, l72)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l2, l73, host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 21i32, host)?;
    l74 = s_i32_1;
    ops::i32_store(vm, 0, l74, 0u32, ops::i32_add(l74, 16i32))?;
    ops::i32_store(vm, 0, l74, 4u32, 5i32)?;
    ops::i32_store(vm, 0, l74, 8u32, 5i32)?;
    ops::i32_store(vm, 0, l74, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l74, 16u32, 105i32)?;
    ops::i32_store8(vm, 0, l74, 17u32, 110i32)?;
    ops::i32_store8(vm, 0, l74, 18u32, 112i32)?;
    ops::i32_store8(vm, 0, l74, 19u32, 117i32)?;
    ops::i32_store8(vm, 0, l74, 20u32, 116i32)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l74, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l2, s_i32_1, host)?;
    l75 = 1116324i64;
    l76 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l77 = s_i32_1;
    ops::i64_store(vm, 0, l77, 0u32, l75)?;
    ops::i64_store(vm, 0, l77, 8u32, l76)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l2, l77, host)?;
    l78 = 1116570i64;
    l79 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l80 = s_i32_1;
    ops::i64_store(vm, 0, l80, 0u32, l78)?;
    ops::i64_store(vm, 0, l80, 8u32, l79)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l2, l80, host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 18i32, host)?;
    l81 = s_i32_1;
    ops::i32_store(vm, 0, l81, 0u32, ops::i32_add(l81, 16i32))?;
    ops::i32_store(vm, 0, l81, 4u32, 2i32)?;
    ops::i32_store(vm, 0, l81, 8u32, 2i32)?;
    ops::i32_store(vm, 0, l81, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l81, 16u32, 111i32)?;
    ops::i32_store8(vm, 0, l81, 17u32, 107i32)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l81, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l2, s_i32_1, host)?;
    l82 = 1114376i64;
    l83 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l84 = s_i32_1;
    ops::i64_store(vm, 0, l84, 0u32, l82)?;
    ops::i64_store(vm, 0, l84, 8u32, l83)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l2, l84, host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 17i32, host)?;
    l85 = s_i32_1;
    ops::i32_store(vm, 0, l85, 0u32, ops::i32_add(l85, 16i32))?;
    ops::i32_store(vm, 0, l85, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l85, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l85, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l85, 16u32, 100i32)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l85, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l2, s_i32_1, host)?;
    l86 = 1116323i64;
    l87 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l88 = s_i32_1;
    ops::i64_store(vm, 0, l88, 0u32, l86)?;
    ops::i64_store(vm, 0, l88, 8u32, l87)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l2, l88, host)?;
    vm.deduct_1(host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 29i32, host)?;
    l89 = s_i32_1;
    ops::i32_store(vm, 0, l89, 0u32, ops::i32_add(l89, 16i32))?;
    ops::i32_store(vm, 0, l89, 4u32, 13i32)?;
    ops::i32_store(vm, 0, l89, 8u32, 13i32)?;
    ops::i32_store(vm, 0, l89, 12u32, 1i32)?;
    ops::i64_store(vm, 0, l89, 16u32, 7152953590211112549i64)?;
    ops::i32_store8(vm, 0, l89, 24u32, 115i32)?;
    ops::i32_store8(vm, 0, l89, 25u32, 68i32)?;
    ops::i32_store8(vm, 0, l89, 26u32, 99i32)?;
    ops::i32_store8(vm, 0, l89, 27u32, 116i32)?;
    ops::i32_store8(vm, 0, l89, 28u32, 102i32)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l89, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l2, s_i32_1, host)?;
    l90 = 1116323i64;
    l91 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l92 = s_i32_1;
    ops::i64_store(vm, 0, l92, 0u32, l90)?;
    ops::i64_store(vm, 0, l92, 8u32, l91)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l2, l92, host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l0, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l2, s_i32_1, host)?;
    l93 = 1116314i64;
    l94 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l95 = s_i32_1;
    ops::i64_store(vm, 0, l95, 0u32, l93)?;
    ops::i64_store(vm, 0, l95, 8u32, l94)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l2, l95, host)?;
    l96 = 1114428i64;
    l97 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l98 = s_i32_1;
    ops::i64_store(vm, 0, l98, 0u32, l96)?;
    ops::i64_store(vm, 0, l98, 8u32, l97)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l2, l98, host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 17i32, host)?;
    l99 = s_i32_1;
    ops::i32_store(vm, 0, l99, 0u32, ops::i32_add(l99, 16i32))?;
    ops::i32_store(vm, 0, l99, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l99, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l99, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l99, 16u32, 100i32)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l99, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l2, s_i32_1, host)?;
    l100 = 1116324i64;
    l101 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l102 = s_i32_1;
    ops::i64_store(vm, 0, l102, 0u32, l100)?;
    ops::i64_store(vm, 0, l102, 8u32, l101)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l2, l102, host)?;
    l103 = 1116324i64;
    l104 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l105 = s_i32_1;
    ops::i64_store(vm, 0, l105, 0u32, l103)?;
    ops::i64_store(vm, 0, l105, 8u32, l104)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l2, l105, host)?;
    l106 = 1116570i64;
    l107 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l108 = s_i32_1;
    ops::i64_store(vm, 0, l108, 0u32, l106)?;
    ops::i64_store(vm, 0, l108, 8u32, l107)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l2, l108, host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 19i32, host)?;
    l109 = s_i32_1;
    ops::i32_store(vm, 0, l109, 0u32, ops::i32_add(l109, 16i32))?;
    ops::i32_store(vm, 0, l109, 4u32, 3i32)?;
    ops::i32_store(vm, 0, l109, 8u32, 3i32)?;
    ops::i32_store(vm, 0, l109, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l109, 16u32, 101i32)?;
    ops::i32_store8(vm, 0, l109, 17u32, 114i32)?;
    ops::i32_store8(vm, 0, l109, 18u32, 114i32)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l109, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l2, s_i32_1, host)?;
    l110 = 1116788i64;
    l111 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l112 = s_i32_1;
    ops::i64_store(vm, 0, l112, 0u32, l110)?;
    ops::i64_store(vm, 0, l112, 8u32, l111)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l2, l112, host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 18i32, host)?;
    l113 = s_i32_1;
    ops::i32_store(vm, 0, l113, 0u32, ops::i32_add(l113, 16i32))?;
    ops::i32_store(vm, 0, l113, 4u32, 2i32)?;
    ops::i32_store(vm, 0, l113, 8u32, 2i32)?;
    ops::i32_store(vm, 0, l113, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l113, 16u32, 95i32)?;
    ops::i32_store8(vm, 0, l113, 17u32, 101i32)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l113, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l2, s_i32_1, host)?;
    l114 = 1116690i64;
    l115 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l116 = s_i32_1;
    ops::i64_store(vm, 0, l116, 0u32, l114)?;
    ops::i64_store(vm, 0, l116, 8u32, l115)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l2, l116, host)?;
    l117 = 2228427i64;
    l118 = 0i64;
    vm.deduct_1(host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l119 = s_i32_1;
    ops::i64_store(vm, 0, l119, 0u32, l117)?;
    ops::i64_store(vm, 0, l119, 8u32, l118)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l2, l119, host)?;
    l120 = 1116691i64;
    l121 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l122 = s_i32_1;
    ops::i64_store(vm, 0, l122, 0u32, l120)?;
    ops::i64_store(vm, 0, l122, 8u32, l121)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l2, l122, host)?;
    l123 = 1114428i64;
    l124 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l125 = s_i32_1;
    ops::i64_store(vm, 0, l125, 0u32, l123)?;
    ops::i64_store(vm, 0, l125, 8u32, l124)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l2, l125, host)?;
    l126 = 1116569i64;
    l127 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l128 = s_i32_1;
    ops::i64_store(vm, 0, l128, 0u32, l126)?;
    ops::i64_store(vm, 0, l128, 8u32, l127)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l2, l128, host)?;
    l129 = 1116316i64;
    l130 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l131 = s_i32_1;
    ops::i64_store(vm, 0, l131, 0u32, l129)?;
    ops::i64_store(vm, 0, l131, 8u32, l130)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l2, l131, host)?;
    l132 = 1116334i64;
    l133 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l134 = s_i32_1;
    ops::i64_store(vm, 0, l134, 0u32, l132)?;
    ops::i64_store(vm, 0, l134, 8u32, l133)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l2, l134, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l2, host)?;
    l135 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l135);
    }

    #[inline(never)]
    pub fn f_495206023c8b(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l22: i64 = 0i64;
    let mut l23: i64 = 0i64;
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
    let mut l41: i32 = 0i32;
    let mut l42: i32 = 0i32;
    let mut l43: i32 = 0i32;
    let mut l44: i32 = 0i32;
    let mut l45: i32 = 0i32;
    let mut l46: i32 = 0i32;
    let mut l47: i32 = 0i32;
    let mut l48: i32 = 0i32;
    let mut l49: i64 = 0i64;
    let mut l50: i64 = 0i64;
    let mut l51: i32 = 0i32;
    let mut l52: i64 = 0i64;
    let mut l53: i64 = 0i64;
    let mut l54: i32 = 0i32;
    let mut l55: i64 = 0i64;
    let mut l56: i64 = 0i64;
    let mut l57: i32 = 0i32;
    let mut l58: i64 = 0i64;
    let mut l59: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_4: i32 = 0i32;
    let mut s_i32_6: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 19i32, host)?;
    l2 = s_i32_1;
    ops::i32_store(vm, 0, l2, 0u32, ops::i32_add(l2, 16i32))?;
    ops::i32_store(vm, 0, l2, 4u32, 3i32)?;
    ops::i32_store(vm, 0, l2, 8u32, 3i32)?;
    ops::i32_store(vm, 0, l2, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l2, 16u32, 115i32)?;
    ops::i32_store8(vm, 0, l2, 17u32, 116i32)?;
    ops::i32_store8(vm, 0, l2, 18u32, 100i32)?;
    l3 = l2;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 19i32, host)?;
    l4 = s_i32_1;
    ops::i32_store(vm, 0, l4, 0u32, ops::i32_add(l4, 16i32))?;
    ops::i32_store(vm, 0, l4, 4u32, 3i32)?;
    ops::i32_store(vm, 0, l4, 8u32, 3i32)?;
    ops::i32_store(vm, 0, l4, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l4, 16u32, 100i32)?;
    ops::i32_store8(vm, 0, l4, 17u32, 99i32)?;
    ops::i32_store8(vm, 0, l4, 18u32, 115i32)?;
    l5 = l4;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 24i32, host)?;
    l6 = s_i32_1;
    ops::i32_store(vm, 0, l6, 0u32, ops::i32_add(l6, 16i32))?;
    ops::i32_store(vm, 0, l6, 4u32, 2i32)?;
    ops::i32_store(vm, 0, l6, 8u32, 2i32)?;
    ops::i32_store(vm, 0, l6, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l6, 16u32, l3)?;
    ops::i32_store(vm, 0, l6, 20u32, l5)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l0, l6, host)?;
    l7 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l7, 0u32)?;
    l8 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l7, 4u32)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l9 = l8;
            l10 = 0i32;
            l11 = 0i32;
            s_i32_0 = ops::i32_load(vm, 0, l7, 12u32)?;
            l12 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
            l13 = s_i32_0;
            ops::i32_store(vm, 0, l13, 0u32, l9)?;
            ops::i32_store8(vm, 0, l13, 4u32, l10)?;
            ops::i32_store8(vm, 0, l13, 5u32, l11)?;
            ops::i32_store(vm, 0, l13, 8u32, l12)?;
            l14 = l13;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l14);
        } else {
        }
    }
    l15 = 0i32;
    l16 = 0i32;
    s_i32_0 = ops::i32_load(vm, 0, l7, 8u32)?;
    l17 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l17, 0u32)?;
    l18 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l17, 4u32)?;
    l19 = s_i32_0;
    l20 = 0i32;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l20, l19) != 0 {
                break 'blk_2;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l18, ops::i32_mul(l20, 4i32)), 0u32)?;
            l21 = s_i32_0;
            'blk_4: {
                l22 = 1114758i64;
                l23 = 0i64;
                s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                l24 = s_i32_2;
                ops::i64_store(vm, 0, l24, 0u32, l22)?;
                ops::i64_store(vm, 0, l24, 8u32, l23)?;
                l25 = 1114112i64;
                l26 = 0i64;
                s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                l27 = s_i32_4;
                ops::i64_store(vm, 0, l27, 0u32, l25)?;
                ops::i64_store(vm, 0, l27, 8u32, l26)?;
                s_i32_6 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l21, host)?;
                s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 4usize, l8, 1i32, l24, 0i32, l27, 1i32, s_i32_6, host)?;
                l28 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l28, 0u32)?;
                l8 = s_i32_0;
                s_i32_0 = ops::i32_load8_u(vm, 0, l28, 4u32)?;
                'blk_5: {
                    if ops::i32_eqz(s_i32_0) != 0 {
                        l29 = l8;
                        l30 = 0i32;
                        l31 = 0i32;
                        s_i32_0 = ops::i32_load(vm, 0, l28, 12u32)?;
                        l32 = s_i32_0;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                        l33 = s_i32_0;
                        ops::i32_store(vm, 0, l33, 0u32, l29)?;
                        ops::i32_store8(vm, 0, l33, 4u32, l30)?;
                        ops::i32_store8(vm, 0, l33, 5u32, l31)?;
                        ops::i32_store(vm, 0, l33, 8u32, l32)?;
                        l34 = l33;
                        vm.set_mapped_i32(g_map, 0usize, l1)?;
                        return Ok(l34);
                    } else {
                    }
                }
                s_i32_0 = ops::i32_load(vm, 0, l28, 8u32)?;
                l35 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l35, 0u32)?;
                l36 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l35, 4u32)?;
                l37 = s_i32_0;
                l38 = 0i32;
                'blk_6: {
                    'blk_7: loop {
                        vm.deduct_1(host)?;
                        if ops::i32_ge_u(l38, l37) != 0 {
                            break 'blk_6;
                        }
                        s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l36, ops::i32_mul(l38, 4i32)), 0u32)?;
                        l39 = s_i32_0;
                        'blk_8: {
                            s_i32_0 = ops::i32_load(vm, 0, l39, 8u32)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_0, host)?;
                            l40 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l40, host)?;
                            'blk_9: {
                                if ops::i32_eqz(s_i32_0) != 0 {
                                    break 'blk_8;
                                } else {
                                }
                            }
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l8, l40, host)?;
                            l41 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l41, 0u32)?;
                            l8 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l41, 4u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, s_i32_0, 2i32, host)?;
                            'blk_10: {
                                if s_i32_0 != 0 {
                                    l42 = l8;
                                    l43 = 0i32;
                                    l44 = 0i32;
                                    s_i32_0 = ops::i32_load(vm, 0, l41, 8u32)?;
                                    l45 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                                    l46 = s_i32_0;
                                    ops::i32_store(vm, 0, l46, 0u32, l42)?;
                                    ops::i32_store8(vm, 0, l46, 4u32, l43)?;
                                    ops::i32_store8(vm, 0, l46, 5u32, l44)?;
                                    ops::i32_store(vm, 0, l46, 8u32, l45)?;
                                    l47 = l46;
                                    vm.set_mapped_i32(g_map, 0usize, l1)?;
                                    return Ok(l47);
                                } else {
                                }
                            }
                            s_i32_0 = ops::i32_load8_u(vm, 0, l41, 4u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, s_i32_0, 1i32, host)?;
                            'blk_11: {
                                if s_i32_0 != 0 {
                                    break 'blk_8;
                                } else {
                                }
                            }
                            s_i32_0 = ops::i32_load(vm, 0, l41, 8u32)?;
                            l48 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l48, 4u32)?;
                            'blk_12: {
                                if ops::i64_ne(ops::i64_extend_i32_u(s_i32_0), 3i64) != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    l49 = 1114112i64;
                                    l50 = 0i64;
                                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                    l51 = s_i32_2;
                                    ops::i64_store(vm, 0, l51, 0u32, l49)?;
                                    ops::i64_store(vm, 0, l51, 8u32, l50)?;
                                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 10usize, l48, 0i64, l51, host)?;
                                    l52 = 1114696i64;
                                    l53 = 0i64;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                    l54 = s_i32_1;
                                    ops::i64_store(vm, 0, l54, 0u32, l52)?;
                                    ops::i64_store(vm, 0, l54, 8u32, l53)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, s_i32_0, l54, host)?;
                                    'blk_13: {
                                        if ops::i32_eqz(s_i32_0) != 0 {
                                            s_i32_0 = 1i32;
                                        } else {
                                            l55 = 1114112i64;
                                            l56 = 0i64;
                                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                            l57 = s_i32_2;
                                            ops::i64_store(vm, 0, l57, 0u32, l55)?;
                                            ops::i64_store(vm, 0, l57, 8u32, l56)?;
                                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 10usize, l48, 2i64, l57, host)?;
                                            l58 = 1114686i64;
                                            l59 = 0i64;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                            l60 = s_i32_1;
                                            ops::i64_store(vm, 0, l60, 0u32, l58)?;
                                            ops::i64_store(vm, 0, l60, 8u32, l59)?;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, s_i32_0, l60, host)?;
                                            s_i32_0 = ops::i32_eqz(s_i32_0);
                                        }
                                    }
                                }
                            }
                            'blk_14: {
                                if s_i32_0 != 0 {
                                    break 'blk_8;
                                } else {
                                }
                            }
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, l8, l40, host)?;
                            l61 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l61, 0u32)?;
                            l8 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l61, 4u32)?;
                            'blk_15: {
                                if ops::i32_eqz(s_i32_0) != 0 {
                                    l62 = l8;
                                    l63 = 0i32;
                                    l64 = 0i32;
                                    s_i32_0 = ops::i32_load(vm, 0, l61, 12u32)?;
                                    l65 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                                    l66 = s_i32_0;
                                    ops::i32_store(vm, 0, l66, 0u32, l62)?;
                                    ops::i32_store8(vm, 0, l66, 4u32, l63)?;
                                    ops::i32_store8(vm, 0, l66, 5u32, l64)?;
                                    ops::i32_store(vm, 0, l66, 8u32, l65)?;
                                    l67 = l66;
                                    vm.set_mapped_i32(g_map, 0usize, l1)?;
                                    return Ok(l67);
                                } else {
                                }
                            }
                            s_i32_0 = ops::i32_load(vm, 0, l61, 8u32)?;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 29i32, host)?;
                            l68 = s_i32_1;
                            ops::i32_store(vm, 0, l68, 0u32, ops::i32_add(l68, 16i32))?;
                            ops::i32_store(vm, 0, l68, 4u32, 13i32)?;
                            ops::i32_store(vm, 0, l68, 8u32, 13i32)?;
                            ops::i32_store(vm, 0, l68, 12u32, 1i32)?;
                            ops::i64_store(vm, 0, l68, 16u32, 7152953590211110244i64)?;
                            ops::i32_store8(vm, 0, l68, 24u32, 115i32)?;
                            ops::i32_store8(vm, 0, l68, 25u32, 68i32)?;
                            ops::i32_store8(vm, 0, l68, 26u32, 99i32)?;
                            ops::i32_store8(vm, 0, l68, 27u32, 116i32)?;
                            ops::i32_store8(vm, 0, l68, 28u32, 102i32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, s_i32_0, l68, host)?;
                            'blk_16: {
                                if s_i32_0 != 0 {
                                    l15 = 1i32;
                                } else {
                                    s_i32_0 = ops::i32_load(vm, 0, l61, 8u32)?;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 29i32, host)?;
                                    l69 = s_i32_1;
                                    ops::i32_store(vm, 0, l69, 0u32, ops::i32_add(l69, 16i32))?;
                                    ops::i32_store(vm, 0, l69, 4u32, 13i32)?;
                                    ops::i32_store(vm, 0, l69, 8u32, 13i32)?;
                                    ops::i32_store(vm, 0, l69, 12u32, 1i32)?;
                                    ops::i64_store(vm, 0, l69, 16u32, 7152953590211112549i64)?;
                                    ops::i32_store8(vm, 0, l69, 24u32, 115i32)?;
                                    ops::i32_store8(vm, 0, l69, 25u32, 68i32)?;
                                    vm.deduct_1(host)?;
                                    ops::i32_store8(vm, 0, l69, 26u32, 99i32)?;
                                    ops::i32_store8(vm, 0, l69, 27u32, 116i32)?;
                                    ops::i32_store8(vm, 0, l69, 28u32, 102i32)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, s_i32_0, l69, host)?;
                                    'blk_17: {
                                        if s_i32_0 != 0 {
                                            l16 = 1i32;
                                        } else {
                                        }
                                    }
                                }
                            }
                            'blk_18: {
                                if l15 != 0 {
                                    s_i32_0 = l16;
                                } else {
                                    s_i32_0 = 0i32;
                                }
                            }
                            'blk_19: {
                                if s_i32_0 != 0 {
                                    l70 = l8;
                                    l71 = 1i32;
                                    l72 = 1i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                    l73 = s_i32_0;
                                    ops::i32_store(vm, 0, l73, 0u32, ops::i32_add(l73, 16i32))?;
                                    ops::i32_store(vm, 0, l73, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l73, 8u32, 0i32)?;
                                    vm.deduct_1(host)?;
                                    ops::i32_store(vm, 0, l73, 12u32, 1i32)?;
                                    l74 = l73;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                                    l75 = s_i32_0;
                                    ops::i32_store(vm, 0, l75, 0u32, l70)?;
                                    ops::i32_store8(vm, 0, l75, 4u32, l71)?;
                                    ops::i32_store8(vm, 0, l75, 5u32, l72)?;
                                    ops::i32_store(vm, 0, l75, 8u32, l74)?;
                                    l76 = l75;
                                    vm.set_mapped_i32(g_map, 0usize, l1)?;
                                    return Ok(l76);
                                } else {
                                }
                            }
                        }
                        l38 = ops::i32_add(l38, 1i32);
                        continue 'blk_7;
                        break 'blk_7;
                    }
                }
            }
            l20 = ops::i32_add(l20, 1i32);
            continue 'blk_3;
            break 'blk_3;
        }
    }
    l77 = l8;
    l78 = 1i32;
    'blk_20: {
        if l15 != 0 {
            s_i32_0 = l16;
        } else {
            s_i32_0 = 0i32;
        }
    }
    l79 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l80 = s_i32_0;
    ops::i32_store(vm, 0, l80, 0u32, ops::i32_add(l80, 16i32))?;
    ops::i32_store(vm, 0, l80, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l80, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l80, 12u32, 1i32)?;
    l81 = l80;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
    l82 = s_i32_0;
    ops::i32_store(vm, 0, l82, 0u32, l77)?;
    ops::i32_store8(vm, 0, l82, 4u32, l78)?;
    ops::i32_store8(vm, 0, l82, 5u32, l79)?;
    ops::i32_store(vm, 0, l82, 8u32, l81)?;
    l83 = l82;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l83);
    }

    #[inline(never)]
    pub fn f_be40be40de36(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i64 = 0i64;
    let mut l4: i32 = 0i32;
    let mut l5: i64 = 0i64;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i64 = 0i64;
    let mut l9: i64 = 0i64;
    let mut l10: i32 = 0i32;
    let mut l11: i32 = 0i32;
    let mut l12: i32 = 0i32;
    let mut l13: i64 = 0i64;
    let mut l14: i32 = 0i32;
    let mut l15: i32 = 0i32;
    let mut l16: i32 = 0i32;
    let mut l17: i32 = 0i32;
    let mut l18: i32 = 0i32;
    let mut l19: i64 = 0i64;
    let mut l20: i32 = 0i32;
    let mut l21: i32 = 0i32;
    let mut l22: i64 = 0i64;
    let mut l23: i32 = 0i32;
    let mut l24: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, l1, host)?;
    l3 = s_i64_0;
    s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
    'blk_1: {
        if ops::i64_ge_u(l3, ops::i64_extend_i32_u(s_i32_1)) != 0 {
            l4 = 0i32;
            l5 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l6 = s_i32_0;
            ops::i32_store8(vm, 0, l6, 0u32, l4)?;
            ops::i64_store(vm, 0, l6, 8u32, l5)?;
            l7 = l6;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l7);
        } else {
        }
    }
    l8 = 1114112i64;
    l9 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l10 = s_i32_2;
    ops::i64_store(vm, 0, l10, 0u32, l8)?;
    ops::i64_store(vm, 0, l10, 8u32, l9)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 3usize, l0, l3, l10, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
    'blk_2: {
        if ops::i32_eq(s_i32_0, 270i32) != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l0, l3, host)?;
            l11 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l11, 0u32)?;
            l12 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l11, 8u32)?;
            l13 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l14 = s_i32_0;
            ops::i32_store8(vm, 0, l14, 0u32, l12)?;
            ops::i64_store(vm, 0, l14, 8u32, l13)?;
            l15 = l14;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l15);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l0, l3, host)?;
    l16 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l16, 0u32)?;
    'blk_3: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l16, 4u32)?;
            l17 = s_i32_0;
            l18 = 1i32;
            s_i64_0 = ops::i64_load(vm, 0, l17, 8u32)?;
            l19 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l20 = s_i32_0;
            ops::i32_store8(vm, 0, l20, 0u32, l18)?;
            ops::i64_store(vm, 0, l20, 8u32, l19)?;
            s_i32_0 = l20;
        } else {
            l21 = 0i32;
            l22 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l23 = s_i32_0;
            ops::i32_store8(vm, 0, l23, 0u32, l21)?;
            ops::i64_store(vm, 0, l23, 8u32, l22)?;
            s_i32_0 = l23;
        }
    }
    l24 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l24);
    }

    #[inline(never)]
    pub fn f_1b5a4b3ee4dd(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = p2;
    let mut l3: i32 = 0i32;
    let mut l4: i64 = 0i64;
    let mut l5: i64 = 0i64;
    let mut l6: i32 = 0i32;
    let mut l7: i64 = 0i64;
    let mut l8: i64 = 0i64;
    let mut l9: i32 = 0i32;
    let mut l10: i64 = 0i64;
    let mut l11: i64 = 0i64;
    let mut l12: i32 = 0i32;
    let mut l13: i64 = 0i64;
    let mut l14: i64 = 0i64;
    let mut l15: i32 = 0i32;
    let mut l16: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l3 = s_i32_0;
    'blk_1: {
        if ops::i64_eq(ops::i64_sub(l2, l1), 2i64) != 0 {
            l4 = 1114112i64;
            l5 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l6 = s_i32_2;
            ops::i64_store(vm, 0, l6, 0u32, l4)?;
            ops::i64_store(vm, 0, l6, 8u32, l5)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l1, l6, host)?;
            l7 = 1116688i64;
            l8 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l9 = s_i32_1;
            ops::i64_store(vm, 0, l9, 0u32, l7)?;
            ops::i64_store(vm, 0, l9, 8u32, l8)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, l9, host)?;
            'blk_2: {
                if s_i32_0 != 0 {
                    l10 = 1114112i64;
                    l11 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l12 = s_i32_2;
                    ops::i64_store(vm, 0, l12, 0u32, l10)?;
                    ops::i64_store(vm, 0, l12, 8u32, l11)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, ops::i64_add(l1, 1i64), l12, host)?;
                    l13 = 2228427i64;
                    l14 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l15 = s_i32_1;
                    ops::i64_store(vm, 0, l15, 0u32, l13)?;
                    ops::i64_store(vm, 0, l15, 8u32, l14)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, l15, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
        } else {
            s_i32_0 = 0i32;
        }
    }
    l16 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l3)?;
    return Ok(l16);
    }

    #[inline(never)]
    pub fn f_302a560dd24e(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = p2;
    let mut l3: i32 = 0i32;
    let mut l4: i64 = 0i64;
    let mut l5: i64 = 0i64;
    let mut l6: i32 = 0i32;
    let mut l7: i64 = 0i64;
    let mut l8: i64 = 0i64;
    let mut l9: i32 = 0i32;
    let mut l10: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l3 = s_i32_0;
    'blk_1: {
        if ops::i64_eq(ops::i64_sub(l2, l1), 1i64) != 0 {
            l4 = 1114112i64;
            l5 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l6 = s_i32_2;
            ops::i64_store(vm, 0, l6, 0u32, l4)?;
            ops::i64_store(vm, 0, l6, 8u32, l5)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l1, l6, host)?;
            l7 = 1114376i64;
            l8 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l9 = s_i32_1;
            ops::i64_store(vm, 0, l9, 0u32, l7)?;
            ops::i64_store(vm, 0, l9, 8u32, l8)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, l9, host)?;
        } else {
            s_i32_0 = 0i32;
        }
    }
    l10 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l3)?;
    return Ok(l10);
    }

    #[inline(never)]
    pub fn f_7a87af57aff2(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l19: i64 = 0i64;
    let mut l20: i64 = 0i64;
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
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    l3 = l0;
    s_i32_2 = ops::i32_load(vm, 0, l1, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 1usize, l1, 0i64, ops::i64_extend_i32_u(s_i32_2), host)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l4, 4u32)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l5 = l3;
            l6 = 1i32;
            l7 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l8 = s_i32_0;
            ops::i32_store(vm, 0, l8, 0u32, ops::i32_add(l8, 16i32))?;
            ops::i32_store(vm, 0, l8, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l8, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l8, 12u32, 1i32)?;
            l9 = l8;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l10 = s_i32_0;
            ops::i32_store(vm, 0, l10, 0u32, l5)?;
            ops::i32_store8(vm, 0, l10, 4u32, l6)?;
            ops::i32_store8(vm, 0, l10, 5u32, l7)?;
            ops::i32_store(vm, 0, l10, 8u32, l9)?;
            l11 = l10;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l11);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 3usize, host)?;
    l12 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 4usize, 16i64, host)?;
    l13 = s_i32_0;
    s_i32_2 = ops::i32_load(vm, 0, l1, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 5usize, l1, 0i64, ops::i64_extend_i32_u(s_i32_2), host)?;
    l14 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l14, 0u32)?;
    l15 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l14, 4u32)?;
    l16 = s_i32_0;
    l17 = 0i32;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l17, l16) != 0 {
                break 'blk_2;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l15, ops::i32_mul(l17, 4i32)), 0u32)?;
            l18 = s_i32_0;
            'blk_4: {
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l12, l18, host)?;
                'blk_5: {
                    if ops::i32_eqz(s_i32_0) != 0 {
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l12, l18, host)?;
                        l12 = s_i32_0;
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l13, l18, host)?;
                    } else {
                    }
                }
            }
            l17 = ops::i32_add(l17, 1i32);
            continue 'blk_3;
            break 'blk_3;
        }
    }
    l19 = 0i64;
    'blk_6: {
        'blk_7: loop {
            vm.deduct_1(host)?;
            s_i32_1 = ops::i32_load(vm, 0, l13, 4u32)?;
            if ops::i32_eqz(ops::i64_lt_u(l19, ops::i64_extend_i32_u(s_i32_1))) != 0 {
                break 'blk_6;
            }
            l20 = l19;
            s_i32_1 = ops::i32_load(vm, 0, l13, 4u32)?;
            'blk_8: {
                if ops::i64_lt_u(l20, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    l21 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l13, l20, host)?;
                    l22 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                    l23 = s_i32_0;
                    ops::i32_store8(vm, 0, l23, 0u32, l21)?;
                    ops::i32_store(vm, 0, l23, 4u32, l22)?;
                    s_i32_0 = l23;
                } else {
                    l24 = 0i32;
                    l25 = 0i64;
                    l26 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l27 = s_i32_0;
                    ops::i64_store(vm, 0, l27, 0u32, l25)?;
                    ops::i64_store(vm, 0, l27, 8u32, l26)?;
                    l28 = l27;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                    l29 = s_i32_0;
                    ops::i32_store8(vm, 0, l29, 0u32, l24)?;
                    ops::i32_store(vm, 0, l29, 4u32, l28)?;
                    s_i32_0 = l29;
                }
            }
            l30 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l30, 0u32)?;
            'blk_9: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l30, 4u32)?;
                    l31 = s_i32_0;
                    s_i32_0 = l31;
                } else {
                    break 'blk_6;
                }
            }
            l32 = s_i32_0;
            l19 = ops::i64_add(l19, 1i64);
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l32, host)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 11usize, l3, s_i32_1, 1i32, host)?;
            l33 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l33, 0u32)?;
            l3 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l33, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, s_i32_0, 2i32, host)?;
            'blk_10: {
                if s_i32_0 != 0 {
                    l34 = l3;
                    l35 = 0i32;
                    l36 = 0i32;
                    s_i32_0 = ops::i32_load(vm, 0, l33, 8u32)?;
                    l37 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                    l38 = s_i32_0;
                    ops::i32_store(vm, 0, l38, 0u32, l34)?;
                    ops::i32_store8(vm, 0, l38, 4u32, l35)?;
                    ops::i32_store8(vm, 0, l38, 5u32, l36)?;
                    ops::i32_store(vm, 0, l38, 8u32, l37)?;
                    l39 = l38;
                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                    return Ok(l39);
                } else {
                }
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, l33, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, s_i32_0, 1i32, host)?;
            'blk_11: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l33, 8u32)?;
                    l40 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, l40, host)?;
                    l41 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l41, 4u32)?;
                    'blk_12: {
                        if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                            l42 = 1114112i64;
                            l43 = 0i64;
                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l44 = s_i32_2;
                            ops::i64_store(vm, 0, l44, 0u32, l42)?;
                            ops::i64_store(vm, 0, l44, 8u32, l43)?;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 14usize, l41, 0i64, l44, host)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, s_i32_0, host)?;
                            s_i32_0 = ops::i32_eq(s_i32_0, 2221i32);
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    'blk_13: {
                        if s_i32_0 != 0 {
                            l45 = l3;
                            l46 = 1i32;
                            l47 = 1i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l48 = s_i32_0;
                            ops::i32_store(vm, 0, l48, 0u32, ops::i32_add(l48, 16i32))?;
                            ops::i32_store(vm, 0, l48, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l48, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l48, 12u32, 1i32)?;
                            l49 = l48;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                            l50 = s_i32_0;
                            ops::i32_store(vm, 0, l50, 0u32, l45)?;
                            ops::i32_store8(vm, 0, l50, 4u32, l46)?;
                            ops::i32_store8(vm, 0, l50, 5u32, l47)?;
                            ops::i32_store(vm, 0, l50, 8u32, l49)?;
                            l51 = l50;
                            vm.set_mapped_i32(g_map, 0usize, l2)?;
                            return Ok(l51);
                        } else {
                        }
                    }
                    s_i32_2 = ops::i32_load(vm, 0, l40, 4u32)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 1usize, l40, 0i64, ops::i64_extend_i32_u(s_i32_2), host)?;
                    l52 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l52, 4u32)?;
                    'blk_14: {
                        if s_i32_0 != 0 {
                            l53 = l3;
                            l54 = 1i32;
                            l55 = 1i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l56 = s_i32_0;
                            ops::i32_store(vm, 0, l56, 0u32, ops::i32_add(l56, 16i32))?;
                            ops::i32_store(vm, 0, l56, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l56, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l56, 12u32, 1i32)?;
                            l57 = l56;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                            l58 = s_i32_0;
                            ops::i32_store(vm, 0, l58, 0u32, l53)?;
                            ops::i32_store8(vm, 0, l58, 4u32, l54)?;
                            ops::i32_store8(vm, 0, l58, 5u32, l55)?;
                            ops::i32_store(vm, 0, l58, 8u32, l57)?;
                            l59 = l58;
                            vm.set_mapped_i32(g_map, 0usize, l2)?;
                            return Ok(l59);
                        } else {
                        }
                    }
                    s_i32_2 = ops::i32_load(vm, 0, l40, 4u32)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 5usize, l40, 0i64, ops::i64_extend_i32_u(s_i32_2), host)?;
                    l60 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l60, 0u32)?;
                    l61 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l60, 4u32)?;
                    l62 = s_i32_0;
                    l63 = 0i32;
                    'blk_15: {
                        'blk_16: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_ge_u(l63, l62) != 0 {
                                break 'blk_15;
                            }
                            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l61, ops::i32_mul(l63, 4i32)), 0u32)?;
                            l64 = s_i32_0;
                            'blk_17: {
                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l12, l64, host)?;
                                'blk_18: {
                                    if ops::i32_eqz(s_i32_0) != 0 {
                                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l12, l64, host)?;
                                        l12 = s_i32_0;
                                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l13, l64, host)?;
                                    } else {
                                    }
                                }
                            }
                            l63 = ops::i32_add(l63, 1i32);
                            continue 'blk_16;
                            break 'blk_16;
                        }
                    }
                } else {
                }
            }
            continue 'blk_7;
            break 'blk_7;
        }
    }
    l65 = l3;
    l66 = 1i32;
    l67 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l68 = s_i32_0;
    ops::i32_store(vm, 0, l68, 0u32, ops::i32_add(l68, 16i32))?;
    ops::i32_store(vm, 0, l68, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l68, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l68, 12u32, 1i32)?;
    l69 = l68;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
    l70 = s_i32_0;
    ops::i32_store(vm, 0, l70, 0u32, l65)?;
    ops::i32_store8(vm, 0, l70, 4u32, l66)?;
    ops::i32_store8(vm, 0, l70, 5u32, l67)?;
    ops::i32_store(vm, 0, l70, 8u32, l69)?;
    l71 = l70;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l71);
    }

    #[inline(never)]
    pub fn f_320de2048b75(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    l3 = l0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l1, host)?;
    l4 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    'blk_1: {
        if ops::i32_ne(s_i32_0, s_i32_1) != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l1, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            s_i32_0 = ops::i32_ne(s_i32_0, s_i32_1);
        }
    }
    'blk_2: {
        if s_i32_0 != 0 {
            l5 = l3;
            l6 = 1i32;
            l7 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l8 = s_i32_0;
            ops::i32_store(vm, 0, l8, 0u32, ops::i32_add(l8, 16i32))?;
            ops::i32_store(vm, 0, l8, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l8, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l8, 12u32, 1i32)?;
            l9 = l8;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
            l10 = s_i32_0;
            ops::i32_store(vm, 0, l10, 0u32, l5)?;
            ops::i32_store8(vm, 0, l10, 4u32, l6)?;
            ops::i32_store8(vm, 0, l10, 5u32, l7)?;
            ops::i32_store(vm, 0, l10, 8u32, l9)?;
            l11 = l10;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l11);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, l3, l1, host)?;
    l12 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l12, 0u32)?;
    l3 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l12, 4u32)?;
    'blk_3: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l13 = l3;
            l14 = 0i32;
            l15 = 0i32;
            s_i32_0 = ops::i32_load(vm, 0, l12, 12u32)?;
            l16 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
            l17 = s_i32_0;
            ops::i32_store(vm, 0, l17, 0u32, l13)?;
            ops::i32_store8(vm, 0, l17, 4u32, l14)?;
            ops::i32_store8(vm, 0, l17, 5u32, l15)?;
            ops::i32_store(vm, 0, l17, 8u32, l16)?;
            l18 = l17;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l18);
        } else {
        }
    }
    s_i32_0 = ops::i32_load8_u(vm, 0, l12, 5u32)?;
    'blk_4: {
        if s_i32_0 != 0 {
            l19 = l3;
            l20 = 1i32;
            l21 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l22 = s_i32_0;
            ops::i32_store(vm, 0, l22, 0u32, ops::i32_add(l22, 16i32))?;
            ops::i32_store(vm, 0, l22, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l22, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l22, 12u32, 1i32)?;
            l23 = l22;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
            l24 = s_i32_0;
            ops::i32_store(vm, 0, l24, 0u32, l19)?;
            ops::i32_store8(vm, 0, l24, 4u32, l20)?;
            ops::i32_store8(vm, 0, l24, 5u32, l21)?;
            ops::i32_store(vm, 0, l24, 8u32, l23)?;
            l25 = l24;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l25);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l4, host)?;
    'blk_5: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l3, l4, host)?;
            l26 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l26, 0u32)?;
            l3 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l26, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, s_i32_0, 2i32, host)?;
            'blk_6: {
                if s_i32_0 != 0 {
                    l27 = l3;
                    l28 = 0i32;
                    l29 = 0i32;
                    s_i32_0 = ops::i32_load(vm, 0, l26, 8u32)?;
                    l30 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
                    l31 = s_i32_0;
                    ops::i32_store(vm, 0, l31, 0u32, l27)?;
                    ops::i32_store8(vm, 0, l31, 4u32, l28)?;
                    ops::i32_store8(vm, 0, l31, 5u32, l29)?;
                    ops::i32_store(vm, 0, l31, 8u32, l30)?;
                    l32 = l31;
                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                    return Ok(l32);
                } else {
                }
            }
            l33 = 0i32;
            s_i32_0 = ops::i32_load8_u(vm, 0, l26, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, s_i32_0, 1i32, host)?;
            'blk_7: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l26, 8u32)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_0, host)?;
                    l34 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l34, 4u32)?;
                    'blk_8: {
                        if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                            l35 = 1114112i64;
                            l36 = 0i64;
                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
                            l37 = s_i32_2;
                            ops::i64_store(vm, 0, l37, 0u32, l35)?;
                            ops::i64_store(vm, 0, l37, 8u32, l36)?;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 10usize, l34, 0i64, l37, host)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
                            s_i32_0 = ops::i32_eq(s_i32_0, 2240i32);
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    'blk_9: {
                        if s_i32_0 != 0 {
                            l33 = 1i32;
                        } else {
                        }
                    }
                } else {
                }
            }
            l38 = l3;
            l39 = 1i32;
            l40 = l33;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
            l41 = s_i32_0;
            ops::i32_store(vm, 0, l41, 0u32, ops::i32_add(l41, 16i32))?;
            ops::i32_store(vm, 0, l41, 4u32, 0i32)?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l41, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l41, 12u32, 1i32)?;
            l42 = l41;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
            l43 = s_i32_0;
            ops::i32_store(vm, 0, l43, 0u32, l38)?;
            ops::i32_store8(vm, 0, l43, 4u32, l39)?;
            ops::i32_store8(vm, 0, l43, 5u32, l40)?;
            ops::i32_store(vm, 0, l43, 8u32, l42)?;
            l44 = l43;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l44);
        } else {
        }
    }
    l45 = l3;
    l46 = 1i32;
    l47 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 16i32, host)?;
    l48 = s_i32_0;
    ops::i32_store(vm, 0, l48, 0u32, ops::i32_add(l48, 16i32))?;
    ops::i32_store(vm, 0, l48, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l48, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l48, 12u32, 1i32)?;
    l49 = l48;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, 12i32, host)?;
    l50 = s_i32_0;
    ops::i32_store(vm, 0, l50, 0u32, l45)?;
    ops::i32_store8(vm, 0, l50, 4u32, l46)?;
    ops::i32_store8(vm, 0, l50, 5u32, l47)?;
    ops::i32_store(vm, 0, l50, 8u32, l49)?;
    l51 = l50;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l51);
    }

    #[inline(never)]
    pub fn f_102ee4f69e71(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i64, p3: i64, p4: i64, p5: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = p2;
    let mut l3: i64 = p3;
    let mut l4: i64 = p4;
    let mut l5: i32 = p5;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l6 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 1usize, l0, l1, l2, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 1usize, l0, l3, l4, host)?;
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_2: {
        if s_i32_0 != 0 {
            'blk_3: {
                if l5 != 0 {
                    s_i32_0 = 2i32;
                } else {
                    s_i32_0 = 1i32;
                }
            }
            l7 = s_i32_0;
            vm.set_mapped_i32(g_map, 0usize, l6)?;
            return Ok(l7);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 2usize, l0, l1, l2, host)?;
    'blk_4: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 2usize, l0, l3, l4, host)?;
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_5: {
        if s_i32_0 != 0 {
            'blk_6: {
                if l5 != 0 {
                    s_i32_0 = 4i32;
                } else {
                    s_i32_0 = 3i32;
                }
            }
            l8 = s_i32_0;
            vm.set_mapped_i32(g_map, 0usize, l6)?;
            return Ok(l8);
        } else {
        }
    }
    l9 = 0i32;
    vm.set_mapped_i32(g_map, 0usize, l6)?;
    return Ok(l9);
    }

    #[inline(never)]
    pub fn f_2b12a4d55e90(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l19: i64 = 0i64;
    let mut l20: i64 = 0i64;
    let mut l21: i64 = 0i64;
    let mut l22: i64 = 0i64;
    let mut l23: i32 = 0i32;
    let mut l24: i64 = 0i64;
    let mut l25: i64 = 0i64;
    let mut l26: i32 = 0i32;
    let mut l27: i32 = 0i32;
    let mut l28: i32 = 0i32;
    let mut l29: i32 = 0i32;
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
    let mut l40: i32 = 0i32;
    let mut l41: i32 = 0i32;
    let mut l42: i32 = 0i32;
    let mut l43: i32 = 0i32;
    let mut l44: i64 = 0i64;
    let mut l45: i64 = 0i64;
    let mut l46: i64 = 0i64;
    let mut l47: i32 = 0i32;
    let mut l48: i32 = 0i32;
    let mut l49: i64 = 0i64;
    let mut l50: i64 = 0i64;
    let mut l51: i32 = 0i32;
    let mut l52: i64 = 0i64;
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
    let mut l76: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_5: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l3 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, l1, host)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l4, 0u32)?;
    l5 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l4, 4u32)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l6 = l5;
            l7 = 0i32;
            l8 = 0i32;
            s_i32_0 = ops::i32_load(vm, 0, l4, 8u32)?;
            l9 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l10 = s_i32_0;
            ops::i32_store(vm, 0, l10, 0u32, l6)?;
            ops::i32_store8(vm, 0, l10, 4u32, l7)?;
            ops::i32_store8(vm, 0, l10, 5u32, l8)?;
            ops::i32_store(vm, 0, l10, 8u32, l9)?;
            l11 = l10;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(l11);
        } else {
        }
    }
    s_i32_0 = ops::i32_load8_u(vm, 0, l4, 5u32)?;
    'blk_2: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l12 = l5;
            l13 = 1i32;
            l14 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l15 = s_i32_0;
            ops::i32_store(vm, 0, l15, 0u32, ops::i32_add(l15, 16i32))?;
            ops::i32_store(vm, 0, l15, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l15, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l15, 12u32, 1i32)?;
            l16 = l15;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l17 = s_i32_0;
            ops::i32_store(vm, 0, l17, 0u32, l12)?;
            ops::i32_store8(vm, 0, l17, 4u32, l13)?;
            ops::i32_store8(vm, 0, l17, 5u32, l14)?;
            ops::i32_store(vm, 0, l17, 8u32, l16)?;
            l18 = l17;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(l18);
        } else {
        }
    }
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 3usize, l2, 1i64, host)?;
    l19 = s_i64_0;
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 4usize, l2, l19, host)?;
    l20 = s_i64_0;
    s_i32_1 = ops::i32_load(vm, 0, l2, 4u32)?;
    'blk_3: {
        if ops::i64_ge_u(l20, ops::i64_extend_i32_u(s_i32_1)) != 0 {
            s_i32_0 = 1i32;
        } else {
            l21 = 1114112i64;
            l22 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l23 = s_i32_2;
            ops::i64_store(vm, 0, l23, 0u32, l21)?;
            ops::i64_store(vm, 0, l23, 8u32, l22)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 5usize, l2, l20, l23, host)?;
            l24 = 1116317i64;
            l25 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l26 = s_i32_1;
            ops::i64_store(vm, 0, l26, 0u32, l24)?;
            ops::i64_store(vm, 0, l26, 8u32, l25)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, s_i32_0, l26, host)?;
            s_i32_0 = ops::i32_eqz(s_i32_0);
        }
    }
    'blk_4: {
        if s_i32_0 != 0 {
            l27 = l5;
            l28 = 1i32;
            l29 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l30 = s_i32_0;
            ops::i32_store(vm, 0, l30, 0u32, ops::i32_add(l30, 16i32))?;
            ops::i32_store(vm, 0, l30, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l30, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l30, 12u32, 1i32)?;
            l31 = l30;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l32 = s_i32_0;
            ops::i32_store(vm, 0, l32, 0u32, l27)?;
            ops::i32_store8(vm, 0, l32, 4u32, l28)?;
            ops::i32_store8(vm, 0, l32, 5u32, l29)?;
            ops::i32_store(vm, 0, l32, 8u32, l31)?;
            l33 = l32;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(l33);
        } else {
        }
    }
    l34 = ops::i64_add(l20, 1i64);
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 3usize, l2, l34, host)?;
    l35 = s_i64_0;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l2, l35, host)?;
    l36 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l36, 0u32)?;
    'blk_5: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l37 = l5;
            l38 = 1i32;
            l39 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l40 = s_i32_0;
            ops::i32_store(vm, 0, l40, 0u32, ops::i32_add(l40, 16i32))?;
            ops::i32_store(vm, 0, l40, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l40, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l40, 12u32, 1i32)?;
            l41 = l40;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l42 = s_i32_0;
            ops::i32_store(vm, 0, l42, 0u32, l37)?;
            ops::i32_store8(vm, 0, l42, 4u32, l38)?;
            ops::i32_store8(vm, 0, l42, 5u32, l39)?;
            ops::i32_store(vm, 0, l42, 8u32, l41)?;
            l43 = l42;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(l43);
        } else {
        }
    }
    s_i64_1 = ops::i64_load(vm, 0, l36, 8u32)?;
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 4usize, l2, s_i64_1, host)?;
    l44 = s_i64_0;
    vm.deduct_1(host)?;
    s_i32_1 = ops::i32_load(vm, 0, l2, 4u32)?;
    'blk_6: {
        if ops::i64_lt_u(l44, ops::i64_extend_i32_u(s_i32_1)) != 0 {
            l45 = 1114112i64;
            l46 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l47 = s_i32_2;
            ops::i64_store(vm, 0, l47, 0u32, l45)?;
            ops::i64_store(vm, 0, l47, 8u32, l46)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 5usize, l2, l44, l47, host)?;
            l48 = s_i32_0;
            l49 = 1116317i64;
            l50 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l51 = s_i32_1;
            ops::i64_store(vm, 0, l51, 0u32, l49)?;
            ops::i64_store(vm, 0, l51, 8u32, l50)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l48, l51, host)?;
            'blk_7: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    l52 = 1114386i64;
                    l53 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l54 = s_i32_1;
                    ops::i64_store(vm, 0, l54, 0u32, l52)?;
                    ops::i64_store(vm, 0, l54, 8u32, l53)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l48, l54, host)?;
                }
            }
            'blk_8: {
                if s_i32_0 != 0 {
                    l55 = l5;
                    l56 = 1i32;
                    l57 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l58 = s_i32_0;
                    ops::i32_store(vm, 0, l58, 0u32, ops::i32_add(l58, 16i32))?;
                    ops::i32_store(vm, 0, l58, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l58, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l58, 12u32, 1i32)?;
                    l59 = l58;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                    l60 = s_i32_0;
                    ops::i32_store(vm, 0, l60, 0u32, l55)?;
                    ops::i32_store8(vm, 0, l60, 4u32, l56)?;
                    ops::i32_store8(vm, 0, l60, 5u32, l57)?;
                    ops::i32_store(vm, 0, l60, 8u32, l59)?;
                    l61 = l60;
                    vm.set_mapped_i32(g_map, 0usize, l3)?;
                    return Ok(l61);
                } else {
                }
            }
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, l5, l2, host)?;
    l62 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l62, 0u32)?;
    l5 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l62, 4u32)?;
    'blk_9: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l63 = l5;
            l64 = 0i32;
            l65 = 0i32;
            s_i32_0 = ops::i32_load(vm, 0, l62, 8u32)?;
            l66 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l67 = s_i32_0;
            ops::i32_store(vm, 0, l67, 0u32, l63)?;
            ops::i32_store8(vm, 0, l67, 4u32, l64)?;
            ops::i32_store8(vm, 0, l67, 5u32, l65)?;
            ops::i32_store(vm, 0, l67, 8u32, l66)?;
            l68 = l67;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(l68);
        } else {
        }
    }
    s_i32_5 = ops::i32_load8_u(vm, 0, l62, 5u32)?;
    s_i32_0 = dispatch.call_p_i32_i64_i64_i64_i64_i32_ret_i32(vm, c_map, 9usize, l2, 1i64, l19, l34, l35, s_i32_5, host)?;
    l69 = s_i32_0;
    l70 = l5;
    l71 = 1i32;
    l72 = l69;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l73 = s_i32_0;
    ops::i32_store(vm, 0, l73, 0u32, ops::i32_add(l73, 16i32))?;
    ops::i32_store(vm, 0, l73, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l73, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l73, 12u32, 1i32)?;
    l74 = l73;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
    l75 = s_i32_0;
    ops::i32_store(vm, 0, l75, 0u32, l70)?;
    ops::i32_store8(vm, 0, l75, 4u32, l71)?;
    ops::i32_store8(vm, 0, l75, 5u32, l72)?;
    ops::i32_store(vm, 0, l75, 8u32, l74)?;
    l76 = l75;
    vm.set_mapped_i32(g_map, 0usize, l3)?;
    return Ok(l76);
    }

    #[inline(never)]
    pub fn f_2e1bc0ea2fa2_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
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
    let mut l26: i64 = 0i64;
    let mut l27: i64 = 0i64;
    let mut l28: i32 = 0i32;
    let mut l29: i32 = 0i32;
    let mut l30: i32 = 0i32;
    let mut l31: i64 = 0i64;
    let mut l32: i64 = 0i64;
    let mut l33: i32 = 0i32;
    let mut l34: i64 = 0i64;
    let mut l35: i64 = 0i64;
    let mut l36: i32 = 0i32;
    let mut l37: i64 = 0i64;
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
    let mut l51: i64 = 0i64;
    let mut l52: i64 = 0i64;
    let mut l53: i32 = 0i32;
    let mut l54: i32 = 0i32;
    let mut l55: i64 = 0i64;
    let mut l56: i64 = 0i64;
    let mut l57: i32 = 0i32;
    let mut l58: i64 = 0i64;
    let mut l59: i64 = 0i64;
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
    let mut l71: i64 = 0i64;
    let mut l72: i64 = 0i64;
    let mut l73: i32 = 0i32;
    let mut l74: i32 = 0i32;
    let mut l75: i32 = 0i32;
    let mut l76: i32 = 0i32;
    let mut l77: i32 = 0i32;
    let mut l78: i32 = 0i32;
    let mut l79: i32 = 0i32;
    let mut l80: i32 = 0i32;
    let mut l81: i32 = 0i32;
    let mut l82: i64 = 0i64;
    let mut l83: i64 = 0i64;
    let mut l84: i64 = 0i64;
    let mut l85: i32 = 0i32;
    let mut l86: i64 = 0i64;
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
    let mut l97: i64 = 0i64;
    let mut l98: i64 = 0i64;
    let mut l99: i32 = 0i32;
    let mut l100: i64 = 0i64;
    let mut l101: i64 = 0i64;
    let mut l102: i32 = 0i32;
    let mut l103: i64 = 0i64;
    let mut l104: i64 = 0i64;
    let mut l105: i32 = 0i32;
    let mut l106: i64 = 0i64;
    let mut l107: i64 = 0i64;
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
    let mut l118: i64 = 0i64;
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
    let mut l130: i64 = 0i64;
    let mut l131: i64 = 0i64;
    let mut l132: i64 = 0i64;
    let mut l133: i32 = 0i32;
    let mut l134: i64 = 0i64;
    let mut l135: i64 = 0i64;
    let mut l136: i32 = 0i32;
    let mut l137: i64 = 0i64;
    let mut l138: i64 = 0i64;
    let mut l139: i32 = 0i32;
    let mut l140: i64 = 0i64;
    let mut l141: i64 = 0i64;
    let mut l142: i32 = 0i32;
    let mut l143: i64 = 0i64;
    let mut l144: i64 = 0i64;
    let mut l145: i32 = 0i32;
    let mut l146: i64 = 0i64;
    let mut l147: i64 = 0i64;
    let mut l148: i32 = 0i32;
    let mut l149: i32 = 0i32;
    let mut l150: i32 = 0i32;
    let mut l151: i32 = 0i32;
    let mut l152: i32 = 0i32;
    let mut l153: i32 = 0i32;
    let mut l154: i32 = 0i32;
    let mut l155: i32 = 0i32;
    let mut l156: i64 = 0i64;
    let mut l157: i64 = 0i64;
    let mut l158: i32 = 0i32;
    let mut l159: i64 = 0i64;
    let mut l160: i64 = 0i64;
    let mut l161: i32 = 0i32;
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
    let mut l175: i32 = 0i32;
    let mut l176: i32 = 0i32;
    let mut l177: i32 = 0i32;
    let mut l178: i32 = 0i32;
    let mut l179: i32 = 0i32;
    let mut l180: i64 = 0i64;
    let mut l181: i32 = 0i32;
    let mut l182: i32 = 0i32;
    let mut l183: i32 = 0i32;
    let mut l184: i32 = 0i32;
    let mut l185: i32 = 0i32;
    let mut l186: i32 = 0i32;
    let mut l187: i32 = 0i32;
    let mut l188: i32 = 0i32;
    let mut l189: i64 = 0i64;
    let mut l190: i64 = 0i64;
    let mut l191: i64 = 0i64;
    let mut l192: i32 = 0i32;
    let mut l193: i64 = 0i64;
    let mut l194: i64 = 0i64;
    let mut l195: i32 = 0i32;
    let mut l196: i32 = 0i32;
    let mut l197: i32 = 0i32;
    let mut l198: i32 = 0i32;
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
    let mut l213: i64 = 0i64;
    let mut l214: i64 = 0i64;
    let mut l215: i64 = 0i64;
    let mut l216: i32 = 0i32;
    let mut l217: i32 = 0i32;
    let mut l218: i64 = 0i64;
    let mut l219: i64 = 0i64;
    let mut l220: i32 = 0i32;
    let mut l221: i64 = 0i64;
    let mut l222: i64 = 0i64;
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
    let mut l245: i32 = 0i32;
    let mut l246: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 1usize, l0, l1, 1i32, host)?;
    l3 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l3, 0u32)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l3, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_0, 2i32, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l5 = l4;
            l6 = 0i32;
            l7 = 0i32;
            s_i32_0 = ops::i32_load(vm, 0, l3, 8u32)?;
            l8 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l9 = s_i32_0;
            ops::i32_store(vm, 0, l9, 0u32, l5)?;
            ops::i32_store8(vm, 0, l9, 4u32, l6)?;
            ops::i32_store8(vm, 0, l9, 5u32, l7)?;
            ops::i32_store(vm, 0, l9, 8u32, l8)?;
            l10 = l9;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l10));
        } else {
        }
    }
    s_i32_0 = ops::i32_load8_u(vm, 0, l3, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, 1i32, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            l11 = l4;
            l12 = 1i32;
            l13 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l14 = s_i32_0;
            ops::i32_store(vm, 0, l14, 0u32, ops::i32_add(l14, 16i32))?;
            ops::i32_store(vm, 0, l14, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l14, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l14, 12u32, 1i32)?;
            l15 = l14;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l16 = s_i32_0;
            ops::i32_store(vm, 0, l16, 0u32, l11)?;
            ops::i32_store8(vm, 0, l16, 4u32, l12)?;
            ops::i32_store8(vm, 0, l16, 5u32, l13)?;
            ops::i32_store(vm, 0, l16, 8u32, l15)?;
            l17 = l16;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l17));
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l3, 8u32)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, s_i32_0, host)?;
    l18 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l18, 4u32)?;
    'blk_3: {
        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
            l19 = l4;
            l20 = 1i32;
            l21 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l22 = s_i32_0;
            ops::i32_store(vm, 0, l22, 0u32, ops::i32_add(l22, 16i32))?;
            ops::i32_store(vm, 0, l22, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l22, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l22, 12u32, 1i32)?;
            l23 = l22;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l24 = s_i32_0;
            ops::i32_store(vm, 0, l24, 0u32, l19)?;
            ops::i32_store8(vm, 0, l24, 4u32, l20)?;
            ops::i32_store8(vm, 0, l24, 5u32, l21)?;
            ops::i32_store(vm, 0, l24, 8u32, l23)?;
            l25 = l24;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l25));
        } else {
        }
    }
    l26 = 1114112i64;
    l27 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l28 = s_i32_2;
    ops::i64_store(vm, 0, l28, 0u32, l26)?;
    ops::i64_store(vm, 0, l28, 8u32, l27)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 6usize, l18, 0i64, l28, host)?;
    l29 = s_i32_0;
    l31 = 1116352i64;
    l32 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l33 = s_i32_1;
    ops::i64_store(vm, 0, l33, 0u32, l31)?;
    ops::i64_store(vm, 0, l33, 8u32, l32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l29, l33, host)?;
    l30 = s_i32_0;
    'blk_4: {
        if ops::i32_eqz(l30) != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l29, host)?;
            l34 = 8589934592i64;
            l35 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l36 = s_i32_1;
            ops::i64_store(vm, 0, l36, 0u32, l34)?;
            ops::i64_store(vm, 0, l36, 8u32, l35)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, s_i32_0, l36, host)?;
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_5: {
        if s_i32_0 != 0 {
            l37 = 1116352i64;
            l38 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l39 = s_i32_2;
            ops::i64_store(vm, 0, l39, 0u32, l37)?;
            ops::i64_store(vm, 0, l39, 8u32, l38)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 10usize, l4, l29, l39, host)?;
            l40 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l40, 0u32)?;
            l4 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l40, 4u32)?;
            'blk_6: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l41 = l4;
                    l42 = 0i32;
                    l43 = 0i32;
                    s_i32_0 = ops::i32_load(vm, 0, l40, 8u32)?;
                    l44 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                    l45 = s_i32_0;
                    ops::i32_store(vm, 0, l45, 0u32, l41)?;
                    ops::i32_store8(vm, 0, l45, 4u32, l42)?;
                    ops::i32_store8(vm, 0, l45, 5u32, l43)?;
                    vm.deduct_1(host)?;
                    ops::i32_store(vm, 0, l45, 8u32, l44)?;
                    l46 = l45;
                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l46));
                } else {
                }
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, l40, 5u32)?;
            l30 = s_i32_0;
        } else {
        }
    }
    'blk_7: {
        if l30 != 0 {
            l47 = l4;
            l48 = l1;
            l49 = l18;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            let __t0 = l47;
            let __t1 = l48;
            let __t2 = l49;
            return dispatch.tail_step_p_i32_i32_i32_ret_i32(c_map, 11usize, __t0, __t1, __t2);
        } else {
        }
    }
    l51 = 1116333i64;
    l52 = 0i64;
    vm.deduct_1(host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l53 = s_i32_1;
    ops::i64_store(vm, 0, l53, 0u32, l51)?;
    ops::i64_store(vm, 0, l53, 8u32, l52)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l29, l53, host)?;
    l50 = s_i32_0;
    l55 = 1116304i64;
    l56 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l57 = s_i32_1;
    ops::i64_store(vm, 0, l57, 0u32, l55)?;
    ops::i64_store(vm, 0, l57, 8u32, l56)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l29, l57, host)?;
    l54 = s_i32_0;
    'blk_8: {
        if ops::i32_eqz(l50) != 0 {
            s_i32_0 = ops::i32_eqz(l54);
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_9: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l29, host)?;
            l58 = 8589934592i64;
            l59 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l60 = s_i32_1;
            ops::i64_store(vm, 0, l60, 0u32, l58)?;
            ops::i64_store(vm, 0, l60, 8u32, l59)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, s_i32_0, l60, host)?;
            'blk_10: {
                if s_i32_0 != 0 {
                    l61 = 1116333i64;
                    l62 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l63 = s_i32_2;
                    ops::i64_store(vm, 0, l63, 0u32, l61)?;
                    ops::i64_store(vm, 0, l63, 8u32, l62)?;
                    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 10usize, l4, l29, l63, host)?;
                    l64 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l64, 0u32)?;
                    l4 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l64, 4u32)?;
                    'blk_11: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l65 = l4;
                            l66 = 0i32;
                            l67 = 0i32;
                            s_i32_0 = ops::i32_load(vm, 0, l64, 8u32)?;
                            l68 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                            l69 = s_i32_0;
                            ops::i32_store(vm, 0, l69, 0u32, l65)?;
                            ops::i32_store8(vm, 0, l69, 4u32, l66)?;
                            ops::i32_store8(vm, 0, l69, 5u32, l67)?;
                            ops::i32_store(vm, 0, l69, 8u32, l68)?;
                            l70 = l69;
                            vm.set_mapped_i32(g_map, 0usize, l2)?;
                            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l70));
                        } else {
                        }
                    }
                    s_i32_0 = ops::i32_load8_u(vm, 0, l64, 5u32)?;
                    l50 = s_i32_0;
                    'blk_12: {
                        if ops::i32_eqz(l50) != 0 {
                            l71 = 1116304i64;
                            l72 = 0i64;
                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l73 = s_i32_2;
                            ops::i64_store(vm, 0, l73, 0u32, l71)?;
                            ops::i64_store(vm, 0, l73, 8u32, l72)?;
                            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 10usize, l4, l29, l73, host)?;
                            l74 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l74, 0u32)?;
                            l4 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l74, 4u32)?;
                            'blk_13: {
                                if ops::i32_eqz(s_i32_0) != 0 {
                                    l75 = l4;
                                    l76 = 0i32;
                                    l77 = 0i32;
                                    s_i32_0 = ops::i32_load(vm, 0, l74, 8u32)?;
                                    l78 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                                    l79 = s_i32_0;
                                    ops::i32_store(vm, 0, l79, 0u32, l75)?;
                                    ops::i32_store8(vm, 0, l79, 4u32, l76)?;
                                    ops::i32_store8(vm, 0, l79, 5u32, l77)?;
                                    ops::i32_store(vm, 0, l79, 8u32, l78)?;
                                    l80 = l79;
                                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l80));
                                } else {
                                }
                            }
                            s_i32_0 = ops::i32_load8_u(vm, 0, l74, 5u32)?;
                            l54 = s_i32_0;
                        } else {
                        }
                    }
                } else {
                }
            }
        } else {
        }
    }
    l81 = l18;
    'blk_14: {
        if l50 != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = l54;
        }
    }
    'blk_15: {
        if s_i32_0 != 0 {
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 12usize, l18, 1i64, host)?;
            l82 = s_i64_0;
            s_i32_1 = ops::i32_load(vm, 0, l18, 4u32)?;
            'blk_16: {
                if ops::i64_lt_u(l82, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    l83 = 1114112i64;
                    l84 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l85 = s_i32_2;
                    ops::i64_store(vm, 0, l85, 0u32, l83)?;
                    ops::i64_store(vm, 0, l85, 8u32, l84)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 6usize, l18, l82, l85, host)?;
                    l86 = 1116306i64;
                    l87 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l88 = s_i32_1;
                    ops::i64_store(vm, 0, l88, 0u32, l86)?;
                    ops::i64_store(vm, 0, l88, 8u32, l87)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, l88, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_17: {
                if s_i32_0 != 0 {
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 13usize, l18, ops::i64_add(l82, 1i64), host)?;
                    l89 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l89, 0u32)?;
                    'blk_18: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l90 = l4;
                            l91 = 1i32;
                            l92 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l93 = s_i32_0;
                            ops::i32_store(vm, 0, l93, 0u32, ops::i32_add(l93, 16i32))?;
                            ops::i32_store(vm, 0, l93, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l93, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l93, 12u32, 1i32)?;
                            l94 = l93;
                            vm.deduct_1(host)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                            l95 = s_i32_0;
                            ops::i32_store(vm, 0, l95, 0u32, l90)?;
                            ops::i32_store8(vm, 0, l95, 4u32, l91)?;
                            ops::i32_store8(vm, 0, l95, 5u32, l92)?;
                            ops::i32_store(vm, 0, l95, 8u32, l94)?;
                            l96 = l95;
                            vm.set_mapped_i32(g_map, 0usize, l2)?;
                            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l96));
                        } else {
                        }
                    }
                    s_i64_0 = ops::i64_load(vm, 0, l89, 8u32)?;
                    l82 = s_i64_0;
                } else {
                    l82 = ops::i64_add(l82, 1i64);
                }
            }
            'blk_19: {
                'blk_20: loop {
                    vm.deduct_1(host)?;
                    s_i32_1 = ops::i32_load(vm, 0, l18, 4u32)?;
                    if ops::i32_eqz(ops::i64_lt_u(l82, ops::i64_extend_i32_u(s_i32_1))) != 0 {
                        break 'blk_19;
                    }
                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 12usize, l18, l82, host)?;
                    l82 = s_i64_0;
                    s_i32_1 = ops::i32_load(vm, 0, l18, 4u32)?;
                    'blk_21: {
                        if ops::i64_ge_u(l82, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            l97 = 1114112i64;
                            l98 = 0i64;
                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l99 = s_i32_2;
                            ops::i64_store(vm, 0, l99, 0u32, l97)?;
                            ops::i64_store(vm, 0, l99, 8u32, l98)?;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 6usize, l18, l82, l99, host)?;
                            l100 = 1116307i64;
                            l101 = 0i64;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l102 = s_i32_1;
                            ops::i64_store(vm, 0, l102, 0u32, l100)?;
                            ops::i64_store(vm, 0, l102, 8u32, l101)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, l102, host)?;
                            s_i32_0 = ops::i32_eqz(s_i32_0);
                        }
                    }
                    'blk_22: {
                        if s_i32_0 != 0 {
                            break 'blk_19;
                        } else {
                        }
                    }
                    l103 = 1116307i64;
                    l104 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l105 = s_i32_2;
                    ops::i64_store(vm, 0, l105, 0u32, l103)?;
                    ops::i64_store(vm, 0, l105, 8u32, l104)?;
                    l106 = 1116308i64;
                    l107 = 0i64;
                    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l108 = s_i32_3;
                    ops::i64_store(vm, 0, l108, 0u32, l106)?;
                    ops::i64_store(vm, 0, l108, 8u32, l107)?;
                    s_i64_0 = dispatch.call_p_i32_i64_i32_i32_ret_i64(vm, c_map, 14usize, l18, l82, l105, l108, host)?;
                    l82 = s_i64_0;
                    continue 'blk_20;
                    break 'blk_20;
                }
            }
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 12usize, l18, l82, host)?;
            l82 = s_i64_0;
            s_i32_0 = ops::i32_load(vm, 0, l18, 4u32)?;
            l109 = ops::i64_sub(ops::i64_extend_i32_u(s_i32_0), 1i64);
            'blk_23: {
                if ops::i64_ge_u(l82, l109) != 0 {
                    l110 = l4;
                    l111 = 1i32;
                    l112 = 0i32;
                    vm.deduct_1(host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l113 = s_i32_0;
                    ops::i32_store(vm, 0, l113, 0u32, ops::i32_add(l113, 16i32))?;
                    ops::i32_store(vm, 0, l113, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l113, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l113, 12u32, 1i32)?;
                    l114 = l113;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                    l115 = s_i32_0;
                    ops::i32_store(vm, 0, l115, 0u32, l110)?;
                    ops::i32_store8(vm, 0, l115, 4u32, l111)?;
                    ops::i32_store8(vm, 0, l115, 5u32, l112)?;
                    ops::i32_store(vm, 0, l115, 8u32, l114)?;
                    l116 = l115;
                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l116));
                } else {
                }
            }
            l117 = l18;
            l118 = l82;
            l119 = l109;
            vm.deduct_1(host)?;
            'blk_24: {
                if ops::i64_le_u(l118, l119) != 0 {
                    s_i32_1 = ops::i32_load(vm, 0, l117, 4u32)?;
                    s_i32_0 = ops::i64_le_u(l119, ops::i64_extend_i32_u(s_i32_1));
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_25: {
                if s_i32_0 != 0 {
                    l120 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 15usize, l117, l118, l119, host)?;
                    l121 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                    l122 = s_i32_0;
                    ops::i32_store8(vm, 0, l122, 0u32, l120)?;
                    ops::i32_store(vm, 0, l122, 4u32, l121)?;
                    s_i32_0 = l122;
                } else {
                    l123 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l124 = s_i32_0;
                    ops::i32_store(vm, 0, l124, 0u32, ops::i32_add(l124, 16i32))?;
                    ops::i32_store(vm, 0, l124, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l124, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l124, 12u32, 1i32)?;
                    l125 = l124;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                    l126 = s_i32_0;
                    ops::i32_store8(vm, 0, l126, 0u32, l123)?;
                    ops::i32_store(vm, 0, l126, 4u32, l125)?;
                    s_i32_0 = l126;
                }
            }
            l127 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l127, 0u32)?;
            'blk_26: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l127, 4u32)?;
                    l128 = s_i32_0;
                    s_i32_0 = l128;
                } else {
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l129 = s_i32_0;
                    ops::i32_store(vm, 0, l129, 0u32, ops::i32_add(l129, 16i32))?;
                    ops::i32_store(vm, 0, l129, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l129, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l129, 12u32, 1i32)?;
                    s_i32_0 = l129;
                }
            }
            l81 = s_i32_0;
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l81, 4u32)?;
    l130 = ops::i64_extend_i32_u(s_i32_0);
    'blk_27: {
        if ops::i64_lt_u(l130, 6i64) != 0 {
            s_i32_0 = 1i32;
        } else {
            l131 = 1114112i64;
            l132 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l133 = s_i32_2;
            ops::i64_store(vm, 0, l133, 0u32, l131)?;
            ops::i64_store(vm, 0, l133, 8u32, l132)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 6usize, l81, 0i64, l133, host)?;
            l134 = 1116315i64;
            l135 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l136 = s_i32_1;
            ops::i64_store(vm, 0, l136, 0u32, l134)?;
            ops::i64_store(vm, 0, l136, 8u32, l135)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, l136, host)?;
            'blk_28: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    l137 = 1114112i64;
                    l138 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l139 = s_i32_2;
                    ops::i64_store(vm, 0, l139, 0u32, l137)?;
                    ops::i64_store(vm, 0, l139, 8u32, l138)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 6usize, l81, ops::i64_sub(l130, 1i64), l139, host)?;
                    l140 = 1116316i64;
                    l141 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l142 = s_i32_1;
                    ops::i64_store(vm, 0, l142, 0u32, l140)?;
                    ops::i64_store(vm, 0, l142, 8u32, l141)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, l142, host)?;
                    'blk_29: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            vm.deduct_1(host)?;
                            s_i32_0 = 1i32;
                        } else {
                            vm.deduct_1(host)?;
                            l143 = 1114112i64;
                            l144 = 0i64;
                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l145 = s_i32_2;
                            ops::i64_store(vm, 0, l145, 0u32, l143)?;
                            ops::i64_store(vm, 0, l145, 8u32, l144)?;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 6usize, l81, 1i64, l145, host)?;
                            l146 = 1114629i64;
                            l147 = 0i64;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l148 = s_i32_1;
                            ops::i64_store(vm, 0, l148, 0u32, l146)?;
                            ops::i64_store(vm, 0, l148, 8u32, l147)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, l148, host)?;
                            s_i32_0 = ops::i32_eqz(s_i32_0);
                        }
                    }
                }
            }
        }
    }
    'blk_30: {
        if s_i32_0 != 0 {
            l149 = l4;
            l150 = 1i32;
            l151 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l152 = s_i32_0;
            ops::i32_store(vm, 0, l152, 0u32, ops::i32_add(l152, 16i32))?;
            ops::i32_store(vm, 0, l152, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l152, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l152, 12u32, 1i32)?;
            l153 = l152;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l154 = s_i32_0;
            ops::i32_store(vm, 0, l154, 0u32, l149)?;
            ops::i32_store8(vm, 0, l154, 4u32, l150)?;
            vm.deduct_1(host)?;
            ops::i32_store8(vm, 0, l154, 5u32, l151)?;
            ops::i32_store(vm, 0, l154, 8u32, l153)?;
            l155 = l154;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l155));
        } else {
        }
    }
    l156 = 1114112i64;
    l157 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l158 = s_i32_2;
    ops::i64_store(vm, 0, l158, 0u32, l156)?;
    ops::i64_store(vm, 0, l158, 8u32, l157)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 6usize, l81, 2i64, l158, host)?;
    l159 = 1114428i64;
    l160 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l161 = s_i32_1;
    ops::i64_store(vm, 0, l161, 0u32, l159)?;
    ops::i64_store(vm, 0, l161, 8u32, l160)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, l161, host)?;
    l162 = ops::i32_eqz(s_i32_0);
    vm.deduct_1(host)?;
    l163 = 3i64;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 16usize, l81, 2i64, host)?;
    l164 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l164, 0u32)?;
    'blk_31: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l164, 4u32)?;
            l165 = s_i32_0;
            'blk_32: {
                if l162 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l165, 0u32)?;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l1, host)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 17usize, s_i32_0, s_i32_1, host)?;
                    s_i32_0 = ops::i32_eqz(s_i32_0);
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_33: {
                if s_i32_0 != 0 {
                    l166 = l4;
                    l167 = 1i32;
                    l168 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l169 = s_i32_0;
                    ops::i32_store(vm, 0, l169, 0u32, ops::i32_add(l169, 16i32))?;
                    ops::i32_store(vm, 0, l169, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l169, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l169, 12u32, 1i32)?;
                    l170 = l169;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                    l171 = s_i32_0;
                    ops::i32_store(vm, 0, l171, 0u32, l166)?;
                    ops::i32_store8(vm, 0, l171, 4u32, l167)?;
                    ops::i32_store8(vm, 0, l171, 5u32, l168)?;
                    ops::i32_store(vm, 0, l171, 8u32, l170)?;
                    l172 = l171;
                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l172));
                } else {
                }
            }
            s_i64_0 = ops::i64_load(vm, 0, l165, 8u32)?;
            l163 = s_i64_0;
        } else {
            l173 = l4;
            l174 = 1i32;
            l175 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l176 = s_i32_0;
            ops::i32_store(vm, 0, l176, 0u32, ops::i32_add(l176, 16i32))?;
            ops::i32_store(vm, 0, l176, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l176, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l176, 12u32, 1i32)?;
            l177 = l176;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l178 = s_i32_0;
            ops::i32_store(vm, 0, l178, 0u32, l173)?;
            ops::i32_store8(vm, 0, l178, 4u32, l174)?;
            ops::i32_store8(vm, 0, l178, 5u32, l175)?;
            ops::i32_store(vm, 0, l178, 8u32, l177)?;
            l179 = l178;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l179));
        }
    }
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 18usize, l81, l163, host)?;
    l180 = s_i64_0;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 19usize, l81, l180, host)?;
    l181 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l181, 0u32)?;
    'blk_34: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l182 = l4;
            l183 = 1i32;
            l184 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l185 = s_i32_0;
            ops::i32_store(vm, 0, l185, 0u32, ops::i32_add(l185, 16i32))?;
            ops::i32_store(vm, 0, l185, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l185, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l185, 12u32, 1i32)?;
            l186 = l185;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l187 = s_i32_0;
            ops::i32_store(vm, 0, l187, 0u32, l182)?;
            ops::i32_store8(vm, 0, l187, 4u32, l183)?;
            ops::i32_store8(vm, 0, l187, 5u32, l184)?;
            ops::i32_store(vm, 0, l187, 8u32, l186)?;
            l188 = l187;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l188));
        } else {
        }
    }
    s_i64_1 = ops::i64_load(vm, 0, l181, 8u32)?;
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 12usize, l81, s_i64_1, host)?;
    l189 = s_i64_0;
    'blk_35: {
        if ops::i64_ge_u(l189, l130) != 0 {
            s_i32_0 = 1i32;
        } else {
            l190 = 1114112i64;
            l191 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l192 = s_i32_2;
            ops::i64_store(vm, 0, l192, 0u32, l190)?;
            ops::i64_store(vm, 0, l192, 8u32, l191)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 6usize, l81, l189, l192, host)?;
            l193 = 1116317i64;
            l194 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l195 = s_i32_1;
            ops::i64_store(vm, 0, l195, 0u32, l193)?;
            ops::i64_store(vm, 0, l195, 8u32, l194)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, l195, host)?;
            s_i32_0 = ops::i32_eqz(s_i32_0);
        }
    }
    'blk_36: {
        if s_i32_0 != 0 {
            l196 = l4;
            l197 = 1i32;
            l198 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l199 = s_i32_0;
            ops::i32_store(vm, 0, l199, 0u32, ops::i32_add(l199, 16i32))?;
            ops::i32_store(vm, 0, l199, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l199, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l199, 12u32, 1i32)?;
            l200 = l199;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l201 = s_i32_0;
            ops::i32_store(vm, 0, l201, 0u32, l196)?;
            ops::i32_store8(vm, 0, l201, 4u32, l197)?;
            ops::i32_store8(vm, 0, l201, 5u32, l198)?;
            ops::i32_store(vm, 0, l201, 8u32, l200)?;
            l202 = l201;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l202));
        } else {
        }
    }
    l203 = ops::i64_add(l189, 1i64);
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 18usize, l81, l203, host)?;
    l204 = s_i64_0;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 19usize, l81, l204, host)?;
    l205 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l205, 0u32)?;
    'blk_37: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l206 = l4;
            l207 = 1i32;
            l208 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l209 = s_i32_0;
            ops::i32_store(vm, 0, l209, 0u32, ops::i32_add(l209, 16i32))?;
            ops::i32_store(vm, 0, l209, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l209, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l209, 12u32, 1i32)?;
            vm.deduct_1(host)?;
            l210 = l209;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l211 = s_i32_0;
            ops::i32_store(vm, 0, l211, 0u32, l206)?;
            ops::i32_store8(vm, 0, l211, 4u32, l207)?;
            ops::i32_store8(vm, 0, l211, 5u32, l208)?;
            ops::i32_store(vm, 0, l211, 8u32, l210)?;
            l212 = l211;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l212));
        } else {
        }
    }
    s_i64_1 = ops::i64_load(vm, 0, l205, 8u32)?;
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 12usize, l81, s_i64_1, host)?;
    l213 = s_i64_0;
    'blk_38: {
        if ops::i64_lt_u(l213, l130) != 0 {
            l214 = 1114112i64;
            l215 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l216 = s_i32_2;
            ops::i64_store(vm, 0, l216, 0u32, l214)?;
            vm.deduct_1(host)?;
            ops::i64_store(vm, 0, l216, 8u32, l215)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 6usize, l81, l213, l216, host)?;
            l217 = s_i32_0;
            l218 = 1116317i64;
            l219 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l220 = s_i32_1;
            ops::i64_store(vm, 0, l220, 0u32, l218)?;
            ops::i64_store(vm, 0, l220, 8u32, l219)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l217, l220, host)?;
            'blk_39: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    l221 = 1114386i64;
                    l222 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l223 = s_i32_1;
                    ops::i64_store(vm, 0, l223, 0u32, l221)?;
                    ops::i64_store(vm, 0, l223, 8u32, l222)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l217, l223, host)?;
                }
            }
            'blk_40: {
                if s_i32_0 != 0 {
                    l224 = l4;
                    l225 = 1i32;
                    l226 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l227 = s_i32_0;
                    ops::i32_store(vm, 0, l227, 0u32, ops::i32_add(l227, 16i32))?;
                    ops::i32_store(vm, 0, l227, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l227, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l227, 12u32, 1i32)?;
                    l228 = l227;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                    l229 = s_i32_0;
                    ops::i32_store(vm, 0, l229, 0u32, l224)?;
                    ops::i32_store8(vm, 0, l229, 4u32, l225)?;
                    ops::i32_store8(vm, 0, l229, 5u32, l226)?;
                    ops::i32_store(vm, 0, l229, 8u32, l228)?;
                    l230 = l229;
                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l230));
                } else {
                }
            }
        } else {
        }
    }
    l231 = l50;
    'blk_41: {
        if ops::i32_eqz(l231) != 0 {
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 20usize, l4, l81, host)?;
            l232 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l232, 0u32)?;
            l4 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l232, 4u32)?;
            vm.deduct_1(host)?;
            'blk_42: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l233 = l4;
                    l234 = 0i32;
                    l235 = 0i32;
                    s_i32_0 = ops::i32_load(vm, 0, l232, 8u32)?;
                    l236 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                    l237 = s_i32_0;
                    ops::i32_store(vm, 0, l237, 0u32, l233)?;
                    ops::i32_store8(vm, 0, l237, 4u32, l234)?;
                    ops::i32_store8(vm, 0, l237, 5u32, l235)?;
                    ops::i32_store(vm, 0, l237, 8u32, l236)?;
                    l238 = l237;
                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l238));
                } else {
                }
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, l232, 5u32)?;
            l231 = s_i32_0;
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_i64_i64_i64_i32_ret_i32(vm, c_map, 21usize, l81, l163, l180, l203, l204, l231, host)?;
    l239 = s_i32_0;
    vm.deduct_1(host)?;
    l240 = l4;
    l241 = 1i32;
    l242 = l239;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l243 = s_i32_0;
    ops::i32_store(vm, 0, l243, 0u32, ops::i32_add(l243, 16i32))?;
    ops::i32_store(vm, 0, l243, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l243, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l243, 12u32, 1i32)?;
    l244 = l243;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
    l245 = s_i32_0;
    ops::i32_store(vm, 0, l245, 0u32, l240)?;
    ops::i32_store8(vm, 0, l245, 4u32, l241)?;
    ops::i32_store8(vm, 0, l245, 5u32, l242)?;
    ops::i32_store(vm, 0, l245, 8u32, l244)?;
    l246 = l245;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l246));
    }

    #[inline(never)]
    pub fn f_2e1bc0ea2fa2(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_2e1bc0ea2fa2_step(vm, dispatch, g_map, c_map, p0, p1, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_ff5c78dfbcb4(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l0, host)?;
    l2 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l2, 0u32)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l3 = 0i32;
            l4 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
            l5 = s_i32_0;
            ops::i32_store8(vm, 0, l5, 0u32, l3)?;
            ops::i32_store8(vm, 0, l5, 1u32, l4)?;
            l6 = l5;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l6);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l2, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
    l7 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l7, 0u32)?;
    'blk_2: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l8 = 0i32;
            l9 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
            l10 = s_i32_0;
            ops::i32_store8(vm, 0, l10, 0u32, l8)?;
            ops::i32_store8(vm, 0, l10, 1u32, l9)?;
            l11 = l10;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l11);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l7, 4u32)?;
    l12 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l12, 0u32)?;
    l13 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l12, 4u32)?;
    l14 = s_i32_0;
    l15 = 0i32;
    'blk_3: {
        'blk_4: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l15, l14) != 0 {
                break 'blk_3;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l13, ops::i32_mul(l15, 4i32)), 0u32)?;
            l16 = s_i32_0;
            'blk_5: {
                s_i32_0 = ops::i32_load8_u(vm, 0, l16, 0u32)?;
                'blk_6: {
                    if s_i32_0 != 0 {
                        l17 = 1i32;
                        l18 = 1i32;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                        l19 = s_i32_0;
                        ops::i32_store8(vm, 0, l19, 0u32, l17)?;
                        ops::i32_store8(vm, 0, l19, 1u32, l18)?;
                        l20 = l19;
                        vm.set_mapped_i32(g_map, 0usize, l1)?;
                        return Ok(l20);
                    } else {
                    }
                }
            }
            l15 = ops::i32_add(l15, 1i32);
            continue 'blk_4;
            break 'blk_4;
        }
    }
    l21 = 1i32;
    l22 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
    l23 = s_i32_0;
    ops::i32_store8(vm, 0, l23, 0u32, l21)?;
    ops::i32_store8(vm, 0, l23, 1u32, l22)?;
    l24 = l23;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l24);
    }

    #[inline(never)]
    pub fn f_42d02082c55d(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l0, host)?;
    l3 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l3, 0u32)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l4 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l5 = s_i32_0;
            ops::i32_store(vm, 0, l5, 0u32, ops::i32_add(l5, 16i32))?;
            ops::i32_store(vm, 0, l5, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l5, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l5, 12u32, 1i32)?;
            l6 = l5;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 41i32, host)?;
            l7 = s_i32_0;
            ops::i32_store(vm, 0, l7, 0u32, ops::i32_add(l7, 16i32))?;
            ops::i32_store(vm, 0, l7, 4u32, 25i32)?;
            ops::i32_store(vm, 0, l7, 8u32, 25i32)?;
            ops::i32_store(vm, 0, l7, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l7, 16u32, 2334106421097295433i64)?;
            ops::i64_store(vm, 0, l7, 24u32, 7152877814154554981i64)?;
            ops::i64_store(vm, 0, l7, 32u32, 7018141438800053844i64)?;
            ops::i32_store8(vm, 0, l7, 40u32, 109i32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l7, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
            l8 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l9 = s_i32_0;
            ops::i32_store8(vm, 0, l9, 0u32, l4)?;
            ops::i32_store(vm, 0, l9, 4u32, l6)?;
            ops::i32_store(vm, 0, l9, 8u32, l8)?;
            l10 = l9;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l10);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 5usize, host)?;
    l11 = s_i32_0;
    s_i32_1 = ops::i32_load(vm, 0, l3, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 6usize, l11, s_i32_1, l1, host)?;
    l12 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l12, 4u32)?;
    'blk_2: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l13 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l14 = s_i32_0;
            ops::i32_store(vm, 0, l14, 0u32, ops::i32_add(l14, 16i32))?;
            ops::i32_store(vm, 0, l14, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l14, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l14, 12u32, 1i32)?;
            l15 = l14;
            s_i32_0 = ops::i32_load(vm, 0, l12, 8u32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
            l16 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l17 = s_i32_0;
            ops::i32_store8(vm, 0, l17, 0u32, l13)?;
            ops::i32_store(vm, 0, l17, 4u32, l15)?;
            ops::i32_store(vm, 0, l17, 8u32, l16)?;
            l18 = l17;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(l18);
        } else {
        }
    }
    l19 = 1i32;
    s_i32_0 = ops::i32_load(vm, 0, l12, 8u32)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
    l20 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l21 = s_i32_0;
    ops::i32_store(vm, 0, l21, 0u32, ops::i32_add(l21, 16i32))?;
    ops::i32_store(vm, 0, l21, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l21, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l21, 12u32, 1i32)?;
    l22 = l21;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
    l23 = s_i32_0;
    ops::i32_store8(vm, 0, l23, 0u32, l19)?;
    ops::i32_store(vm, 0, l23, 4u32, l20)?;
    ops::i32_store(vm, 0, l23, 8u32, l22)?;
    l24 = l23;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(l24);
    }

    #[inline(never)]
    pub fn f_cc20ba712f06(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l0, host)?;
    l2 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l2, 0u32)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l3 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l4 = s_i32_0;
            ops::i32_store(vm, 0, l4, 0u32, ops::i32_add(l4, 16i32))?;
            ops::i32_store(vm, 0, l4, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l4, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l4, 12u32, 1i32)?;
            l5 = l4;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 41i32, host)?;
            l6 = s_i32_0;
            ops::i32_store(vm, 0, l6, 0u32, ops::i32_add(l6, 16i32))?;
            ops::i32_store(vm, 0, l6, 4u32, 25i32)?;
            ops::i32_store(vm, 0, l6, 8u32, 25i32)?;
            ops::i32_store(vm, 0, l6, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l6, 16u32, 2334106421097295433i64)?;
            ops::i64_store(vm, 0, l6, 24u32, 7152877814154554981i64)?;
            ops::i64_store(vm, 0, l6, 32u32, 7018141438800053844i64)?;
            ops::i32_store8(vm, 0, l6, 40u32, 109i32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l6, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
            l7 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l8 = s_i32_0;
            ops::i32_store8(vm, 0, l8, 0u32, l3)?;
            ops::i32_store(vm, 0, l8, 4u32, l5)?;
            ops::i32_store(vm, 0, l8, 8u32, l7)?;
            l9 = l8;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l9);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 5usize, host)?;
    l10 = s_i32_0;
    s_i32_1 = ops::i32_load(vm, 0, l2, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 6usize, l10, s_i32_1, 0i32, host)?;
    l11 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l11, 4u32)?;
    'blk_2: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l12 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l13 = s_i32_0;
            ops::i32_store(vm, 0, l13, 0u32, ops::i32_add(l13, 16i32))?;
            ops::i32_store(vm, 0, l13, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l13, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l13, 12u32, 1i32)?;
            l14 = l13;
            s_i32_0 = ops::i32_load(vm, 0, l11, 8u32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
            l15 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l16 = s_i32_0;
            ops::i32_store8(vm, 0, l16, 0u32, l12)?;
            ops::i32_store(vm, 0, l16, 4u32, l14)?;
            ops::i32_store(vm, 0, l16, 8u32, l15)?;
            l17 = l16;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l17);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l11, 0u32)?;
    s_i32_1 = ops::i32_load(vm, 0, l11, 8u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, s_i32_1, host)?;
    l18 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l18, 4u32)?;
    'blk_3: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l19 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l20 = s_i32_0;
            ops::i32_store(vm, 0, l20, 0u32, ops::i32_add(l20, 16i32))?;
            ops::i32_store(vm, 0, l20, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l20, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l20, 12u32, 1i32)?;
            l21 = l20;
            s_i32_0 = ops::i32_load(vm, 0, l18, 8u32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
            l22 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l23 = s_i32_0;
            ops::i32_store8(vm, 0, l23, 0u32, l19)?;
            ops::i32_store(vm, 0, l23, 4u32, l21)?;
            ops::i32_store(vm, 0, l23, 8u32, l22)?;
            l24 = l23;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l24);
        } else {
        }
    }
    l25 = 1i32;
    s_i32_0 = ops::i32_load(vm, 0, l18, 8u32)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
    l26 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l27 = s_i32_0;
    ops::i32_store(vm, 0, l27, 0u32, ops::i32_add(l27, 16i32))?;
    ops::i32_store(vm, 0, l27, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l27, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l27, 12u32, 1i32)?;
    l28 = l27;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
    l29 = s_i32_0;
    ops::i32_store8(vm, 0, l29, 0u32, l25)?;
    ops::i32_store(vm, 0, l29, 4u32, l26)?;
    ops::i32_store(vm, 0, l29, 8u32, l28)?;
    l30 = l29;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l30);
    }

    #[inline(never)]
    pub fn f_5e1fdf1672b9(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l0, host)?;
    l2 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l2, 0u32)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l3 = 0i32;
            l4 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 35i32, host)?;
            l5 = s_i32_0;
            ops::i32_store(vm, 0, l5, 0u32, ops::i32_add(l5, 16i32))?;
            ops::i32_store(vm, 0, l5, 4u32, 19i32)?;
            ops::i32_store(vm, 0, l5, 8u32, 19i32)?;
            ops::i32_store(vm, 0, l5, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l5, 16u32, 2334106421097295433i64)?;
            ops::i64_store(vm, 0, l5, 24u32, 8247343400078304068i64)?;
            ops::i32_store8(vm, 0, l5, 32u32, 101i32)?;
            ops::i32_store8(vm, 0, l5, 33u32, 97i32)?;
            ops::i32_store8(vm, 0, l5, 34u32, 109i32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l5, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
            l6 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l7 = s_i32_0;
            ops::i32_store8(vm, 0, l7, 0u32, l3)?;
            ops::i32_store8(vm, 0, l7, 1u32, l4)?;
            ops::i32_store(vm, 0, l7, 4u32, l6)?;
            l8 = l7;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l8);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 5usize, host)?;
    l9 = s_i32_0;
    s_i32_1 = ops::i32_load(vm, 0, l2, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l9, s_i32_1, host)?;
    l10 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l10, 4u32)?;
    'blk_2: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l11 = 0i32;
            l12 = 0i32;
            s_i32_0 = ops::i32_load(vm, 0, l10, 8u32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
            l13 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l14 = s_i32_0;
            ops::i32_store8(vm, 0, l14, 0u32, l11)?;
            ops::i32_store8(vm, 0, l14, 1u32, l12)?;
            ops::i32_store(vm, 0, l14, 4u32, l13)?;
            l15 = l14;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l15);
        } else {
        }
    }
    l16 = 1i32;
    s_i32_0 = ops::i32_load8_u(vm, 0, l10, 5u32)?;
    l17 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l18 = s_i32_0;
    ops::i32_store(vm, 0, l18, 0u32, ops::i32_add(l18, 16i32))?;
    ops::i32_store(vm, 0, l18, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l18, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l18, 12u32, 1i32)?;
    l19 = l18;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
    l20 = s_i32_0;
    ops::i32_store8(vm, 0, l20, 0u32, l16)?;
    ops::i32_store8(vm, 0, l20, 1u32, l17)?;
    ops::i32_store(vm, 0, l20, 4u32, l19)?;
    l21 = l20;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l21);
    }

    #[inline(never)]
    pub fn f_ea8c01f38f2c(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut l9: i64 = 0i64;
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
    let mut l22: i32 = 0i32;
    let mut l23: i32 = 0i32;
    let mut l24: i32 = 0i32;
    let mut l25: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l1 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l0, host)?;
    l2 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l2, 0u32)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l2, 4u32)?;
            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
            s_i32_0 = ops::i64_ne(ops::i64_extend_i32_u(s_i32_0), 1i64);
        }
    }
    'blk_2: {
        if s_i32_0 != 0 {
            l3 = 0i32;
            l4 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 36i32, host)?;
            l5 = s_i32_0;
            ops::i32_store(vm, 0, l5, 0u32, ops::i32_add(l5, 16i32))?;
            ops::i32_store(vm, 0, l5, 4u32, 20i32)?;
            ops::i32_store(vm, 0, l5, 8u32, 20i32)?;
            ops::i32_store(vm, 0, l5, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l5, 16u32, 2334106421097295433i64)?;
            ops::i64_store(vm, 0, l5, 24u32, 2334393381065944946i64)?;
            ops::i32_store8(vm, 0, l5, 32u32, 68i32)?;
            ops::i32_store8(vm, 0, l5, 33u32, 99i32)?;
            ops::i32_store8(vm, 0, l5, 34u32, 84i32)?;
            ops::i32_store8(vm, 0, l5, 35u32, 70i32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l5, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
            l6 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l7 = s_i32_0;
            ops::i32_store8(vm, 0, l7, 0u32, l3)?;
            ops::i32_store8(vm, 0, l7, 1u32, l4)?;
            ops::i32_store(vm, 0, l7, 4u32, l6)?;
            l8 = l7;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l8);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l2, 4u32)?;
    l9 = 1114112i64;
    l10 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l11 = s_i32_2;
    ops::i64_store(vm, 0, l11, 0u32, l9)?;
    ops::i64_store(vm, 0, l11, 8u32, l10)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 5usize, s_i32_0, 0i64, l11, host)?;
    l12 = s_i32_0;
    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 6usize, host)?;
    l13 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l13, l12, host)?;
    l14 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l14, 4u32)?;
    'blk_3: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l15 = 0i32;
            l16 = 0i32;
            s_i32_0 = ops::i32_load(vm, 0, l14, 8u32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
            l17 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
            l18 = s_i32_0;
            ops::i32_store8(vm, 0, l18, 0u32, l15)?;
            ops::i32_store8(vm, 0, l18, 1u32, l16)?;
            ops::i32_store(vm, 0, l18, 4u32, l17)?;
            l19 = l18;
            vm.set_mapped_i32(g_map, 0usize, l1)?;
            return Ok(l19);
        } else {
        }
    }
    l20 = 1i32;
    s_i32_0 = ops::i32_load8_u(vm, 0, l14, 5u32)?;
    l21 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l22 = s_i32_0;
    ops::i32_store(vm, 0, l22, 0u32, ops::i32_add(l22, 16i32))?;
    ops::i32_store(vm, 0, l22, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l22, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l22, 12u32, 1i32)?;
    l23 = l22;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
    l24 = s_i32_0;
    ops::i32_store8(vm, 0, l24, 0u32, l20)?;
    ops::i32_store8(vm, 0, l24, 1u32, l21)?;
    ops::i32_store(vm, 0, l24, 4u32, l23)?;
    l25 = l24;
    vm.set_mapped_i32(g_map, 0usize, l1)?;
    return Ok(l25);
    }

}
