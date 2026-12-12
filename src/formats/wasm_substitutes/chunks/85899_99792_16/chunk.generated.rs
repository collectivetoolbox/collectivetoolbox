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

//! Generated native Rust WebAssembly substitute chunk `85899_99792_16`.
//! Do not edit by hand; regenerate via `./scripts/generate-wasm-substitutes`.

use ctb_wasm_substitute_rt::{
    SubstituteVm, WasmSubstituteHost, WasmTrap, ops,
};

/// Signature-normalized deduplicated WebAssembly functions first defined in this `.ctbnodes` chunk.
pub struct ChunkFns;

impl ChunkFns {
    #[inline(never)]
    pub fn f_a9ecdebc71f8_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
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
    let mut l73: i64 = 0i64;
    let mut l74: i64 = 0i64;
    let mut l75: i64 = 0i64;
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
    let mut l103: i64 = 0i64;
    let mut l104: i64 = 0i64;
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
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    let mut s_i32_4: i32 = 0i32;
    let mut s_i32_6: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l2 = s_i32_0;
    l3 = l0;
    l4 = 1114112i64;
    l5 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l6 = s_i32_2;
    ops::i64_store(vm, 0, l6, 0u32, l4)?;
    ops::i64_store(vm, 0, l6, 8u32, l5)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l1, 0i64, l6, host)?;
    l7 = s_i32_0;
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l7, s_i32_1, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l1, host)?;
        }
    }
    'blk_2: {
        if s_i32_0 != 0 {
            l8 = l3;
            l9 = l1;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            let __t0 = l8;
            let __t1 = l9;
            return dispatch.tail_step_p_i32_i32_ret_i32(c_map, 5usize, __t0, __t1);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
    'blk_3: {
        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 1i64) != 0 {
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l3, l7, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, s_i32_0, host)?;
            l10 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l10, 0u32)?;
            l3 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l10, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, s_i32_0, 2i32, host)?;
            'blk_4: {
                if s_i32_0 != 0 {
                    l11 = l3;
                    l12 = 0i32;
                    s_i32_0 = ops::i32_load(vm, 0, l10, 8u32)?;
                    l13 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                    l14 = s_i32_0;
                    ops::i32_store(vm, 0, l14, 0u32, l11)?;
                    ops::i32_store8(vm, 0, l14, 4u32, l12)?;
                    ops::i32_store(vm, 0, l14, 8u32, l13)?;
                    l15 = l14;
                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l15));
                } else {
                }
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, l10, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, s_i32_0, 1i32, host)?;
            'blk_5: {
                if s_i32_0 != 0 {
                    l16 = l3;
                    s_i32_0 = ops::i32_load(vm, 0, l10, 8u32)?;
                    l17 = s_i32_0;
                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                    let __t2 = l16;
                    let __t3 = l17;
                    return dispatch.tail_step_p_i32_i32_ret_i32(c_map, 5usize, __t2, __t3);
                } else {
                }
            }
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 9usize, l3, l7, host)?;
    l18 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l18, 0u32)?;
    l3 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l18, 4u32)?;
    'blk_6: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l19 = l3;
            l20 = 0i32;
            s_i32_0 = ops::i32_load(vm, 0, l18, 12u32)?;
            l21 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
            l22 = s_i32_0;
            ops::i32_store(vm, 0, l22, 0u32, l19)?;
            ops::i32_store8(vm, 0, l22, 4u32, l20)?;
            ops::i32_store(vm, 0, l22, 8u32, l21)?;
            l23 = l22;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l23));
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l18, 8u32)?;
    l24 = s_i32_0;
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, s_i32_1, host)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l24, s_i32_1, host)?;
    'blk_7: {
        if s_i32_0 != 0 {
            l25 = l3;
            l26 = l1;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            let __t4 = l25;
            let __t5 = l26;
            return dispatch.tail_step_p_i32_i32_ret_i32(c_map, 5usize, __t4, __t5);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, l3, host)?;
    l27 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l27, 0u32)?;
    l3 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l27, 4u32)?;
    'blk_8: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l28 = l3;
            l29 = 0i32;
            s_i32_0 = ops::i32_load(vm, 0, l27, 12u32)?;
            l30 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
            l31 = s_i32_0;
            ops::i32_store(vm, 0, l31, 0u32, l28)?;
            ops::i32_store8(vm, 0, l31, 4u32, l29)?;
            ops::i32_store(vm, 0, l31, 8u32, l30)?;
            l32 = l31;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l32));
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l27, 8u32)?;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
    'blk_9: {
        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
            l33 = l3;
            l34 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 49i32, host)?;
            l35 = s_i32_0;
            ops::i32_store(vm, 0, l35, 0u32, ops::i32_add(l35, 16i32))?;
            ops::i32_store(vm, 0, l35, 4u32, 33i32)?;
            ops::i32_store(vm, 0, l35, 8u32, 33i32)?;
            ops::i32_store(vm, 0, l35, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l35, 16u32, 4932693271981748035i64)?;
            ops::i64_store(vm, 0, l35, 24u32, 6081951220957991779i64)?;
            ops::i64_store(vm, 0, l35, 32u32, 7309940799635019631i64)?;
            ops::i64_store(vm, 0, l35, 40u32, 6998720700482155889i64)?;
            ops::i32_store8(vm, 0, l35, 48u32, 32i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 30i32, host)?;
            l36 = s_i32_1;
            ops::i32_store(vm, 0, l36, 0u32, ops::i32_add(l36, 16i32))?;
            ops::i32_store(vm, 0, l36, 4u32, 14i32)?;
            ops::i32_store(vm, 0, l36, 8u32, 14i32)?;
            ops::i32_store(vm, 0, l36, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l36, 16u32, 8390326387112570734i64)?;
            ops::i32_store8(vm, 0, l36, 24u32, 121i32)?;
            ops::i32_store8(vm, 0, l36, 25u32, 32i32)?;
            vm.deduct_1(host)?;
            ops::i32_store8(vm, 0, l36, 26u32, 83i32)?;
            ops::i32_store8(vm, 0, l36, 27u32, 121i32)?;
            ops::i32_store8(vm, 0, l36, 28u32, 115i32)?;
            ops::i32_store8(vm, 0, l36, 29u32, 116i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, l35, l36, host)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 33i32, host)?;
            l37 = s_i32_1;
            ops::i32_store(vm, 0, l37, 0u32, ops::i32_add(l37, 16i32))?;
            ops::i32_store(vm, 0, l37, 4u32, 17i32)?;
            ops::i32_store(vm, 0, l37, 8u32, 17i32)?;
            ops::i32_store(vm, 0, l37, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l37, 16u32, 7525622121320443237i64)?;
            ops::i64_store(vm, 0, l37, 24u32, 8027793262296068896i64)?;
            ops::i32_store8(vm, 0, l37, 32u32, 116i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, s_i32_0, l37, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, s_i32_0, host)?;
            l38 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
            l39 = s_i32_0;
            ops::i32_store(vm, 0, l39, 0u32, l33)?;
            ops::i32_store8(vm, 0, l39, 4u32, l34)?;
            ops::i32_store(vm, 0, l39, 8u32, l38)?;
            l40 = l39;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l40));
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l42 = s_i32_0;
    ops::i32_store(vm, 0, l42, 0u32, ops::i32_add(l42, 16i32))?;
    ops::i32_store(vm, 0, l42, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l42, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l42, 12u32, 1i32)?;
    l41 = l42;
    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, s_i32_1, host)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l24, s_i32_1, host)?;
    'blk_10: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 15usize, l3, l1, l41, host)?;
            l43 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l43, 0u32)?;
            l44 = s_i32_0;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l44));
        } else {
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, s_i32_1, host)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, l24, s_i32_1, host)?;
    'blk_11: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l45 = 0i32;
            l46 = l24;
            s_i32_0 = ops::i32_load(vm, 0, l46, 0u32)?;
            l47 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l46, 4u32)?;
            l48 = s_i32_0;
            l49 = 0i32;
            'blk_12: {
                'blk_13: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l49, l48) != 0 {
                        break 'blk_12;
                    }
                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l47, ops::i32_mul(l49, 4i32)), 0u32)?;
                    l50 = s_i32_0;
                    'blk_14: {
                        s_i32_1 = vm.get_mapped_i32(g_map, 4usize)?;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 16usize, l50, s_i32_1, host)?;
                        'blk_15: {
                            if s_i32_0 != 0 {
                                l45 = 1i32;
                            } else {
                            }
                        }
                    }
                    l49 = ops::i32_add(l49, 1i32);
                    continue 'blk_13;
                    break 'blk_13;
                }
            }
            'blk_16: {
                if l45 != 0 {
                    s_i32_2 = vm.get_mapped_i32(g_map, 1usize)?;
                    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 17usize, l3, l24, s_i32_2, host)?;
                    l51 = s_i32_0;
                    vm.deduct_1(host)?;
                    s_i32_0 = ops::i32_load(vm, 0, l51, 0u32)?;
                    l3 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l51, 4u32)?;
                    'blk_17: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l52 = l3;
                            l53 = 0i32;
                            s_i32_0 = ops::i32_load(vm, 0, l51, 12u32)?;
                            l54 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                            l55 = s_i32_0;
                            ops::i32_store(vm, 0, l55, 0u32, l52)?;
                            ops::i32_store8(vm, 0, l55, 4u32, l53)?;
                            ops::i32_store(vm, 0, l55, 8u32, l54)?;
                            l56 = l55;
                            vm.set_mapped_i32(g_map, 0usize, l2)?;
                            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l56));
                        } else {
                        }
                    }
                    s_i32_0 = ops::i32_load(vm, 0, l51, 8u32)?;
                    l57 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l57, 4u32)?;
                    'blk_18: {
                        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 18usize, l3, host)?;
                            l58 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l58, 0u32)?;
                            l3 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l58, 4u32)?;
                            'blk_19: {
                                if ops::i32_eqz(s_i32_0) != 0 {
                                    l59 = l3;
                                    l60 = 0i32;
                                    s_i32_0 = ops::i32_load(vm, 0, l58, 12u32)?;
                                    l61 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                                    l62 = s_i32_0;
                                    ops::i32_store(vm, 0, l62, 0u32, l59)?;
                                    ops::i32_store8(vm, 0, l62, 4u32, l60)?;
                                    ops::i32_store(vm, 0, l62, 8u32, l61)?;
                                    l63 = l62;
                                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l63));
                                } else {
                                }
                            }
                            s_i32_0 = ops::i32_load(vm, 0, l58, 8u32)?;
                            l41 = s_i32_0;
                            s_i32_3 = vm.get_mapped_i32(g_map, 1usize)?;
                            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 19usize, l3, l41, l24, s_i32_3, host)?;
                            l64 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l64, 0u32)?;
                            l3 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l64, 4u32)?;
                            'blk_20: {
                                if ops::i32_eqz(s_i32_0) != 0 {
                                    l65 = l3;
                                    l66 = 0i32;
                                    s_i32_0 = ops::i32_load(vm, 0, l64, 12u32)?;
                                    l67 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                                    l68 = s_i32_0;
                                    ops::i32_store(vm, 0, l68, 0u32, l65)?;
                                    ops::i32_store8(vm, 0, l68, 4u32, l66)?;
                                    ops::i32_store(vm, 0, l68, 8u32, l67)?;
                                    l69 = l68;
                                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l69));
                                } else {
                                }
                            }
                            s_i32_0 = ops::i32_load(vm, 0, l64, 8u32)?;
                            l57 = s_i32_0;
                        } else {
                        }
                    }
                    s_i32_0 = ops::i32_load(vm, 0, l57, 4u32)?;
                    'blk_21: {
                        if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 20usize, l3, l1, l57, l41, host)?;
                            l70 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l70, 0u32)?;
                            l3 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l70, 4u32)?;
                            'blk_22: {
                                if ops::i32_eqz(s_i32_0) != 0 {
                                    l71 = l70;
                                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l71));
                                } else {
                                }
                            }
                            s_i32_0 = ops::i32_load(vm, 0, l70, 8u32)?;
                            l72 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l72, 4u32)?;
                            l73 = ops::i64_extend_i32_u(s_i32_0);
                            'blk_23: {
                                if ops::i64_ge_u(l73, 2i64) != 0 {
                                    l74 = 1114112i64;
                                    l75 = 0i64;
                                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                    l76 = s_i32_2;
                                    ops::i64_store(vm, 0, l76, 0u32, l74)?;
                                    ops::i64_store(vm, 0, l76, 8u32, l75)?;
                                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l72, 0i64, l76, host)?;
                                    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, s_i32_1, host)?;
                                    'blk_24: {
                                        if s_i32_0 != 0 {
                                            l77 = 1114112i64;
                                            l78 = 0i64;
                                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                            l79 = s_i32_2;
                                            ops::i64_store(vm, 0, l79, 0u32, l77)?;
                                            ops::i64_store(vm, 0, l79, 8u32, l78)?;
                                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l72, ops::i64_sub(l73, 1i64), l79, host)?;
                                            s_i32_1 = vm.get_mapped_i32(g_map, 5usize)?;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, s_i32_1, host)?;
                                        } else {
                                            s_i32_0 = 0i32;
                                        }
                                    }
                                } else {
                                    s_i32_0 = 0i32;
                                }
                            }
                            'blk_25: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l72, host)?;
                                }
                            }
                            l80 = s_i32_0;
                            'blk_26: {
                                if ops::i32_eqz(l80) != 0 {
                                    l81 = l3;
                                    l82 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 41i32, host)?;
                                    l83 = s_i32_0;
                                    ops::i32_store(vm, 0, l83, 0u32, ops::i32_add(l83, 16i32))?;
                                    ops::i32_store(vm, 0, l83, 4u32, 25i32)?;
                                    ops::i32_store(vm, 0, l83, 8u32, 25i32)?;
                                    ops::i32_store(vm, 0, l83, 12u32, 1i32)?;
                                    ops::i64_store(vm, 0, l83, 16u32, 7310593875233369923i64)?;
                                    ops::i64_store(vm, 0, l83, 24u32, 2336921123735937138i64)?;
                                    ops::i64_store(vm, 0, l83, 32u32, 2338616625292667236i64)?;
                                    ops::i32_store8(vm, 0, l83, 40u32, 101i32)?;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 43i32, host)?;
                                    l84 = s_i32_1;
                                    ops::i32_store(vm, 0, l84, 0u32, ops::i32_add(l84, 16i32))?;
                                    ops::i32_store(vm, 0, l84, 4u32, 27i32)?;
                                    ops::i32_store(vm, 0, l84, 8u32, 27i32)?;
                                    ops::i32_store(vm, 0, l84, 12u32, 1i32)?;
                                    vm.deduct_1(host)?;
                                    ops::i64_store(vm, 0, l84, 16u32, 7022836270459283821i64)?;
                                    ops::i64_store(vm, 0, l84, 24u32, 6281786199504087404i64)?;
                                    ops::i64_store(vm, 0, l84, 32u32, 7453301734225302337i64)?;
                                    ops::i32_store8(vm, 0, l84, 40u32, 114i32)?;
                                    ops::i32_store8(vm, 0, l84, 41u32, 97i32)?;
                                    ops::i32_store8(vm, 0, l84, 42u32, 109i32)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, l83, l84, host)?;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, s_i32_0, host)?;
                                    l85 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                                    l86 = s_i32_0;
                                    ops::i32_store(vm, 0, l86, 0u32, l81)?;
                                    ops::i32_store8(vm, 0, l86, 4u32, l82)?;
                                    ops::i32_store(vm, 0, l86, 8u32, l85)?;
                                    l87 = l86;
                                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l87));
                                } else {
                                }
                            }
                            l88 = l3;
                            l89 = l72;
                            vm.set_mapped_i32(g_map, 0usize, l2)?;
                            let __t6 = l88;
                            let __t7 = l89;
                            return dispatch.tail_step_p_i32_i32_ret_i32(c_map, 5usize, __t6, __t7);
                        } else {
                        }
                    }
                    s_i32_3 = vm.get_mapped_i32(g_map, 3usize)?;
                    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 19usize, l3, l41, l24, s_i32_3, host)?;
                    l90 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l90, 0u32)?;
                    l3 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l90, 4u32)?;
                    'blk_27: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l91 = l3;
                            l92 = 0i32;
                            s_i32_0 = ops::i32_load(vm, 0, l90, 12u32)?;
                            l93 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                            l94 = s_i32_0;
                            ops::i32_store(vm, 0, l94, 0u32, l91)?;
                            ops::i32_store8(vm, 0, l94, 4u32, l92)?;
                            ops::i32_store(vm, 0, l94, 8u32, l93)?;
                            l95 = l94;
                            vm.set_mapped_i32(g_map, 0usize, l2)?;
                            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l95));
                        } else {
                        }
                    }
                    s_i32_0 = ops::i32_load(vm, 0, l90, 8u32)?;
                    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
                    vm.deduct_1(host)?;
                    'blk_28: {
                        if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                            s_i32_2 = ops::i32_load(vm, 0, l90, 8u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 20usize, l3, l1, s_i32_2, l41, host)?;
                            l96 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l96, 0u32)?;
                            l3 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l96, 4u32)?;
                            'blk_29: {
                                if ops::i32_eqz(s_i32_0) != 0 {
                                    l97 = l96;
                                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l97));
                                } else {
                                }
                            }
                            s_i32_1 = ops::i32_load(vm, 0, l96, 8u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 21usize, l3, s_i32_1, l41, host)?;
                            l98 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l98, 0u32)?;
                            l99 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l98, 4u32)?;
                            l41 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l99, 0u32)?;
                            l3 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l99, 4u32)?;
                            'blk_30: {
                                if ops::i32_eqz(s_i32_0) != 0 {
                                    l100 = l99;
                                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l100));
                                } else {
                                }
                            }
                            s_i32_1 = ops::i32_load(vm, 0, l99, 8u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 15usize, l3, s_i32_1, l41, host)?;
                            l101 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l101, 0u32)?;
                            l102 = s_i32_0;
                            vm.set_mapped_i32(g_map, 0usize, l2)?;
                            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l102));
                        } else {
                        }
                    }
                } else {
                }
            }
            l103 = 1114112i64;
            vm.deduct_1(host)?;
            l104 = 0i64;
            s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l105 = s_i32_4;
            ops::i64_store(vm, 0, l105, 0u32, l103)?;
            ops::i64_store(vm, 0, l105, 8u32, l104)?;
            s_i32_6 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l106 = s_i32_6;
            ops::i32_store(vm, 0, l106, 0u32, ops::i32_add(l106, 16i32))?;
            ops::i32_store(vm, 0, l106, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l106, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l106, 12u32, 1i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_i64_i32_i32_i64_i32_ret_i32(vm, c_map, 22usize, l3, l1, 0i64, 0i32, l105, 0i64, l106, host)?;
            l107 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l107, 0u32)?;
            l3 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l107, 4u32)?;
            'blk_31: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l108 = l3;
                    l109 = 0i32;
                    s_i32_0 = ops::i32_load(vm, 0, l107, 24u32)?;
                    l110 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                    l111 = s_i32_0;
                    ops::i32_store(vm, 0, l111, 0u32, l108)?;
                    ops::i32_store8(vm, 0, l111, 4u32, l109)?;
                    ops::i32_store(vm, 0, l111, 8u32, l110)?;
                    l112 = l111;
                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l112));
                } else {
                }
            }
            s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, s_i32_1, host)?;
            l113 = s_i32_1;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 20i32, host)?;
            l114 = s_i32_1;
            ops::i32_store(vm, 0, l114, 0u32, ops::i32_add(l114, 16i32))?;
            ops::i32_store(vm, 0, l114, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l114, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l114, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l114, 16u32, l113)?;
            s_i32_2 = vm.get_mapped_i32(g_map, 2usize)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 17usize, l3, l114, s_i32_2, host)?;
            l115 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l115, 0u32)?;
            l3 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l115, 4u32)?;
            'blk_32: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l116 = l3;
                    l117 = 0i32;
                    s_i32_0 = ops::i32_load(vm, 0, l115, 12u32)?;
                    l118 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                    l119 = s_i32_0;
                    ops::i32_store(vm, 0, l119, 0u32, l116)?;
                    ops::i32_store8(vm, 0, l119, 4u32, l117)?;
                    ops::i32_store(vm, 0, l119, 8u32, l118)?;
                    l120 = l119;
                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l120));
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l115, 8u32)?;
            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
            'blk_33: {
                if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                    l121 = l3;
                    l122 = 1i32;
                    s_i32_0 = ops::i32_load(vm, 0, l107, 8u32)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 23usize, s_i32_0, host)?;
                    l123 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                    l124 = s_i32_0;
                    ops::i32_store(vm, 0, l124, 0u32, l121)?;
                    ops::i32_store8(vm, 0, l124, 4u32, l122)?;
                    ops::i32_store(vm, 0, l124, 8u32, l123)?;
                    l125 = l124;
                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l125));
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l107, 8u32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 24usize, s_i32_0, host)?;
            l126 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 21usize, l3, l126, l41, host)?;
            l127 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l127, 0u32)?;
            l128 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l127, 4u32)?;
            l41 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l128, 0u32)?;
            l3 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l128, 4u32)?;
            'blk_34: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l129 = l128;
                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l129));
                } else {
                }
            }
            s_i32_1 = ops::i32_load(vm, 0, l128, 8u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 15usize, l3, s_i32_1, l41, host)?;
            l130 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l130, 0u32)?;
            l131 = s_i32_0;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l131));
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 21usize, l3, l1, l41, host)?;
    l132 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l132, 0u32)?;
    l133 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l132, 4u32)?;
    l41 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l133, 0u32)?;
    l3 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l133, 4u32)?;
    'blk_35: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l134 = l133;
            vm.deduct_1(host)?;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l134));
        } else {
        }
    }
    s_i32_1 = ops::i32_load(vm, 0, l133, 8u32)?;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 15usize, l3, s_i32_1, l41, host)?;
    l135 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l135, 0u32)?;
    l136 = s_i32_0;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l136));
    }

    #[inline(never)]
    pub fn f_a9ecdebc71f8(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_a9ecdebc71f8_step(vm, dispatch, g_map, c_map, p0, p1, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_324bbee3a1bd(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i64 = 0i64;
    let mut l8: i64 = 0i64;
    let mut l9: i32 = 0i32;
    let mut l10: i32 = 0i32;
    let mut l11: i32 = 0i32;
    let mut l12: i64 = 0i64;
    let mut l13: i32 = 0i32;
    let mut l14: i32 = 0i32;
    let mut l15: i32 = 0i32;
    let mut l16: i32 = 0i32;
    let mut l17: i64 = 0i64;
    let mut l18: i64 = 0i64;
    let mut l19: i32 = 0i32;
    let mut l20: i32 = 0i32;
    let mut l21: i32 = 0i32;
    let mut l22: i32 = 0i32;
    let mut l23: i64 = 0i64;
    let mut l24: i64 = 0i64;
    let mut l25: i32 = 0i32;
    let mut l26: i32 = 0i32;
    let mut l27: i64 = 0i64;
    let mut l28: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    l3 = s_i32_0;
    l4 = l0;
    l5 = l1;
    l7 = 0i64;
    l8 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l9 = s_i32_0;
    ops::i64_store(vm, 0, l9, 0u32, l7)?;
    ops::i64_store(vm, 0, l9, 8u32, l8)?;
    l6 = l9;
    s_i32_0 = ops::i32_load8_u(vm, 0, l4, 12u32)?;
    'blk_1: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l4, 16u32)?;
            l6 = s_i32_0;
        } else {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l4, host)?;
            l10 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l10, 0u32)?;
            l4 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l10, 4u32)?;
            'blk_2: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l10, 8u32)?;
                    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
                    s_i32_0 = ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 0i64);
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_3: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l10, 8u32)?;
                    l11 = s_i32_0;
                    l12 = 0i64;
                    s_i32_1 = ops::i32_load(vm, 0, l11, 4u32)?;
                    'blk_4: {
                        if ops::i64_lt_u(l12, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                            l13 = 1i32;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l11, l12, host)?;
                            l14 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                            l15 = s_i32_0;
                            ops::i32_store8(vm, 0, l15, 0u32, l13)?;
                            ops::i32_store(vm, 0, l15, 4u32, l14)?;
                            s_i32_0 = l15;
                        } else {
                            l16 = 0i32;
                            l17 = 0i64;
                            l18 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l19 = s_i32_0;
                            ops::i64_store(vm, 0, l19, 0u32, l17)?;
                            ops::i64_store(vm, 0, l19, 8u32, l18)?;
                            l20 = l19;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 8i32, host)?;
                            l21 = s_i32_0;
                            ops::i32_store8(vm, 0, l21, 0u32, l16)?;
                            ops::i32_store(vm, 0, l21, 4u32, l20)?;
                            s_i32_0 = l21;
                        }
                    }
                    l22 = s_i32_0;
                    l23 = 0i64;
                    l24 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l25 = s_i32_0;
                    ops::i64_store(vm, 0, l25, 0u32, l23)?;
                    ops::i64_store(vm, 0, l25, 8u32, l24)?;
                    l26 = l25;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l22, 0u32)?;
                    'blk_5: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l22, 4u32)?;
                        } else {
                            s_i32_0 = l26;
                        }
                    }
                    l6 = s_i32_0;
                } else {
                }
            }
        }
    }
    s_i32_0 = ops::i32_load8_u(vm, 0, l5, 12u32)?;
    'blk_6: {
        if ops::i32_eqz(s_i32_0) != 0 {
            s_i32_0 = 1i32;
        } else {
            l27 = 0i64;
            l28 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l29 = s_i32_1;
            ops::i64_store(vm, 0, l29, 0u32, l27)?;
            ops::i64_store(vm, 0, l29, 8u32, l28)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l6, l29, host)?;
            'blk_7: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l5, 16u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, l6, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
        }
    }
    'blk_8: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l4, l5, host)?;
            l30 = s_i32_0;
            l31 = l30;
            l32 = l30;
            l33 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l34 = s_i32_0;
            ops::i32_store(vm, 0, l34, 0u32, ops::i32_add(l34, 16i32))?;
            ops::i32_store(vm, 0, l34, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l34, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l34, 12u32, 1i32)?;
            l35 = l34;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
            l36 = s_i32_0;
            ops::i32_store(vm, 0, l36, 0u32, l32)?;
            ops::i32_store8(vm, 0, l36, 4u32, l33)?;
            ops::i32_store(vm, 0, l36, 8u32, l35)?;
            l37 = l36;
            l38 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
            l39 = s_i32_0;
            ops::i32_store(vm, 0, l39, 0u32, l31)?;
            ops::i32_store(vm, 0, l39, 4u32, l37)?;
            ops::i32_store8(vm, 0, l39, 8u32, l38)?;
            l40 = l39;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(l40);
        } else {
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 7usize, l5, s_i32_1, 1i32, host)?;
    l41 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l41, 0u32)?;
    l5 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l41, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, s_i32_0, 2i32, host)?;
    'blk_9: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l4, l5, host)?;
            l42 = s_i32_0;
            l43 = l42;
            l44 = l42;
            l45 = 0i32;
            s_i32_0 = ops::i32_load(vm, 0, l41, 8u32)?;
            l46 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
            l47 = s_i32_0;
            ops::i32_store(vm, 0, l47, 0u32, l44)?;
            ops::i32_store8(vm, 0, l47, 4u32, l45)?;
            ops::i32_store(vm, 0, l47, 8u32, l46)?;
            l48 = l47;
            l49 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
            l50 = s_i32_0;
            ops::i32_store(vm, 0, l50, 0u32, l43)?;
            ops::i32_store(vm, 0, l50, 4u32, l48)?;
            ops::i32_store8(vm, 0, l50, 8u32, l49)?;
            l51 = l50;
            vm.set_mapped_i32(g_map, 0usize, l3)?;
            return Ok(l51);
        } else {
        }
    }
    s_i32_0 = ops::i32_load8_u(vm, 0, l41, 4u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, s_i32_0, 1i32, host)?;
    'blk_10: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            vm.deduct_1(host)?;
            s_i32_0 = ops::i32_load(vm, 0, l5, 16u32)?;
            l52 = 8589993123i64;
            l53 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l54 = s_i32_1;
            ops::i64_store(vm, 0, l54, 0u32, l52)?;
            ops::i64_store(vm, 0, l54, 8u32, l53)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_0, l54, host)?;
        }
    }
    vm.deduct_1(host)?;
    'blk_11: {
        if s_i32_0 != 0 {
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l55 = s_i32_2;
            ops::i32_store(vm, 0, l55, 0u32, ops::i32_add(l55, 16i32))?;
            ops::i32_store(vm, 0, l55, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l55, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l55, 12u32, 1i32)?;
            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l56 = s_i32_3;
            ops::i32_store(vm, 0, l56, 0u32, ops::i32_add(l56, 16i32))?;
            ops::i32_store(vm, 0, l56, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l56, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l56, 12u32, 1i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 9usize, l5, s_i32_1, l55, l56, host)?;
            l57 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l57, 0u32)?;
            l58 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l58, 0u32)?;
            l5 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l57, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, s_i32_0, 2i32, host)?;
            'blk_12: {
                if s_i32_0 != 0 {
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l4, l5, host)?;
                    l59 = s_i32_0;
                    l60 = l59;
                    l61 = l59;
                    l62 = 0i32;
                    s_i32_0 = ops::i32_load(vm, 0, l58, 12u32)?;
                    l63 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                    l64 = s_i32_0;
                    ops::i32_store(vm, 0, l64, 0u32, l61)?;
                    ops::i32_store8(vm, 0, l64, 4u32, l62)?;
                    ops::i32_store(vm, 0, l64, 8u32, l63)?;
                    l65 = l64;
                    l66 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                    l67 = s_i32_0;
                    ops::i32_store(vm, 0, l67, 0u32, l60)?;
                    ops::i32_store(vm, 0, l67, 4u32, l65)?;
                    ops::i32_store8(vm, 0, l67, 8u32, l66)?;
                    l68 = l67;
                    vm.set_mapped_i32(g_map, 0usize, l3)?;
                    return Ok(l68);
                } else {
                }
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, l57, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, s_i32_0, 1i32, host)?;
            'blk_13: {
                if s_i32_0 != 0 {
                    s_i32_1 = ops::i32_load(vm, 0, l58, 8u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 10usize, l5, s_i32_1, l2, host)?;
                    l69 = s_i32_0;
                    s_i32_1 = ops::i32_load(vm, 0, l69, 0u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l4, s_i32_1, host)?;
                    l70 = s_i32_0;
                    l71 = l70;
                    l72 = l69;
                    l73 = l70;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                    l74 = s_i32_0;
                    vm.memory_copy(0, 0, l74, l72, 12i32, host)?;
                    ops::i32_store(vm, 0, l74, 0u32, l73)?;
                    l75 = l74;
                    l76 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                    l77 = s_i32_0;
                    ops::i32_store(vm, 0, l77, 0u32, l71)?;
                    ops::i32_store(vm, 0, l77, 4u32, l75)?;
                    ops::i32_store8(vm, 0, l77, 8u32, l76)?;
                    l78 = l77;
                    vm.set_mapped_i32(g_map, 0usize, l3)?;
                    return Ok(l78);
                } else {
                }
            }
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 11usize, host)?;
    l79 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, l6, l79, host)?;
    'blk_14: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, l4, l79, host)?;
            l80 = s_i32_0;
            s_i32_1 = ops::i32_load(vm, 0, l80, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l4, s_i32_1, host)?;
            l4 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l80, 4u32)?;
            'blk_15: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l80, 0u32)?;
                    l81 = s_i32_0;
                    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l82 = s_i32_2;
                    ops::i32_store(vm, 0, l82, 0u32, ops::i32_add(l82, 16i32))?;
                    ops::i32_store(vm, 0, l82, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l82, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l82, 12u32, 1i32)?;
                    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                    l83 = s_i32_3;
                    ops::i32_store(vm, 0, l83, 0u32, ops::i32_add(l83, 16i32))?;
                    ops::i32_store(vm, 0, l83, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l83, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l83, 12u32, 1i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 9usize, l81, s_i32_1, l82, l83, host)?;
                    l84 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l84, 0u32)?;
                    l85 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l85, 0u32)?;
                    l81 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l4, l81, host)?;
                    l4 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l84, 4u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, s_i32_0, 2i32, host)?;
                    'blk_16: {
                        if s_i32_0 != 0 {
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l4, l5, host)?;
                            l86 = s_i32_0;
                            l87 = l86;
                            l88 = l86;
                            l89 = 0i32;
                            s_i32_0 = ops::i32_load(vm, 0, l85, 12u32)?;
                            l90 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                            l91 = s_i32_0;
                            ops::i32_store(vm, 0, l91, 0u32, l88)?;
                            ops::i32_store8(vm, 0, l91, 4u32, l89)?;
                            ops::i32_store(vm, 0, l91, 8u32, l90)?;
                            l92 = l91;
                            l93 = 1i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                            l94 = s_i32_0;
                            ops::i32_store(vm, 0, l94, 0u32, l87)?;
                            ops::i32_store(vm, 0, l94, 4u32, l92)?;
                            ops::i32_store8(vm, 0, l94, 8u32, l93)?;
                            l95 = l94;
                            vm.set_mapped_i32(g_map, 0usize, l3)?;
                            return Ok(l95);
                        } else {
                        }
                    }
                    s_i32_0 = ops::i32_load8_u(vm, 0, l84, 4u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, s_i32_0, 1i32, host)?;
                    'blk_17: {
                        if s_i32_0 != 0 {
                            s_i32_1 = ops::i32_load(vm, 0, l85, 8u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 10usize, l5, s_i32_1, l2, host)?;
                            l96 = s_i32_0;
                            s_i32_1 = ops::i32_load(vm, 0, l96, 0u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l4, s_i32_1, host)?;
                            l97 = s_i32_0;
                            l98 = l97;
                            l99 = l96;
                            l100 = l97;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                            l101 = s_i32_0;
                            vm.memory_copy(0, 0, l101, l99, 12i32, host)?;
                            ops::i32_store(vm, 0, l101, 0u32, l100)?;
                            l102 = l101;
                            l103 = 1i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                            l104 = s_i32_0;
                            ops::i32_store(vm, 0, l104, 0u32, l98)?;
                            ops::i32_store(vm, 0, l104, 4u32, l102)?;
                            ops::i32_store8(vm, 0, l104, 8u32, l103)?;
                            l105 = l104;
                            vm.set_mapped_i32(g_map, 0usize, l3)?;
                            return Ok(l105);
                        } else {
                        }
                    }
                } else {
                }
            }
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 6usize, l4, l5, host)?;
    l106 = s_i32_0;
    l107 = l106;
    l108 = l106;
    l109 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l110 = s_i32_0;
    ops::i32_store(vm, 0, l110, 0u32, ops::i32_add(l110, 16i32))?;
    ops::i32_store(vm, 0, l110, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l110, 8u32, 0i32)?;
    vm.deduct_1(host)?;
    ops::i32_store(vm, 0, l110, 12u32, 1i32)?;
    l111 = l110;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
    l112 = s_i32_0;
    ops::i32_store(vm, 0, l112, 0u32, l108)?;
    ops::i32_store8(vm, 0, l112, 4u32, l109)?;
    ops::i32_store(vm, 0, l112, 8u32, l111)?;
    l113 = l112;
    l114 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
    l115 = s_i32_0;
    ops::i32_store(vm, 0, l115, 0u32, l107)?;
    ops::i32_store(vm, 0, l115, 4u32, l113)?;
    ops::i32_store8(vm, 0, l115, 8u32, l114)?;
    l116 = l115;
    vm.set_mapped_i32(g_map, 0usize, l3)?;
    return Ok(l116);
    }

    #[inline(never)]
    pub fn f_a574a8f2a425_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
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
    let mut l11: i64 = 0i64;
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
    let mut l46: i64 = 0i64;
    let mut l47: i64 = 0i64;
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
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l0, l1, host)?;
    l3 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l3, 0u32)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l3, 4u32)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l5 = l3;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l5));
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l3, 8u32)?;
    l6 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l4, 12u32)?;
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load8_u(vm, 0, l0, 12u32)?;
            'blk_3: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l4, 16u32)?;
                    s_i32_1 = ops::i32_load(vm, 0, l0, 16u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, s_i32_0, s_i32_1, host)?;
                }
            }
        } else {
            s_i32_0 = 0i32;
        }
    }
    l7 = s_i32_0;
    'blk_4: {
        if l7 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l6, 4u32)?;
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, ops::i64_add(ops::i64_extend_i32_u(s_i32_0), 4i64), host)?;
            l8 = s_i32_0;
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l8, s_i32_1, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
            s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_1, l6, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l8, s_i32_1, host)?;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l8, host)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 8usize, l0, l4, s_i32_2, host)?;
            l9 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l9, 0u32)?;
            l4 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l9, 8u32)?;
            'blk_5: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l9, 4u32)?;
                    l10 = s_i32_0;
                    vm.set_mapped_i32(g_map, 0usize, l2)?;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l10));
                } else {
                }
            }
        } else {
        }
    }
    l11 = 1114112i64;
    l12 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 16i32, host)?;
    l13 = s_i32_2;
    ops::i64_store(vm, 0, l13, 0u32, l11)?;
    ops::i64_store(vm, 0, l13, 8u32, l12)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 10usize, l6, 0i64, l13, host)?;
    l14 = s_i32_0;
    s_i32_2 = vm.get_mapped_i32(g_map, 3usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 11usize, l4, l14, s_i32_2, host)?;
    l15 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l15, 0u32)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l15, 4u32)?;
    'blk_6: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l16 = l4;
            l17 = 0i32;
            s_i32_0 = ops::i32_load(vm, 0, l15, 8u32)?;
            l18 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 12i32, host)?;
            l19 = s_i32_0;
            ops::i32_store(vm, 0, l19, 0u32, l16)?;
            ops::i32_store8(vm, 0, l19, 4u32, l17)?;
            ops::i32_store(vm, 0, l19, 8u32, l18)?;
            l20 = l19;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l20));
        } else {
        }
    }
    s_i32_0 = ops::i32_load8_u(vm, 0, l15, 5u32)?;
    'blk_7: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l21 = l4;
            l22 = l6;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            let __t0 = l21;
            let __t1 = l22;
            return dispatch.tail_step_p_i32_i32_ret_i32(c_map, 12usize, __t0, __t1);
        } else {
        }
    }
    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 16i32, host)?;
    l23 = s_i32_3;
    ops::i32_store(vm, 0, l23, 0u32, ops::i32_add(l23, 16i32))?;
    ops::i32_store(vm, 0, l23, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l23, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l23, 12u32, 1i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_i64_i32_ret_i32(vm, c_map, 13usize, l4, l6, 1i64, l23, host)?;
    l24 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l24, 0u32)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l24, 4u32)?;
    'blk_8: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l25 = l4;
            l26 = 0i32;
            s_i32_0 = ops::i32_load(vm, 0, l24, 24u32)?;
            l27 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 12i32, host)?;
            l28 = s_i32_0;
            ops::i32_store(vm, 0, l28, 0u32, l25)?;
            ops::i32_store8(vm, 0, l28, 4u32, l26)?;
            ops::i32_store(vm, 0, l28, 8u32, l27)?;
            l29 = l28;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l29));
        } else {
        }
    }
    s_i32_1 = ops::i32_load(vm, 0, l24, 8u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 14usize, l4, s_i32_1, host)?;
    l30 = s_i32_0;
    s_i32_1 = ops::i32_load(vm, 0, l30, 0u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 15usize, l4, s_i32_1, host)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l30, 4u32)?;
    'blk_9: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l31 = l4;
            l32 = 0i32;
            s_i32_0 = ops::i32_load(vm, 0, l30, 8u32)?;
            l33 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 12i32, host)?;
            l34 = s_i32_0;
            ops::i32_store(vm, 0, l34, 0u32, l31)?;
            ops::i32_store8(vm, 0, l34, 4u32, l32)?;
            ops::i32_store(vm, 0, l34, 8u32, l33)?;
            l35 = l34;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l35));
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l30, 0u32)?;
    l36 = s_i32_0;
    s_i64_1 = ops::i64_load(vm, 0, l24, 16u32)?;
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 16usize, l6, s_i64_1, host)?;
    l37 = s_i64_0;
    s_i32_1 = ops::i32_load(vm, 0, l6, 4u32)?;
    'blk_10: {
        if ops::i64_ge_u(l37, ops::i64_extend_i32_u(s_i32_1)) != 0 {
            l38 = l4;
            l39 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 54i32, host)?;
            l40 = s_i32_0;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l40, 0u32, ops::i32_add(l40, 16i32))?;
            ops::i32_store(vm, 0, l40, 4u32, 38i32)?;
            ops::i32_store(vm, 0, l40, 8u32, 38i32)?;
            ops::i32_store(vm, 0, l40, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l40, 16u32, 6081397079932101970i64)?;
            ops::i64_store(vm, 0, l40, 24u32, 2338328219547684975i64)?;
            ops::i64_store(vm, 0, l40, 32u32, 2334956331002456429i64)?;
            ops::i64_store(vm, 0, l40, 40u32, 7454127484640130153i64)?;
            ops::i32_store8(vm, 0, l40, 48u32, 101i32)?;
            ops::i32_store8(vm, 0, l40, 49u32, 116i32)?;
            ops::i32_store8(vm, 0, l40, 50u32, 32i32)?;
            ops::i32_store8(vm, 0, l40, 51u32, 40i32)?;
            ops::i32_store8(vm, 0, l40, 52u32, 91i32)?;
            ops::i32_store8(vm, 0, l40, 53u32, 118i32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 42i32, host)?;
            l41 = s_i32_1;
            ops::i32_store(vm, 0, l41, 0u32, ops::i32_add(l41, 16i32))?;
            ops::i32_store(vm, 0, l41, 4u32, 26i32)?;
            ops::i32_store(vm, 0, l41, 8u32, 26i32)?;
            ops::i32_store(vm, 0, l41, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l41, 16u32, 2340781491832056929i64)?;
            ops::i64_store(vm, 0, l41, 24u32, 7161954231051903323i64)?;
            ops::i64_store(vm, 0, l41, 32u32, 7021786302599145821i64)?;
            ops::i32_store8(vm, 0, l41, 40u32, 110i32)?;
            ops::i32_store8(vm, 0, l41, 41u32, 100i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 17usize, l40, l41, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 18usize, s_i32_0, host)?;
            l42 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 12i32, host)?;
            l43 = s_i32_0;
            ops::i32_store(vm, 0, l43, 0u32, l38)?;
            ops::i32_store8(vm, 0, l43, 4u32, l39)?;
            ops::i32_store(vm, 0, l43, 8u32, l42)?;
            l44 = l43;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l44));
        } else {
        }
    }
    l45 = l6;
    l46 = l37;
    s_i32_0 = ops::i32_load(vm, 0, l6, 4u32)?;
    l47 = ops::i64_extend_i32_u(s_i32_0);
    vm.deduct_1(host)?;
    'blk_11: {
        if ops::i64_le_u(l46, l47) != 0 {
            s_i32_1 = ops::i32_load(vm, 0, l45, 4u32)?;
            s_i32_0 = ops::i64_le_u(l47, ops::i64_extend_i32_u(s_i32_1));
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_12: {
        if s_i32_0 != 0 {
            l48 = 1i32;
            s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 19usize, l45, l46, l47, host)?;
            l49 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 8i32, host)?;
            l50 = s_i32_0;
            ops::i32_store8(vm, 0, l50, 0u32, l48)?;
            ops::i32_store(vm, 0, l50, 4u32, l49)?;
            s_i32_0 = l50;
        } else {
            l51 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 16i32, host)?;
            l52 = s_i32_0;
            ops::i32_store(vm, 0, l52, 0u32, ops::i32_add(l52, 16i32))?;
            ops::i32_store(vm, 0, l52, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l52, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l52, 12u32, 1i32)?;
            l53 = l52;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 8i32, host)?;
            l54 = s_i32_0;
            ops::i32_store8(vm, 0, l54, 0u32, l51)?;
            ops::i32_store(vm, 0, l54, 4u32, l53)?;
            s_i32_0 = l54;
        }
    }
    l55 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l55, 0u32)?;
    'blk_13: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l55, 4u32)?;
            l56 = s_i32_0;
            s_i32_0 = l56;
        } else {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 16i32, host)?;
            l57 = s_i32_0;
            ops::i32_store(vm, 0, l57, 0u32, ops::i32_add(l57, 16i32))?;
            ops::i32_store(vm, 0, l57, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l57, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l57, 12u32, 1i32)?;
            s_i32_0 = l57;
        }
    }
    l58 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l58, 4u32)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, ops::i64_add(ops::i64_extend_i32_u(s_i32_0), 4i64), host)?;
    l59 = s_i32_0;
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l59, s_i32_1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
    s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 5usize, s_i32_1, l58, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l59, s_i32_1, host)?;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 7usize, l59, host)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 8usize, l4, l36, s_i32_2, host)?;
    l60 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l60, 8u32)?;
    'blk_14: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l60, 4u32)?;
            l61 = s_i32_0;
            vm.set_mapped_i32(g_map, 0usize, l2)?;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l61));
        } else {
        }
    }
    vm.enter_call()?;
    let __call_res = Self::f_a574a8f2a425(vm, dispatch, g_map, c_map, l36, l58, host);
    vm.exit_call();
    s_i32_0 = __call_res?;
    l62 = s_i32_0;
    l63 = l62;
    s_i32_0 = ops::i32_load(vm, 0, l60, 0u32)?;
    s_i32_1 = ops::i32_load(vm, 0, l62, 0u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 15usize, s_i32_0, s_i32_1, host)?;
    l64 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, 12i32, host)?;
    l65 = s_i32_0;
    vm.memory_copy(0, 0, l65, l63, 12i32, host)?;
    ops::i32_store(vm, 0, l65, 0u32, l64)?;
    l66 = l65;
    vm.set_mapped_i32(g_map, 0usize, l2)?;
    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l66));
    }

    #[inline(never)]
    pub fn f_a574a8f2a425(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_a574a8f2a425_step(vm, dispatch, g_map, c_map, p0, p1, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_4bf560268e90(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
    let mut l0: i32 = 0i32;
    let mut l1: i64 = 0i64;
    let mut l2: i64 = 0i64;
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
    let mut l39: i64 = 0i64;
    let mut l40: i64 = 0i64;
    let mut l41: i32 = 0i32;
    let mut l42: i64 = 0i64;
    let mut l43: i64 = 0i64;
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
    let mut l54: i64 = 0i64;
    let mut l55: i64 = 0i64;
    let mut l56: i32 = 0i32;
    let mut l57: i64 = 0i64;
    let mut l58: i64 = 0i64;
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
    let mut l72: i64 = 0i64;
    let mut l73: i64 = 0i64;
    let mut l74: i32 = 0i32;
    let mut l75: i64 = 0i64;
    let mut l76: i64 = 0i64;
    let mut l77: i32 = 0i32;
    let mut l78: i64 = 0i64;
    let mut l79: i64 = 0i64;
    let mut l80: i32 = 0i32;
    let mut l81: i64 = 0i64;
    let mut l82: i64 = 0i64;
    let mut l83: i32 = 0i32;
    let mut l84: i64 = 0i64;
    let mut l85: i64 = 0i64;
    let mut l86: i32 = 0i32;
    let mut l87: i64 = 0i64;
    let mut l88: i64 = 0i64;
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
    let mut l99: i64 = 0i64;
    let mut l100: i64 = 0i64;
    let mut l101: i32 = 0i32;
    let mut l102: i64 = 0i64;
    let mut l103: i64 = 0i64;
    let mut l104: i32 = 0i32;
    let mut l105: i64 = 0i64;
    let mut l106: i64 = 0i64;
    let mut l107: i32 = 0i32;
    let mut l108: i64 = 0i64;
    let mut l109: i64 = 0i64;
    let mut l110: i32 = 0i32;
    let mut l111: i64 = 0i64;
    let mut l112: i64 = 0i64;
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
    let mut l135: i64 = 0i64;
    let mut l136: i64 = 0i64;
    let mut l137: i32 = 0i32;
    let mut l138: i64 = 0i64;
    let mut l139: i64 = 0i64;
    let mut l140: i32 = 0i32;
    let mut l141: i64 = 0i64;
    let mut l142: i64 = 0i64;
    let mut l143: i32 = 0i32;
    let mut l144: i64 = 0i64;
    let mut l145: i64 = 0i64;
    let mut l146: i32 = 0i32;
    let mut l147: i64 = 0i64;
    let mut l148: i64 = 0i64;
    let mut l149: i32 = 0i32;
    let mut l150: i64 = 0i64;
    let mut l151: i64 = 0i64;
    let mut l152: i32 = 0i32;
    let mut l153: i64 = 0i64;
    let mut l154: i64 = 0i64;
    let mut l155: i32 = 0i32;
    let mut l156: i64 = 0i64;
    let mut l157: i64 = 0i64;
    let mut l158: i32 = 0i32;
    let mut l159: i64 = 0i64;
    let mut l160: i64 = 0i64;
    let mut l161: i32 = 0i32;
    let mut l162: i64 = 0i64;
    let mut l163: i64 = 0i64;
    let mut l164: i32 = 0i32;
    let mut l165: i64 = 0i64;
    let mut l166: i64 = 0i64;
    let mut l167: i32 = 0i32;
    let mut l168: i64 = 0i64;
    let mut l169: i64 = 0i64;
    let mut l170: i32 = 0i32;
    let mut l171: i64 = 0i64;
    let mut l172: i64 = 0i64;
    let mut l173: i32 = 0i32;
    let mut l174: i64 = 0i64;
    let mut l175: i64 = 0i64;
    let mut l176: i32 = 0i32;
    let mut l177: i64 = 0i64;
    let mut l178: i64 = 0i64;
    let mut l179: i32 = 0i32;
    let mut l180: i64 = 0i64;
    let mut l181: i64 = 0i64;
    let mut l182: i32 = 0i32;
    let mut l183: i64 = 0i64;
    let mut l184: i64 = 0i64;
    let mut l185: i32 = 0i32;
    let mut l186: i64 = 0i64;
    let mut l187: i64 = 0i64;
    let mut l188: i32 = 0i32;
    let mut l189: i64 = 0i64;
    let mut l190: i64 = 0i64;
    let mut l191: i32 = 0i32;
    let mut l192: i64 = 0i64;
    let mut l193: i64 = 0i64;
    let mut l194: i32 = 0i32;
    let mut l195: i64 = 0i64;
    let mut l196: i64 = 0i64;
    let mut l197: i32 = 0i32;
    let mut l198: i64 = 0i64;
    let mut l199: i64 = 0i64;
    let mut l200: i32 = 0i32;
    let mut l201: i64 = 0i64;
    let mut l202: i64 = 0i64;
    let mut l203: i32 = 0i32;
    let mut l204: i64 = 0i64;
    let mut l205: i64 = 0i64;
    let mut l206: i32 = 0i32;
    let mut l207: i64 = 0i64;
    let mut l208: i64 = 0i64;
    let mut l209: i32 = 0i32;
    let mut l210: i64 = 0i64;
    let mut l211: i64 = 0i64;
    let mut l212: i32 = 0i32;
    let mut l213: i64 = 0i64;
    let mut l214: i64 = 0i64;
    let mut l215: i32 = 0i32;
    let mut l216: i64 = 0i64;
    let mut l217: i64 = 0i64;
    let mut l218: i32 = 0i32;
    let mut l219: i64 = 0i64;
    let mut l220: i64 = 0i64;
    let mut l221: i32 = 0i32;
    let mut l222: i64 = 0i64;
    let mut l223: i64 = 0i64;
    let mut l224: i32 = 0i32;
    let mut l225: i64 = 0i64;
    let mut l226: i64 = 0i64;
    let mut l227: i32 = 0i32;
    let mut l228: i64 = 0i64;
    let mut l229: i64 = 0i64;
    let mut l230: i32 = 0i32;
    let mut l231: i64 = 0i64;
    let mut l232: i64 = 0i64;
    let mut l233: i32 = 0i32;
    let mut l234: i64 = 0i64;
    let mut l235: i64 = 0i64;
    let mut l236: i32 = 0i32;
    let mut l237: i64 = 0i64;
    let mut l238: i64 = 0i64;
    let mut l239: i32 = 0i32;
    let mut l240: i64 = 0i64;
    let mut l241: i64 = 0i64;
    let mut l242: i32 = 0i32;
    let mut l243: i64 = 0i64;
    let mut l244: i64 = 0i64;
    let mut l245: i32 = 0i32;
    let mut l246: i64 = 0i64;
    let mut l247: i64 = 0i64;
    let mut l248: i32 = 0i32;
    let mut l249: i64 = 0i64;
    let mut l250: i64 = 0i64;
    let mut l251: i32 = 0i32;
    let mut l252: i64 = 0i64;
    let mut l253: i64 = 0i64;
    let mut l254: i32 = 0i32;
    let mut l255: i64 = 0i64;
    let mut l256: i64 = 0i64;
    let mut l257: i32 = 0i32;
    let mut l258: i64 = 0i64;
    let mut l259: i64 = 0i64;
    let mut l260: i32 = 0i32;
    let mut l261: i64 = 0i64;
    let mut l262: i64 = 0i64;
    let mut l263: i32 = 0i32;
    let mut l264: i64 = 0i64;
    let mut l265: i64 = 0i64;
    let mut l266: i32 = 0i32;
    let mut l267: i64 = 0i64;
    let mut l268: i64 = 0i64;
    let mut l269: i32 = 0i32;
    let mut l270: i64 = 0i64;
    let mut l271: i64 = 0i64;
    let mut l272: i32 = 0i32;
    let mut l273: i64 = 0i64;
    let mut l274: i64 = 0i64;
    let mut l275: i32 = 0i32;
    let mut l276: i64 = 0i64;
    let mut l277: i64 = 0i64;
    let mut l278: i32 = 0i32;
    let mut l279: i64 = 0i64;
    let mut l280: i64 = 0i64;
    let mut l281: i32 = 0i32;
    let mut l282: i64 = 0i64;
    let mut l283: i64 = 0i64;
    let mut l284: i32 = 0i32;
    let mut l285: i64 = 0i64;
    let mut l286: i64 = 0i64;
    let mut l287: i32 = 0i32;
    let mut l288: i64 = 0i64;
    let mut l289: i64 = 0i64;
    let mut l290: i32 = 0i32;
    let mut l291: i64 = 0i64;
    let mut l292: i64 = 0i64;
    let mut l293: i32 = 0i32;
    let mut l294: i64 = 0i64;
    let mut l295: i64 = 0i64;
    let mut l296: i32 = 0i32;
    let mut l297: i64 = 0i64;
    let mut l298: i64 = 0i64;
    let mut l299: i32 = 0i32;
    let mut l300: i64 = 0i64;
    let mut l301: i64 = 0i64;
    let mut l302: i32 = 0i32;
    let mut l303: i64 = 0i64;
    let mut l304: i64 = 0i64;
    let mut l305: i32 = 0i32;
    let mut l306: i64 = 0i64;
    let mut l307: i64 = 0i64;
    let mut l308: i32 = 0i32;
    let mut l309: i64 = 0i64;
    let mut l310: i64 = 0i64;
    let mut l311: i32 = 0i32;
    let mut l312: i64 = 0i64;
    let mut l313: i64 = 0i64;
    let mut l314: i32 = 0i32;
    let mut l315: i64 = 0i64;
    let mut l316: i64 = 0i64;
    let mut l317: i32 = 0i32;
    let mut l318: i64 = 0i64;
    let mut l319: i64 = 0i64;
    let mut l320: i32 = 0i32;
    let mut l321: i64 = 0i64;
    let mut l322: i64 = 0i64;
    let mut l323: i32 = 0i32;
    let mut l324: i64 = 0i64;
    let mut l325: i64 = 0i64;
    let mut l326: i32 = 0i32;
    let mut l327: i64 = 0i64;
    let mut l328: i64 = 0i64;
    let mut l329: i32 = 0i32;
    let mut l330: i64 = 0i64;
    let mut l331: i64 = 0i64;
    let mut l332: i32 = 0i32;
    let mut l333: i64 = 0i64;
    let mut l334: i64 = 0i64;
    let mut l335: i32 = 0i32;
    let mut l336: i64 = 0i64;
    let mut l337: i64 = 0i64;
    let mut l338: i32 = 0i32;
    let mut l339: i64 = 0i64;
    let mut l340: i64 = 0i64;
    let mut l341: i32 = 0i32;
    let mut l342: i64 = 0i64;
    let mut l343: i64 = 0i64;
    let mut l344: i32 = 0i32;
    let mut l345: i64 = 0i64;
    let mut l346: i64 = 0i64;
    let mut l347: i32 = 0i32;
    let mut l348: i64 = 0i64;
    let mut l349: i64 = 0i64;
    let mut l350: i32 = 0i32;
    let mut l351: i64 = 0i64;
    let mut l352: i64 = 0i64;
    let mut l353: i32 = 0i32;
    let mut l354: i64 = 0i64;
    let mut l355: i64 = 0i64;
    let mut l356: i32 = 0i32;
    let mut l357: i64 = 0i64;
    let mut l358: i64 = 0i64;
    let mut l359: i32 = 0i32;
    let mut l360: i64 = 0i64;
    let mut l361: i64 = 0i64;
    let mut l362: i32 = 0i32;
    let mut l363: i64 = 0i64;
    let mut l364: i64 = 0i64;
    let mut l365: i32 = 0i32;
    let mut l366: i64 = 0i64;
    let mut l367: i64 = 0i64;
    let mut l368: i32 = 0i32;
    let mut l369: i64 = 0i64;
    let mut l370: i64 = 0i64;
    let mut l371: i32 = 0i32;
    let mut l372: i64 = 0i64;
    let mut l373: i64 = 0i64;
    let mut l374: i32 = 0i32;
    let mut l375: i64 = 0i64;
    let mut l376: i64 = 0i64;
    let mut l377: i32 = 0i32;
    let mut l378: i64 = 0i64;
    let mut l379: i64 = 0i64;
    let mut l380: i32 = 0i32;
    let mut l381: i64 = 0i64;
    let mut l382: i64 = 0i64;
    let mut l383: i32 = 0i32;
    let mut l384: i64 = 0i64;
    let mut l385: i64 = 0i64;
    let mut l386: i32 = 0i32;
    let mut l387: i64 = 0i64;
    let mut l388: i64 = 0i64;
    let mut l389: i32 = 0i32;
    let mut l390: i64 = 0i64;
    let mut l391: i64 = 0i64;
    let mut l392: i32 = 0i32;
    let mut l393: i64 = 0i64;
    let mut l394: i64 = 0i64;
    let mut l395: i32 = 0i32;
    let mut l396: i64 = 0i64;
    let mut l397: i64 = 0i64;
    let mut l398: i32 = 0i32;
    let mut l399: i64 = 0i64;
    let mut l400: i64 = 0i64;
    let mut l401: i32 = 0i32;
    let mut l402: i64 = 0i64;
    let mut l403: i64 = 0i64;
    let mut l404: i32 = 0i32;
    let mut l405: i64 = 0i64;
    let mut l406: i64 = 0i64;
    let mut l407: i32 = 0i32;
    let mut l408: i64 = 0i64;
    let mut l409: i64 = 0i64;
    let mut l410: i32 = 0i32;
    let mut l411: i64 = 0i64;
    let mut l412: i64 = 0i64;
    let mut l413: i32 = 0i32;
    let mut l414: i64 = 0i64;
    let mut l415: i64 = 0i64;
    let mut l416: i32 = 0i32;
    let mut l417: i64 = 0i64;
    let mut l418: i64 = 0i64;
    let mut l419: i32 = 0i32;
    let mut l420: i64 = 0i64;
    let mut l421: i64 = 0i64;
    let mut l422: i32 = 0i32;
    let mut l423: i64 = 0i64;
    let mut l424: i64 = 0i64;
    let mut l425: i32 = 0i32;
    let mut l426: i64 = 0i64;
    let mut l427: i64 = 0i64;
    let mut l428: i32 = 0i32;
    let mut l429: i64 = 0i64;
    let mut l430: i64 = 0i64;
    let mut l431: i32 = 0i32;
    let mut l432: i64 = 0i64;
    let mut l433: i64 = 0i64;
    let mut l434: i32 = 0i32;
    let mut l435: i64 = 0i64;
    let mut l436: i64 = 0i64;
    let mut l437: i32 = 0i32;
    let mut l438: i64 = 0i64;
    let mut l439: i64 = 0i64;
    let mut l440: i32 = 0i32;
    let mut l441: i64 = 0i64;
    let mut l442: i64 = 0i64;
    let mut l443: i32 = 0i32;
    let mut l444: i64 = 0i64;
    let mut l445: i64 = 0i64;
    let mut l446: i32 = 0i32;
    let mut l447: i64 = 0i64;
    let mut l448: i64 = 0i64;
    let mut l449: i32 = 0i32;
    let mut l450: i64 = 0i64;
    let mut l451: i64 = 0i64;
    let mut l452: i32 = 0i32;
    let mut l453: i64 = 0i64;
    let mut l454: i64 = 0i64;
    let mut l455: i32 = 0i32;
    let mut l456: i64 = 0i64;
    let mut l457: i64 = 0i64;
    let mut l458: i32 = 0i32;
    let mut l459: i64 = 0i64;
    let mut l460: i64 = 0i64;
    let mut l461: i32 = 0i32;
    let mut l462: i64 = 0i64;
    let mut l463: i64 = 0i64;
    let mut l464: i32 = 0i32;
    let mut l465: i64 = 0i64;
    let mut l466: i64 = 0i64;
    let mut l467: i32 = 0i32;
    let mut l468: i64 = 0i64;
    let mut l469: i64 = 0i64;
    let mut l470: i32 = 0i32;
    let mut l471: i64 = 0i64;
    let mut l472: i64 = 0i64;
    let mut l473: i32 = 0i32;
    let mut l474: i64 = 0i64;
    let mut l475: i64 = 0i64;
    let mut l476: i32 = 0i32;
    let mut l477: i64 = 0i64;
    let mut l478: i64 = 0i64;
    let mut l479: i32 = 0i32;
    let mut l480: i64 = 0i64;
    let mut l481: i64 = 0i64;
    let mut l482: i32 = 0i32;
    let mut l483: i64 = 0i64;
    let mut l484: i64 = 0i64;
    let mut l485: i32 = 0i32;
    let mut l486: i64 = 0i64;
    let mut l487: i64 = 0i64;
    let mut l488: i32 = 0i32;
    let mut l489: i64 = 0i64;
    let mut l490: i64 = 0i64;
    let mut l491: i32 = 0i32;
    let mut l492: i64 = 0i64;
    let mut l493: i64 = 0i64;
    let mut l494: i32 = 0i32;
    let mut l495: i64 = 0i64;
    let mut l496: i64 = 0i64;
    let mut l497: i32 = 0i32;
    let mut l498: i64 = 0i64;
    let mut l499: i64 = 0i64;
    let mut l500: i32 = 0i32;
    let mut l501: i64 = 0i64;
    let mut l502: i64 = 0i64;
    let mut l503: i32 = 0i32;
    let mut l504: i64 = 0i64;
    let mut l505: i64 = 0i64;
    let mut l506: i32 = 0i32;
    let mut l507: i64 = 0i64;
    let mut l508: i64 = 0i64;
    let mut l509: i32 = 0i32;
    let mut l510: i64 = 0i64;
    let mut l511: i64 = 0i64;
    let mut l512: i32 = 0i32;
    let mut l513: i64 = 0i64;
    let mut l514: i64 = 0i64;
    let mut l515: i32 = 0i32;
    let mut l516: i64 = 0i64;
    let mut l517: i64 = 0i64;
    let mut l518: i32 = 0i32;
    let mut l519: i64 = 0i64;
    let mut l520: i64 = 0i64;
    let mut l521: i32 = 0i32;
    let mut l522: i64 = 0i64;
    let mut l523: i64 = 0i64;
    let mut l524: i32 = 0i32;
    let mut l525: i64 = 0i64;
    let mut l526: i64 = 0i64;
    let mut l527: i32 = 0i32;
    let mut l528: i64 = 0i64;
    let mut l529: i64 = 0i64;
    let mut l530: i32 = 0i32;
    let mut l531: i64 = 0i64;
    let mut l532: i64 = 0i64;
    let mut l533: i32 = 0i32;
    let mut l534: i64 = 0i64;
    let mut l535: i64 = 0i64;
    let mut l536: i32 = 0i32;
    let mut l537: i64 = 0i64;
    let mut l538: i64 = 0i64;
    let mut l539: i32 = 0i32;
    let mut l540: i64 = 0i64;
    let mut l541: i64 = 0i64;
    let mut l542: i32 = 0i32;
    let mut l543: i64 = 0i64;
    let mut l544: i64 = 0i64;
    let mut l545: i32 = 0i32;
    let mut l546: i64 = 0i64;
    let mut l547: i64 = 0i64;
    let mut l548: i32 = 0i32;
    let mut l549: i64 = 0i64;
    let mut l550: i64 = 0i64;
    let mut l551: i32 = 0i32;
    let mut l552: i64 = 0i64;
    let mut l553: i64 = 0i64;
    let mut l554: i32 = 0i32;
    let mut l555: i64 = 0i64;
    let mut l556: i64 = 0i64;
    let mut l557: i32 = 0i32;
    let mut l558: i64 = 0i64;
    let mut l559: i64 = 0i64;
    let mut l560: i32 = 0i32;
    let mut l561: i64 = 0i64;
    let mut l562: i64 = 0i64;
    let mut l563: i32 = 0i32;
    let mut l564: i64 = 0i64;
    let mut l565: i64 = 0i64;
    let mut l566: i32 = 0i32;
    let mut l567: i64 = 0i64;
    let mut l568: i64 = 0i64;
    let mut l569: i32 = 0i32;
    let mut l570: i64 = 0i64;
    let mut l571: i64 = 0i64;
    let mut l572: i32 = 0i32;
    let mut l573: i64 = 0i64;
    let mut l574: i64 = 0i64;
    let mut l575: i32 = 0i32;
    let mut l576: i64 = 0i64;
    let mut l577: i64 = 0i64;
    let mut l578: i32 = 0i32;
    let mut l579: i64 = 0i64;
    let mut l580: i64 = 0i64;
    let mut l581: i32 = 0i32;
    let mut l582: i64 = 0i64;
    let mut l583: i64 = 0i64;
    let mut l584: i32 = 0i32;
    let mut l585: i64 = 0i64;
    let mut l586: i64 = 0i64;
    let mut l587: i32 = 0i32;
    let mut l588: i64 = 0i64;
    let mut l589: i64 = 0i64;
    let mut l590: i32 = 0i32;
    let mut l591: i64 = 0i64;
    let mut l592: i64 = 0i64;
    let mut l593: i32 = 0i32;
    let mut l594: i64 = 0i64;
    let mut l595: i64 = 0i64;
    let mut l596: i32 = 0i32;
    let mut l597: i64 = 0i64;
    let mut l598: i64 = 0i64;
    let mut l599: i32 = 0i32;
    let mut l600: i64 = 0i64;
    let mut l601: i64 = 0i64;
    let mut l602: i32 = 0i32;
    let mut l603: i64 = 0i64;
    let mut l604: i64 = 0i64;
    let mut l605: i32 = 0i32;
    let mut l606: i64 = 0i64;
    let mut l607: i64 = 0i64;
    let mut l608: i32 = 0i32;
    let mut l609: i64 = 0i64;
    let mut l610: i64 = 0i64;
    let mut l611: i32 = 0i32;
    let mut l612: i64 = 0i64;
    let mut l613: i64 = 0i64;
    let mut l614: i32 = 0i32;
    let mut l615: i64 = 0i64;
    let mut l616: i64 = 0i64;
    let mut l617: i32 = 0i32;
    let mut l618: i64 = 0i64;
    let mut l619: i64 = 0i64;
    let mut l620: i32 = 0i32;
    let mut l621: i64 = 0i64;
    let mut l622: i64 = 0i64;
    let mut l623: i32 = 0i32;
    let mut l624: i64 = 0i64;
    let mut l625: i64 = 0i64;
    let mut l626: i32 = 0i32;
    let mut l627: i64 = 0i64;
    let mut l628: i64 = 0i64;
    let mut l629: i32 = 0i32;
    let mut l630: i64 = 0i64;
    let mut l631: i64 = 0i64;
    let mut l632: i32 = 0i32;
    let mut l633: i64 = 0i64;
    let mut l634: i64 = 0i64;
    let mut l635: i32 = 0i32;
    let mut l636: i64 = 0i64;
    let mut l637: i64 = 0i64;
    let mut l638: i32 = 0i32;
    let mut l639: i64 = 0i64;
    let mut l640: i64 = 0i64;
    let mut l641: i32 = 0i32;
    let mut l642: i64 = 0i64;
    let mut l643: i64 = 0i64;
    let mut l644: i32 = 0i32;
    let mut l645: i64 = 0i64;
    let mut l646: i64 = 0i64;
    let mut l647: i32 = 0i32;
    let mut l648: i64 = 0i64;
    let mut l649: i64 = 0i64;
    let mut l650: i32 = 0i32;
    let mut l651: i64 = 0i64;
    let mut l652: i64 = 0i64;
    let mut l653: i32 = 0i32;
    let mut l654: i64 = 0i64;
    let mut l655: i64 = 0i64;
    let mut l656: i32 = 0i32;
    let mut l657: i64 = 0i64;
    let mut l658: i64 = 0i64;
    let mut l659: i32 = 0i32;
    let mut l660: i64 = 0i64;
    let mut l661: i64 = 0i64;
    let mut l662: i32 = 0i32;
    let mut l663: i64 = 0i64;
    let mut l664: i64 = 0i64;
    let mut l665: i32 = 0i32;
    let mut l666: i64 = 0i64;
    let mut l667: i64 = 0i64;
    let mut l668: i32 = 0i32;
    let mut l669: i64 = 0i64;
    let mut l670: i64 = 0i64;
    let mut l671: i32 = 0i32;
    let mut l672: i64 = 0i64;
    let mut l673: i64 = 0i64;
    let mut l674: i32 = 0i32;
    let mut l675: i64 = 0i64;
    let mut l676: i64 = 0i64;
    let mut l677: i32 = 0i32;
    let mut l678: i64 = 0i64;
    let mut l679: i64 = 0i64;
    let mut l680: i32 = 0i32;
    let mut l681: i64 = 0i64;
    let mut l682: i64 = 0i64;
    let mut l683: i32 = 0i32;
    let mut l684: i64 = 0i64;
    let mut l685: i64 = 0i64;
    let mut l686: i32 = 0i32;
    let mut l687: i64 = 0i64;
    let mut l688: i64 = 0i64;
    let mut l689: i32 = 0i32;
    let mut l690: i64 = 0i64;
    let mut l691: i64 = 0i64;
    let mut l692: i32 = 0i32;
    let mut l693: i64 = 0i64;
    let mut l694: i64 = 0i64;
    let mut l695: i32 = 0i32;
    let mut l696: i64 = 0i64;
    let mut l697: i64 = 0i64;
    let mut l698: i32 = 0i32;
    let mut l699: i64 = 0i64;
    let mut l700: i64 = 0i64;
    let mut l701: i32 = 0i32;
    let mut l702: i64 = 0i64;
    let mut l703: i64 = 0i64;
    let mut l704: i32 = 0i32;
    let mut l705: i64 = 0i64;
    let mut l706: i64 = 0i64;
    let mut l707: i32 = 0i32;
    let mut l708: i64 = 0i64;
    let mut l709: i64 = 0i64;
    let mut l710: i32 = 0i32;
    let mut l711: i64 = 0i64;
    let mut l712: i64 = 0i64;
    let mut l713: i32 = 0i32;
    let mut l714: i64 = 0i64;
    let mut l715: i64 = 0i64;
    let mut l716: i32 = 0i32;
    let mut l717: i64 = 0i64;
    let mut l718: i64 = 0i64;
    let mut l719: i32 = 0i32;
    let mut l720: i64 = 0i64;
    let mut l721: i64 = 0i64;
    let mut l722: i32 = 0i32;
    let mut l723: i64 = 0i64;
    let mut l724: i64 = 0i64;
    let mut l725: i32 = 0i32;
    let mut l726: i64 = 0i64;
    let mut l727: i64 = 0i64;
    let mut l728: i32 = 0i32;
    let mut l729: i64 = 0i64;
    let mut l730: i64 = 0i64;
    let mut l731: i32 = 0i32;
    let mut l732: i64 = 0i64;
    let mut l733: i64 = 0i64;
    let mut l734: i32 = 0i32;
    let mut l735: i64 = 0i64;
    let mut l736: i64 = 0i64;
    let mut l737: i32 = 0i32;
    let mut l738: i64 = 0i64;
    let mut l739: i64 = 0i64;
    let mut l740: i32 = 0i32;
    let mut l741: i64 = 0i64;
    let mut l742: i64 = 0i64;
    let mut l743: i32 = 0i32;
    let mut l744: i64 = 0i64;
    let mut l745: i64 = 0i64;
    let mut l746: i32 = 0i32;
    let mut l747: i64 = 0i64;
    let mut l748: i64 = 0i64;
    let mut l749: i32 = 0i32;
    let mut l750: i64 = 0i64;
    let mut l751: i64 = 0i64;
    let mut l752: i32 = 0i32;
    let mut l753: i64 = 0i64;
    let mut l754: i64 = 0i64;
    let mut l755: i32 = 0i32;
    let mut l756: i64 = 0i64;
    let mut l757: i64 = 0i64;
    let mut l758: i32 = 0i32;
    let mut l759: i64 = 0i64;
    let mut l760: i64 = 0i64;
    let mut l761: i32 = 0i32;
    let mut l762: i64 = 0i64;
    let mut l763: i64 = 0i64;
    let mut l764: i32 = 0i32;
    let mut l765: i64 = 0i64;
    let mut l766: i64 = 0i64;
    let mut l767: i32 = 0i32;
    let mut l768: i64 = 0i64;
    let mut l769: i64 = 0i64;
    let mut l770: i32 = 0i32;
    let mut l771: i64 = 0i64;
    let mut l772: i64 = 0i64;
    let mut l773: i32 = 0i32;
    let mut l774: i64 = 0i64;
    let mut l775: i64 = 0i64;
    let mut l776: i32 = 0i32;
    let mut l777: i64 = 0i64;
    let mut l778: i64 = 0i64;
    let mut l779: i32 = 0i32;
    let mut l780: i64 = 0i64;
    let mut l781: i64 = 0i64;
    let mut l782: i32 = 0i32;
    let mut l783: i64 = 0i64;
    let mut l784: i64 = 0i64;
    let mut l785: i32 = 0i32;
    let mut l786: i64 = 0i64;
    let mut l787: i64 = 0i64;
    let mut l788: i32 = 0i32;
    let mut l789: i64 = 0i64;
    let mut l790: i64 = 0i64;
    let mut l791: i32 = 0i32;
    let mut l792: i64 = 0i64;
    let mut l793: i64 = 0i64;
    let mut l794: i32 = 0i32;
    let mut l795: i64 = 0i64;
    let mut l796: i64 = 0i64;
    let mut l797: i32 = 0i32;
    let mut l798: i64 = 0i64;
    let mut l799: i64 = 0i64;
    let mut l800: i32 = 0i32;
    let mut l801: i64 = 0i64;
    let mut l802: i64 = 0i64;
    let mut l803: i32 = 0i32;
    let mut l804: i64 = 0i64;
    let mut l805: i64 = 0i64;
    let mut l806: i32 = 0i32;
    let mut l807: i64 = 0i64;
    let mut l808: i64 = 0i64;
    let mut l809: i32 = 0i32;
    let mut l810: i64 = 0i64;
    let mut l811: i64 = 0i64;
    let mut l812: i32 = 0i32;
    let mut l813: i64 = 0i64;
    let mut l814: i64 = 0i64;
    let mut l815: i32 = 0i32;
    let mut l816: i64 = 0i64;
    let mut l817: i64 = 0i64;
    let mut l818: i32 = 0i32;
    let mut l819: i64 = 0i64;
    let mut l820: i64 = 0i64;
    let mut l821: i32 = 0i32;
    let mut l822: i64 = 0i64;
    let mut l823: i64 = 0i64;
    let mut l824: i32 = 0i32;
    let mut l825: i64 = 0i64;
    let mut l826: i64 = 0i64;
    let mut l827: i32 = 0i32;
    let mut l828: i64 = 0i64;
    let mut l829: i64 = 0i64;
    let mut l830: i32 = 0i32;
    let mut l831: i64 = 0i64;
    let mut l832: i64 = 0i64;
    let mut l833: i32 = 0i32;
    let mut l834: i64 = 0i64;
    let mut l835: i64 = 0i64;
    let mut l836: i32 = 0i32;
    let mut l837: i64 = 0i64;
    let mut l838: i64 = 0i64;
    let mut l839: i32 = 0i32;
    let mut l840: i64 = 0i64;
    let mut l841: i64 = 0i64;
    let mut l842: i32 = 0i32;
    let mut l843: i64 = 0i64;
    let mut l844: i64 = 0i64;
    let mut l845: i32 = 0i32;
    let mut l846: i64 = 0i64;
    let mut l847: i64 = 0i64;
    let mut l848: i32 = 0i32;
    let mut l849: i64 = 0i64;
    let mut l850: i64 = 0i64;
    let mut l851: i32 = 0i32;
    let mut l852: i64 = 0i64;
    let mut l853: i64 = 0i64;
    let mut l854: i32 = 0i32;
    let mut l855: i64 = 0i64;
    let mut l856: i64 = 0i64;
    let mut l857: i32 = 0i32;
    let mut l858: i64 = 0i64;
    let mut l859: i64 = 0i64;
    let mut l860: i32 = 0i32;
    let mut l861: i64 = 0i64;
    let mut l862: i64 = 0i64;
    let mut l863: i32 = 0i32;
    let mut l864: i64 = 0i64;
    let mut l865: i64 = 0i64;
    let mut l866: i32 = 0i32;
    let mut l867: i64 = 0i64;
    let mut l868: i64 = 0i64;
    let mut l869: i32 = 0i32;
    let mut l870: i64 = 0i64;
    let mut l871: i64 = 0i64;
    let mut l872: i32 = 0i32;
    let mut l873: i64 = 0i64;
    let mut l874: i64 = 0i64;
    let mut l875: i32 = 0i32;
    let mut l876: i64 = 0i64;
    let mut l877: i64 = 0i64;
    let mut l878: i32 = 0i32;
    let mut l879: i64 = 0i64;
    let mut l880: i64 = 0i64;
    let mut l881: i32 = 0i32;
    let mut l882: i64 = 0i64;
    let mut l883: i64 = 0i64;
    let mut l884: i32 = 0i32;
    let mut l885: i64 = 0i64;
    let mut l886: i64 = 0i64;
    let mut l887: i32 = 0i32;
    let mut l888: i64 = 0i64;
    let mut l889: i64 = 0i64;
    let mut l890: i32 = 0i32;
    let mut l891: i64 = 0i64;
    let mut l892: i64 = 0i64;
    let mut l893: i32 = 0i32;
    let mut l894: i64 = 0i64;
    let mut l895: i64 = 0i64;
    let mut l896: i32 = 0i32;
    let mut l897: i64 = 0i64;
    let mut l898: i64 = 0i64;
    let mut l899: i32 = 0i32;
    let mut l900: i64 = 0i64;
    let mut l901: i64 = 0i64;
    let mut l902: i32 = 0i32;
    let mut l903: i64 = 0i64;
    let mut l904: i64 = 0i64;
    let mut l905: i32 = 0i32;
    let mut l906: i64 = 0i64;
    let mut l907: i64 = 0i64;
    let mut l908: i32 = 0i32;
    let mut l909: i64 = 0i64;
    let mut l910: i64 = 0i64;
    let mut l911: i32 = 0i32;
    let mut l912: i64 = 0i64;
    let mut l913: i64 = 0i64;
    let mut l914: i32 = 0i32;
    let mut l915: i64 = 0i64;
    let mut l916: i64 = 0i64;
    let mut l917: i32 = 0i32;
    let mut l918: i64 = 0i64;
    let mut l919: i64 = 0i64;
    let mut l920: i32 = 0i32;
    let mut l921: i64 = 0i64;
    let mut l922: i64 = 0i64;
    let mut l923: i32 = 0i32;
    let mut l924: i64 = 0i64;
    let mut l925: i64 = 0i64;
    let mut l926: i32 = 0i32;
    let mut l927: i64 = 0i64;
    let mut l928: i64 = 0i64;
    let mut l929: i32 = 0i32;
    let mut l930: i64 = 0i64;
    let mut l931: i64 = 0i64;
    let mut l932: i32 = 0i32;
    let mut l933: i64 = 0i64;
    let mut l934: i64 = 0i64;
    let mut l935: i32 = 0i32;
    let mut l936: i64 = 0i64;
    let mut l937: i64 = 0i64;
    let mut l938: i32 = 0i32;
    let mut l939: i64 = 0i64;
    let mut l940: i64 = 0i64;
    let mut l941: i32 = 0i32;
    let mut l942: i64 = 0i64;
    let mut l943: i64 = 0i64;
    let mut l944: i32 = 0i32;
    let mut l945: i64 = 0i64;
    let mut l946: i64 = 0i64;
    let mut l947: i32 = 0i32;
    let mut l948: i64 = 0i64;
    let mut l949: i64 = 0i64;
    let mut l950: i32 = 0i32;
    let mut l951: i64 = 0i64;
    let mut l952: i64 = 0i64;
    let mut l953: i32 = 0i32;
    let mut l954: i64 = 0i64;
    let mut l955: i64 = 0i64;
    let mut l956: i32 = 0i32;
    let mut l957: i64 = 0i64;
    let mut l958: i64 = 0i64;
    let mut l959: i32 = 0i32;
    let mut l960: i64 = 0i64;
    let mut l961: i64 = 0i64;
    let mut l962: i32 = 0i32;
    let mut l963: i64 = 0i64;
    let mut l964: i64 = 0i64;
    let mut l965: i32 = 0i32;
    let mut l966: i64 = 0i64;
    let mut l967: i64 = 0i64;
    let mut l968: i32 = 0i32;
    let mut l969: i64 = 0i64;
    let mut l970: i64 = 0i64;
    let mut l971: i32 = 0i32;
    let mut l972: i64 = 0i64;
    let mut l973: i64 = 0i64;
    let mut l974: i32 = 0i32;
    let mut l975: i64 = 0i64;
    let mut l976: i64 = 0i64;
    let mut l977: i32 = 0i32;
    let mut l978: i64 = 0i64;
    let mut l979: i64 = 0i64;
    let mut l980: i32 = 0i32;
    let mut l981: i64 = 0i64;
    let mut l982: i64 = 0i64;
    let mut l983: i32 = 0i32;
    let mut l984: i64 = 0i64;
    let mut l985: i64 = 0i64;
    let mut l986: i32 = 0i32;
    let mut l987: i64 = 0i64;
    let mut l988: i64 = 0i64;
    let mut l989: i32 = 0i32;
    let mut l990: i64 = 0i64;
    let mut l991: i64 = 0i64;
    let mut l992: i32 = 0i32;
    let mut l993: i64 = 0i64;
    let mut l994: i64 = 0i64;
    let mut l995: i32 = 0i32;
    let mut l996: i64 = 0i64;
    let mut l997: i64 = 0i64;
    let mut l998: i32 = 0i32;
    let mut l999: i64 = 0i64;
    let mut l1000: i64 = 0i64;
    let mut l1001: i32 = 0i32;
    let mut l1002: i64 = 0i64;
    let mut l1003: i64 = 0i64;
    let mut l1004: i32 = 0i32;
    let mut l1005: i64 = 0i64;
    let mut l1006: i64 = 0i64;
    let mut l1007: i32 = 0i32;
    let mut l1008: i64 = 0i64;
    let mut l1009: i64 = 0i64;
    let mut l1010: i32 = 0i32;
    let mut l1011: i64 = 0i64;
    let mut l1012: i64 = 0i64;
    let mut l1013: i32 = 0i32;
    let mut l1014: i64 = 0i64;
    let mut l1015: i64 = 0i64;
    let mut l1016: i32 = 0i32;
    let mut l1017: i64 = 0i64;
    let mut l1018: i64 = 0i64;
    let mut l1019: i32 = 0i32;
    let mut l1020: i64 = 0i64;
    let mut l1021: i64 = 0i64;
    let mut l1022: i32 = 0i32;
    let mut l1023: i64 = 0i64;
    let mut l1024: i64 = 0i64;
    let mut l1025: i32 = 0i32;
    let mut l1026: i64 = 0i64;
    let mut l1027: i64 = 0i64;
    let mut l1028: i32 = 0i32;
    let mut l1029: i64 = 0i64;
    let mut l1030: i64 = 0i64;
    let mut l1031: i32 = 0i32;
    let mut l1032: i64 = 0i64;
    let mut l1033: i64 = 0i64;
    let mut l1034: i32 = 0i32;
    let mut l1035: i64 = 0i64;
    let mut l1036: i64 = 0i64;
    let mut l1037: i32 = 0i32;
    let mut l1038: i64 = 0i64;
    let mut l1039: i64 = 0i64;
    let mut l1040: i32 = 0i32;
    let mut l1041: i64 = 0i64;
    let mut l1042: i64 = 0i64;
    let mut l1043: i32 = 0i32;
    let mut l1044: i64 = 0i64;
    let mut l1045: i64 = 0i64;
    let mut l1046: i32 = 0i32;
    let mut l1047: i64 = 0i64;
    let mut l1048: i64 = 0i64;
    let mut l1049: i32 = 0i32;
    let mut l1050: i64 = 0i64;
    let mut l1051: i64 = 0i64;
    let mut l1052: i32 = 0i32;
    let mut l1053: i64 = 0i64;
    let mut l1054: i64 = 0i64;
    let mut l1055: i32 = 0i32;
    let mut l1056: i64 = 0i64;
    let mut l1057: i64 = 0i64;
    let mut l1058: i32 = 0i32;
    let mut l1059: i64 = 0i64;
    let mut l1060: i64 = 0i64;
    let mut l1061: i32 = 0i32;
    let mut l1062: i64 = 0i64;
    let mut l1063: i64 = 0i64;
    let mut l1064: i32 = 0i32;
    let mut l1065: i64 = 0i64;
    let mut l1066: i64 = 0i64;
    let mut l1067: i32 = 0i32;
    let mut l1068: i64 = 0i64;
    let mut l1069: i64 = 0i64;
    let mut l1070: i32 = 0i32;
    let mut l1071: i64 = 0i64;
    let mut l1072: i64 = 0i64;
    let mut l1073: i32 = 0i32;
    let mut l1074: i64 = 0i64;
    let mut l1075: i64 = 0i64;
    let mut l1076: i32 = 0i32;
    let mut l1077: i64 = 0i64;
    let mut l1078: i64 = 0i64;
    let mut l1079: i32 = 0i32;
    let mut l1080: i64 = 0i64;
    let mut l1081: i64 = 0i64;
    let mut l1082: i32 = 0i32;
    let mut l1083: i64 = 0i64;
    let mut l1084: i64 = 0i64;
    let mut l1085: i32 = 0i32;
    let mut l1086: i64 = 0i64;
    let mut l1087: i64 = 0i64;
    let mut l1088: i32 = 0i32;
    let mut l1089: i64 = 0i64;
    let mut l1090: i64 = 0i64;
    let mut l1091: i32 = 0i32;
    let mut l1092: i64 = 0i64;
    let mut l1093: i64 = 0i64;
    let mut l1094: i32 = 0i32;
    let mut l1095: i64 = 0i64;
    let mut l1096: i64 = 0i64;
    let mut l1097: i32 = 0i32;
    let mut l1098: i64 = 0i64;
    let mut l1099: i64 = 0i64;
    let mut l1100: i32 = 0i32;
    let mut l1101: i64 = 0i64;
    let mut l1102: i64 = 0i64;
    let mut l1103: i32 = 0i32;
    let mut l1104: i64 = 0i64;
    let mut l1105: i64 = 0i64;
    let mut l1106: i32 = 0i32;
    let mut l1107: i64 = 0i64;
    let mut l1108: i64 = 0i64;
    let mut l1109: i32 = 0i32;
    let mut l1110: i64 = 0i64;
    let mut l1111: i64 = 0i64;
    let mut l1112: i32 = 0i32;
    let mut l1113: i64 = 0i64;
    let mut l1114: i64 = 0i64;
    let mut l1115: i32 = 0i32;
    let mut l1116: i64 = 0i64;
    let mut l1117: i64 = 0i64;
    let mut l1118: i32 = 0i32;
    let mut l1119: i64 = 0i64;
    let mut l1120: i64 = 0i64;
    let mut l1121: i32 = 0i32;
    let mut l1122: i64 = 0i64;
    let mut l1123: i64 = 0i64;
    let mut l1124: i32 = 0i32;
    let mut l1125: i64 = 0i64;
    let mut l1126: i64 = 0i64;
    let mut l1127: i32 = 0i32;
    let mut l1128: i64 = 0i64;
    let mut l1129: i64 = 0i64;
    let mut l1130: i32 = 0i32;
    let mut l1131: i64 = 0i64;
    let mut l1132: i64 = 0i64;
    let mut l1133: i32 = 0i32;
    let mut l1134: i64 = 0i64;
    let mut l1135: i64 = 0i64;
    let mut l1136: i32 = 0i32;
    let mut l1137: i64 = 0i64;
    let mut l1138: i64 = 0i64;
    let mut l1139: i32 = 0i32;
    let mut l1140: i64 = 0i64;
    let mut l1141: i64 = 0i64;
    let mut l1142: i32 = 0i32;
    let mut l1143: i64 = 0i64;
    let mut l1144: i64 = 0i64;
    let mut l1145: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    'blk_1: {
        if s_i32_0 != 0 {
            return Ok(());
        }
    }
    vm.set_mapped_i32(g_map, 0usize, 1i32)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 1usize)?;
    l0 = s_i32_0;
    vm.set_mapped_i32(g_map, 2usize, 0i32)?;
    vm.set_mapped_i32(g_map, 3usize, 1i32)?;
    vm.set_mapped_i32(g_map, 4usize, 2i32)?;
    vm.set_mapped_i32(g_map, 5usize, 3i32)?;
    vm.set_mapped_i32(g_map, 6usize, 4i32)?;
    vm.set_mapped_i32(g_map, 7usize, 6i32)?;
    vm.set_mapped_i32(g_map, 8usize, 7i32)?;
    l1 = 0i64;
    l2 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l3 = s_i32_0;
    ops::i64_store(vm, 0, l3, 0u32, l1)?;
    ops::i64_store(vm, 0, l3, 8u32, l2)?;
    vm.set_mapped_i32(g_map, 9usize, l3)?;
    l4 = 1i64;
    l5 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l6 = s_i32_0;
    ops::i64_store(vm, 0, l6, 0u32, l4)?;
    ops::i64_store(vm, 0, l6, 8u32, l5)?;
    vm.set_mapped_i32(g_map, 10usize, l6)?;
    l7 = -1i64;
    l8 = -1i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l9 = s_i32_0;
    ops::i64_store(vm, 0, l9, 0u32, l7)?;
    ops::i64_store(vm, 0, l9, 8u32, l8)?;
    vm.set_mapped_i32(g_map, 11usize, l9)?;
    vm.set_mapped_i32(g_map, 12usize, 5i32)?;
    vm.set_mapped_i32(g_map, 13usize, 8i32)?;
    vm.set_mapped_i32(g_map, 14usize, 9i32)?;
    vm.set_mapped_i32(g_map, 15usize, 10i32)?;
    l10 = 0i64;
    l11 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l12 = s_i32_0;
    ops::i64_store(vm, 0, l12, 0u32, l10)?;
    ops::i64_store(vm, 0, l12, 8u32, l11)?;
    vm.set_mapped_i32(g_map, 16usize, l12)?;
    l13 = 1i64;
    l14 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l15 = s_i32_0;
    ops::i64_store(vm, 0, l15, 0u32, l13)?;
    ops::i64_store(vm, 0, l15, 8u32, l14)?;
    vm.set_mapped_i32(g_map, 17usize, l15)?;
    l16 = -1i64;
    l17 = -1i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l18 = s_i32_0;
    ops::i64_store(vm, 0, l18, 0u32, l16)?;
    ops::i64_store(vm, 0, l18, 8u32, l17)?;
    vm.set_mapped_i32(g_map, 18usize, l18)?;
    l19 = 0i64;
    l20 = i64::MIN;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l21 = s_i32_0;
    ops::i64_store(vm, 0, l21, 0u32, l19)?;
    ops::i64_store(vm, 0, l21, 8u32, l20)?;
    vm.set_mapped_i32(g_map, 19usize, l21)?;
    l22 = -1i64;
    l23 = 9223372036854775807i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l24 = s_i32_0;
    ops::i64_store(vm, 0, l24, 0u32, l22)?;
    ops::i64_store(vm, 0, l24, 8u32, l23)?;
    vm.set_mapped_i32(g_map, 20usize, l24)?;
    l25 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l26 = s_i32_0;
    ops::i32_store(vm, 0, l26, 0u32, ops::i32_add(l26, 16i32))?;
    ops::i32_store(vm, 0, l26, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l26, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l26, 12u32, 1i32)?;
    l27 = l26;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 8i32, host)?;
    l28 = s_i32_0;
    ops::i32_store8(vm, 0, l28, 0u32, l25)?;
    ops::i32_store(vm, 0, l28, 4u32, l27)?;
    vm.set_mapped_i32(g_map, 21usize, l28)?;
    l29 = 0i32;
    l30 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 20i32, host)?;
    l31 = s_i32_0;
    ops::i32_store(vm, 0, l31, 0u32, ops::i32_add(l31, 16i32))?;
    ops::i32_store(vm, 0, l31, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l31, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l31, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l31, 16u32, l30)?;
    l32 = l31;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 8i32, host)?;
    l33 = s_i32_0;
    ops::i32_store8(vm, 0, l33, 0u32, l29)?;
    ops::i32_store(vm, 0, l33, 4u32, l32)?;
    vm.set_mapped_i32(g_map, 22usize, l33)?;
    l34 = 1i32;
    l35 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 20i32, host)?;
    l36 = s_i32_0;
    ops::i32_store(vm, 0, l36, 0u32, ops::i32_add(l36, 16i32))?;
    ops::i32_store(vm, 0, l36, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l36, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l36, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l36, 16u32, l35)?;
    l37 = l36;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 8i32, host)?;
    l38 = s_i32_0;
    ops::i32_store8(vm, 0, l38, 0u32, l34)?;
    ops::i32_store(vm, 0, l38, 4u32, l37)?;
    vm.set_mapped_i32(g_map, 23usize, l38)?;
    vm.deduct_1(host)?;
    vm.set_mapped_i32(g_map, 24usize, -1i32)?;
    l39 = 1114116i64;
    l40 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l41 = s_i32_0;
    ops::i64_store(vm, 0, l41, 0u32, l39)?;
    ops::i64_store(vm, 0, l41, 8u32, l40)?;
    vm.set_mapped_i32(g_map, 25usize, l41)?;
    l42 = 1114118i64;
    l43 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l44 = s_i32_0;
    ops::i64_store(vm, 0, l44, 0u32, l42)?;
    ops::i64_store(vm, 0, l44, 8u32, l43)?;
    vm.set_mapped_i32(g_map, 26usize, l44)?;
    l45 = 1114119i64;
    l46 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l47 = s_i32_0;
    ops::i64_store(vm, 0, l47, 0u32, l45)?;
    ops::i64_store(vm, 0, l47, 8u32, l46)?;
    vm.set_mapped_i32(g_map, 27usize, l47)?;
    l48 = 1114122i64;
    l49 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l50 = s_i32_0;
    ops::i64_store(vm, 0, l50, 0u32, l48)?;
    ops::i64_store(vm, 0, l50, 8u32, l49)?;
    vm.set_mapped_i32(g_map, 28usize, l50)?;
    l51 = 1114123i64;
    l52 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l53 = s_i32_0;
    ops::i64_store(vm, 0, l53, 0u32, l51)?;
    ops::i64_store(vm, 0, l53, 8u32, l52)?;
    vm.set_mapped_i32(g_map, 29usize, l53)?;
    l54 = 1114239i64;
    l55 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l56 = s_i32_0;
    ops::i64_store(vm, 0, l56, 0u32, l54)?;
    ops::i64_store(vm, 0, l56, 8u32, l55)?;
    vm.set_mapped_i32(g_map, 30usize, l56)?;
    l57 = 1114302i64;
    l58 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l59 = s_i32_0;
    ops::i64_store(vm, 0, l59, 0u32, l57)?;
    ops::i64_store(vm, 0, l59, 8u32, l58)?;
    vm.set_mapped_i32(g_map, 31usize, l59)?;
    l60 = 1114303i64;
    l61 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l62 = s_i32_0;
    ops::i64_store(vm, 0, l62, 0u32, l60)?;
    ops::i64_store(vm, 0, l62, 8u32, l61)?;
    vm.set_mapped_i32(g_map, 32usize, l62)?;
    l63 = 1114304i64;
    l64 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l65 = s_i32_0;
    ops::i64_store(vm, 0, l65, 0u32, l63)?;
    ops::i64_store(vm, 0, l65, 8u32, l64)?;
    vm.set_mapped_i32(g_map, 33usize, l65)?;
    l66 = 1114307i64;
    l67 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l68 = s_i32_0;
    ops::i64_store(vm, 0, l68, 0u32, l66)?;
    ops::i64_store(vm, 0, l68, 8u32, l67)?;
    vm.set_mapped_i32(g_map, 34usize, l68)?;
    l69 = 1114315i64;
    l70 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l71 = s_i32_0;
    ops::i64_store(vm, 0, l71, 0u32, l69)?;
    ops::i64_store(vm, 0, l71, 8u32, l70)?;
    vm.set_mapped_i32(g_map, 35usize, l71)?;
    l72 = 1114316i64;
    l73 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l74 = s_i32_0;
    ops::i64_store(vm, 0, l74, 0u32, l72)?;
    ops::i64_store(vm, 0, l74, 8u32, l73)?;
    vm.set_mapped_i32(g_map, 36usize, l74)?;
    l75 = 1114318i64;
    l76 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l77 = s_i32_0;
    ops::i64_store(vm, 0, l77, 0u32, l75)?;
    ops::i64_store(vm, 0, l77, 8u32, l76)?;
    vm.set_mapped_i32(g_map, 37usize, l77)?;
    l78 = 1114319i64;
    l79 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l80 = s_i32_0;
    ops::i64_store(vm, 0, l80, 0u32, l78)?;
    ops::i64_store(vm, 0, l80, 8u32, l79)?;
    vm.set_mapped_i32(g_map, 38usize, l80)?;
    l81 = 1114347i64;
    l82 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l83 = s_i32_0;
    ops::i64_store(vm, 0, l83, 0u32, l81)?;
    ops::i64_store(vm, 0, l83, 8u32, l82)?;
    vm.set_mapped_i32(g_map, 39usize, l83)?;
    l84 = 1114348i64;
    l85 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l86 = s_i32_0;
    ops::i64_store(vm, 0, l86, 0u32, l84)?;
    ops::i64_store(vm, 0, l86, 8u32, l85)?;
    vm.set_mapped_i32(g_map, 40usize, l86)?;
    l87 = 1114358i64;
    l88 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l89 = s_i32_0;
    ops::i64_store(vm, 0, l89, 0u32, l87)?;
    ops::i64_store(vm, 0, l89, 8u32, l88)?;
    vm.set_mapped_i32(g_map, 41usize, l89)?;
    vm.deduct_1(host)?;
    l90 = 1114359i64;
    l91 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l92 = s_i32_0;
    ops::i64_store(vm, 0, l92, 0u32, l90)?;
    ops::i64_store(vm, 0, l92, 8u32, l91)?;
    vm.set_mapped_i32(g_map, 42usize, l92)?;
    l93 = 1114360i64;
    l94 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l95 = s_i32_0;
    ops::i64_store(vm, 0, l95, 0u32, l93)?;
    ops::i64_store(vm, 0, l95, 8u32, l94)?;
    vm.set_mapped_i32(g_map, 43usize, l95)?;
    l96 = 1114361i64;
    l97 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l98 = s_i32_0;
    ops::i64_store(vm, 0, l98, 0u32, l96)?;
    ops::i64_store(vm, 0, l98, 8u32, l97)?;
    vm.set_mapped_i32(g_map, 44usize, l98)?;
    l99 = 1114362i64;
    l100 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l101 = s_i32_0;
    ops::i64_store(vm, 0, l101, 0u32, l99)?;
    ops::i64_store(vm, 0, l101, 8u32, l100)?;
    vm.set_mapped_i32(g_map, 45usize, l101)?;
    l102 = 1114363i64;
    l103 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l104 = s_i32_0;
    ops::i64_store(vm, 0, l104, 0u32, l102)?;
    ops::i64_store(vm, 0, l104, 8u32, l103)?;
    vm.set_mapped_i32(g_map, 46usize, l104)?;
    l105 = 1114367i64;
    l106 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l107 = s_i32_0;
    ops::i64_store(vm, 0, l107, 0u32, l105)?;
    ops::i64_store(vm, 0, l107, 8u32, l106)?;
    vm.set_mapped_i32(g_map, 47usize, l107)?;
    l108 = 1114368i64;
    l109 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l110 = s_i32_0;
    ops::i64_store(vm, 0, l110, 0u32, l108)?;
    ops::i64_store(vm, 0, l110, 8u32, l109)?;
    vm.set_mapped_i32(g_map, 48usize, l110)?;
    l111 = 1114370i64;
    l112 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l113 = s_i32_0;
    ops::i64_store(vm, 0, l113, 0u32, l111)?;
    ops::i64_store(vm, 0, l113, 8u32, l112)?;
    vm.set_mapped_i32(g_map, 49usize, l113)?;
    l114 = 1114371i64;
    l115 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l116 = s_i32_0;
    ops::i64_store(vm, 0, l116, 0u32, l114)?;
    ops::i64_store(vm, 0, l116, 8u32, l115)?;
    vm.set_mapped_i32(g_map, 50usize, l116)?;
    l117 = 1114372i64;
    l118 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l119 = s_i32_0;
    ops::i64_store(vm, 0, l119, 0u32, l117)?;
    ops::i64_store(vm, 0, l119, 8u32, l118)?;
    vm.set_mapped_i32(g_map, 51usize, l119)?;
    l120 = 1114373i64;
    l121 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l122 = s_i32_0;
    ops::i64_store(vm, 0, l122, 0u32, l120)?;
    ops::i64_store(vm, 0, l122, 8u32, l121)?;
    vm.set_mapped_i32(g_map, 52usize, l122)?;
    l123 = 1114374i64;
    l124 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l125 = s_i32_0;
    ops::i64_store(vm, 0, l125, 0u32, l123)?;
    ops::i64_store(vm, 0, l125, 8u32, l124)?;
    vm.set_mapped_i32(g_map, 53usize, l125)?;
    l126 = 1114375i64;
    l127 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l128 = s_i32_0;
    ops::i64_store(vm, 0, l128, 0u32, l126)?;
    ops::i64_store(vm, 0, l128, 8u32, l127)?;
    vm.set_mapped_i32(g_map, 54usize, l128)?;
    l129 = 1114376i64;
    l130 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l131 = s_i32_0;
    ops::i64_store(vm, 0, l131, 0u32, l129)?;
    ops::i64_store(vm, 0, l131, 8u32, l130)?;
    vm.set_mapped_i32(g_map, 55usize, l131)?;
    l132 = 1114380i64;
    l133 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l134 = s_i32_0;
    ops::i64_store(vm, 0, l134, 0u32, l132)?;
    ops::i64_store(vm, 0, l134, 8u32, l133)?;
    vm.set_mapped_i32(g_map, 56usize, l134)?;
    l135 = 1114381i64;
    l136 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l137 = s_i32_0;
    ops::i64_store(vm, 0, l137, 0u32, l135)?;
    ops::i64_store(vm, 0, l137, 8u32, l136)?;
    vm.set_mapped_i32(g_map, 57usize, l137)?;
    l138 = 1114382i64;
    l139 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l140 = s_i32_0;
    ops::i64_store(vm, 0, l140, 0u32, l138)?;
    ops::i64_store(vm, 0, l140, 8u32, l139)?;
    vm.set_mapped_i32(g_map, 58usize, l140)?;
    vm.deduct_1(host)?;
    l141 = 1114383i64;
    l142 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l143 = s_i32_0;
    ops::i64_store(vm, 0, l143, 0u32, l141)?;
    ops::i64_store(vm, 0, l143, 8u32, l142)?;
    vm.set_mapped_i32(g_map, 59usize, l143)?;
    l144 = 1114386i64;
    l145 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l146 = s_i32_0;
    ops::i64_store(vm, 0, l146, 0u32, l144)?;
    ops::i64_store(vm, 0, l146, 8u32, l145)?;
    vm.set_mapped_i32(g_map, 60usize, l146)?;
    l147 = 1114387i64;
    l148 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l149 = s_i32_0;
    ops::i64_store(vm, 0, l149, 0u32, l147)?;
    ops::i64_store(vm, 0, l149, 8u32, l148)?;
    vm.set_mapped_i32(g_map, 61usize, l149)?;
    l150 = 1114388i64;
    l151 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l152 = s_i32_0;
    ops::i64_store(vm, 0, l152, 0u32, l150)?;
    ops::i64_store(vm, 0, l152, 8u32, l151)?;
    vm.set_mapped_i32(g_map, 62usize, l152)?;
    l153 = 1114390i64;
    l154 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l155 = s_i32_0;
    ops::i64_store(vm, 0, l155, 0u32, l153)?;
    ops::i64_store(vm, 0, l155, 8u32, l154)?;
    vm.set_mapped_i32(g_map, 63usize, l155)?;
    l156 = 1114391i64;
    l157 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l158 = s_i32_0;
    ops::i64_store(vm, 0, l158, 0u32, l156)?;
    ops::i64_store(vm, 0, l158, 8u32, l157)?;
    vm.set_mapped_i32(g_map, 64usize, l158)?;
    l159 = 1114392i64;
    l160 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l161 = s_i32_0;
    ops::i64_store(vm, 0, l161, 0u32, l159)?;
    ops::i64_store(vm, 0, l161, 8u32, l160)?;
    vm.set_mapped_i32(g_map, 65usize, l161)?;
    l162 = 1114408i64;
    l163 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l164 = s_i32_0;
    ops::i64_store(vm, 0, l164, 0u32, l162)?;
    ops::i64_store(vm, 0, l164, 8u32, l163)?;
    vm.set_mapped_i32(g_map, 66usize, l164)?;
    l165 = 1114410i64;
    l166 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l167 = s_i32_0;
    ops::i64_store(vm, 0, l167, 0u32, l165)?;
    ops::i64_store(vm, 0, l167, 8u32, l166)?;
    vm.set_mapped_i32(g_map, 67usize, l167)?;
    l168 = 1114411i64;
    l169 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l170 = s_i32_0;
    ops::i64_store(vm, 0, l170, 0u32, l168)?;
    ops::i64_store(vm, 0, l170, 8u32, l169)?;
    vm.set_mapped_i32(g_map, 68usize, l170)?;
    l171 = 1114412i64;
    l172 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l173 = s_i32_0;
    ops::i64_store(vm, 0, l173, 0u32, l171)?;
    ops::i64_store(vm, 0, l173, 8u32, l172)?;
    vm.set_mapped_i32(g_map, 69usize, l173)?;
    l174 = 1114413i64;
    l175 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l176 = s_i32_0;
    ops::i64_store(vm, 0, l176, 0u32, l174)?;
    ops::i64_store(vm, 0, l176, 8u32, l175)?;
    vm.set_mapped_i32(g_map, 70usize, l176)?;
    l177 = 1114414i64;
    l178 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l179 = s_i32_0;
    ops::i64_store(vm, 0, l179, 0u32, l177)?;
    ops::i64_store(vm, 0, l179, 8u32, l178)?;
    vm.set_mapped_i32(g_map, 71usize, l179)?;
    l180 = 1114415i64;
    l181 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l182 = s_i32_0;
    ops::i64_store(vm, 0, l182, 0u32, l180)?;
    ops::i64_store(vm, 0, l182, 8u32, l181)?;
    vm.set_mapped_i32(g_map, 72usize, l182)?;
    l183 = 1114418i64;
    l184 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l185 = s_i32_0;
    ops::i64_store(vm, 0, l185, 0u32, l183)?;
    ops::i64_store(vm, 0, l185, 8u32, l184)?;
    vm.set_mapped_i32(g_map, 73usize, l185)?;
    l186 = 1114420i64;
    l187 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l188 = s_i32_0;
    ops::i64_store(vm, 0, l188, 0u32, l186)?;
    ops::i64_store(vm, 0, l188, 8u32, l187)?;
    vm.set_mapped_i32(g_map, 74usize, l188)?;
    l189 = 1114422i64;
    l190 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l191 = s_i32_0;
    ops::i64_store(vm, 0, l191, 0u32, l189)?;
    ops::i64_store(vm, 0, l191, 8u32, l190)?;
    vm.set_mapped_i32(g_map, 75usize, l191)?;
    l192 = 1114423i64;
    vm.deduct_1(host)?;
    l193 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l194 = s_i32_0;
    ops::i64_store(vm, 0, l194, 0u32, l192)?;
    ops::i64_store(vm, 0, l194, 8u32, l193)?;
    vm.set_mapped_i32(g_map, 76usize, l194)?;
    l195 = 1114424i64;
    l196 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l197 = s_i32_0;
    ops::i64_store(vm, 0, l197, 0u32, l195)?;
    ops::i64_store(vm, 0, l197, 8u32, l196)?;
    vm.set_mapped_i32(g_map, 77usize, l197)?;
    l198 = 1114425i64;
    l199 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l200 = s_i32_0;
    ops::i64_store(vm, 0, l200, 0u32, l198)?;
    ops::i64_store(vm, 0, l200, 8u32, l199)?;
    vm.set_mapped_i32(g_map, 78usize, l200)?;
    l201 = 1114426i64;
    l202 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l203 = s_i32_0;
    ops::i64_store(vm, 0, l203, 0u32, l201)?;
    ops::i64_store(vm, 0, l203, 8u32, l202)?;
    vm.set_mapped_i32(g_map, 79usize, l203)?;
    l204 = 1114427i64;
    l205 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l206 = s_i32_0;
    ops::i64_store(vm, 0, l206, 0u32, l204)?;
    ops::i64_store(vm, 0, l206, 8u32, l205)?;
    vm.set_mapped_i32(g_map, 80usize, l206)?;
    l207 = 1114428i64;
    l208 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l209 = s_i32_0;
    ops::i64_store(vm, 0, l209, 0u32, l207)?;
    ops::i64_store(vm, 0, l209, 8u32, l208)?;
    vm.set_mapped_i32(g_map, 81usize, l209)?;
    l210 = 1114452i64;
    l211 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l212 = s_i32_0;
    ops::i64_store(vm, 0, l212, 0u32, l210)?;
    ops::i64_store(vm, 0, l212, 8u32, l211)?;
    vm.set_mapped_i32(g_map, 82usize, l212)?;
    l213 = 1114453i64;
    l214 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l215 = s_i32_0;
    ops::i64_store(vm, 0, l215, 0u32, l213)?;
    ops::i64_store(vm, 0, l215, 8u32, l214)?;
    vm.set_mapped_i32(g_map, 83usize, l215)?;
    l216 = 1114500i64;
    l217 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l218 = s_i32_0;
    ops::i64_store(vm, 0, l218, 0u32, l216)?;
    ops::i64_store(vm, 0, l218, 8u32, l217)?;
    vm.set_mapped_i32(g_map, 84usize, l218)?;
    l219 = 1114501i64;
    l220 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l221 = s_i32_0;
    ops::i64_store(vm, 0, l221, 0u32, l219)?;
    ops::i64_store(vm, 0, l221, 8u32, l220)?;
    vm.set_mapped_i32(g_map, 85usize, l221)?;
    l222 = 1114502i64;
    l223 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l224 = s_i32_0;
    ops::i64_store(vm, 0, l224, 0u32, l222)?;
    ops::i64_store(vm, 0, l224, 8u32, l223)?;
    vm.set_mapped_i32(g_map, 86usize, l224)?;
    l225 = 1114503i64;
    l226 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l227 = s_i32_0;
    ops::i64_store(vm, 0, l227, 0u32, l225)?;
    ops::i64_store(vm, 0, l227, 8u32, l226)?;
    vm.set_mapped_i32(g_map, 87usize, l227)?;
    l228 = 1114505i64;
    l229 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l230 = s_i32_0;
    ops::i64_store(vm, 0, l230, 0u32, l228)?;
    ops::i64_store(vm, 0, l230, 8u32, l229)?;
    vm.set_mapped_i32(g_map, 88usize, l230)?;
    l231 = 1114506i64;
    l232 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l233 = s_i32_0;
    ops::i64_store(vm, 0, l233, 0u32, l231)?;
    ops::i64_store(vm, 0, l233, 8u32, l232)?;
    vm.set_mapped_i32(g_map, 89usize, l233)?;
    l234 = 1114507i64;
    l235 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l236 = s_i32_0;
    ops::i64_store(vm, 0, l236, 0u32, l234)?;
    ops::i64_store(vm, 0, l236, 8u32, l235)?;
    vm.set_mapped_i32(g_map, 90usize, l236)?;
    l237 = 1114508i64;
    l238 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l239 = s_i32_0;
    ops::i64_store(vm, 0, l239, 0u32, l237)?;
    ops::i64_store(vm, 0, l239, 8u32, l238)?;
    vm.set_mapped_i32(g_map, 91usize, l239)?;
    l240 = 1114509i64;
    l241 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l242 = s_i32_0;
    ops::i64_store(vm, 0, l242, 0u32, l240)?;
    ops::i64_store(vm, 0, l242, 8u32, l241)?;
    vm.set_mapped_i32(g_map, 92usize, l242)?;
    l243 = 1114623i64;
    vm.deduct_1(host)?;
    l244 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l245 = s_i32_0;
    ops::i64_store(vm, 0, l245, 0u32, l243)?;
    ops::i64_store(vm, 0, l245, 8u32, l244)?;
    vm.set_mapped_i32(g_map, 93usize, l245)?;
    l246 = 1114624i64;
    l247 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l248 = s_i32_0;
    ops::i64_store(vm, 0, l248, 0u32, l246)?;
    ops::i64_store(vm, 0, l248, 8u32, l247)?;
    vm.set_mapped_i32(g_map, 94usize, l248)?;
    l249 = 1114625i64;
    l250 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l251 = s_i32_0;
    ops::i64_store(vm, 0, l251, 0u32, l249)?;
    ops::i64_store(vm, 0, l251, 8u32, l250)?;
    vm.set_mapped_i32(g_map, 95usize, l251)?;
    l252 = 1114626i64;
    l253 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l254 = s_i32_0;
    ops::i64_store(vm, 0, l254, 0u32, l252)?;
    ops::i64_store(vm, 0, l254, 8u32, l253)?;
    vm.set_mapped_i32(g_map, 96usize, l254)?;
    l255 = 1114627i64;
    l256 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l257 = s_i32_0;
    ops::i64_store(vm, 0, l257, 0u32, l255)?;
    ops::i64_store(vm, 0, l257, 8u32, l256)?;
    vm.set_mapped_i32(g_map, 97usize, l257)?;
    l258 = 1114628i64;
    l259 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l260 = s_i32_0;
    ops::i64_store(vm, 0, l260, 0u32, l258)?;
    ops::i64_store(vm, 0, l260, 8u32, l259)?;
    vm.set_mapped_i32(g_map, 98usize, l260)?;
    l261 = 1114629i64;
    l262 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l263 = s_i32_0;
    ops::i64_store(vm, 0, l263, 0u32, l261)?;
    ops::i64_store(vm, 0, l263, 8u32, l262)?;
    vm.set_mapped_i32(g_map, 99usize, l263)?;
    l264 = 1114630i64;
    l265 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l266 = s_i32_0;
    ops::i64_store(vm, 0, l266, 0u32, l264)?;
    ops::i64_store(vm, 0, l266, 8u32, l265)?;
    vm.set_mapped_i32(g_map, 100usize, l266)?;
    l267 = 1114647i64;
    l268 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l269 = s_i32_0;
    ops::i64_store(vm, 0, l269, 0u32, l267)?;
    ops::i64_store(vm, 0, l269, 8u32, l268)?;
    vm.set_mapped_i32(g_map, 101usize, l269)?;
    l270 = 1114651i64;
    l271 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l272 = s_i32_0;
    ops::i64_store(vm, 0, l272, 0u32, l270)?;
    ops::i64_store(vm, 0, l272, 8u32, l271)?;
    vm.set_mapped_i32(g_map, 102usize, l272)?;
    l273 = 1114652i64;
    l274 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l275 = s_i32_0;
    ops::i64_store(vm, 0, l275, 0u32, l273)?;
    ops::i64_store(vm, 0, l275, 8u32, l274)?;
    vm.set_mapped_i32(g_map, 103usize, l275)?;
    l276 = 1114653i64;
    l277 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l278 = s_i32_0;
    ops::i64_store(vm, 0, l278, 0u32, l276)?;
    ops::i64_store(vm, 0, l278, 8u32, l277)?;
    vm.set_mapped_i32(g_map, 104usize, l278)?;
    l279 = 1114654i64;
    l280 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l281 = s_i32_0;
    ops::i64_store(vm, 0, l281, 0u32, l279)?;
    ops::i64_store(vm, 0, l281, 8u32, l280)?;
    vm.set_mapped_i32(g_map, 105usize, l281)?;
    l282 = 1114655i64;
    l283 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l284 = s_i32_0;
    ops::i64_store(vm, 0, l284, 0u32, l282)?;
    ops::i64_store(vm, 0, l284, 8u32, l283)?;
    vm.set_mapped_i32(g_map, 106usize, l284)?;
    l285 = 1114656i64;
    l286 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l287 = s_i32_0;
    ops::i64_store(vm, 0, l287, 0u32, l285)?;
    ops::i64_store(vm, 0, l287, 8u32, l286)?;
    vm.set_mapped_i32(g_map, 107usize, l287)?;
    l288 = 1114657i64;
    l289 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l290 = s_i32_0;
    ops::i64_store(vm, 0, l290, 0u32, l288)?;
    ops::i64_store(vm, 0, l290, 8u32, l289)?;
    vm.set_mapped_i32(g_map, 108usize, l290)?;
    l291 = 1114658i64;
    l292 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l293 = s_i32_0;
    ops::i64_store(vm, 0, l293, 0u32, l291)?;
    ops::i64_store(vm, 0, l293, 8u32, l292)?;
    vm.set_mapped_i32(g_map, 109usize, l293)?;
    l294 = 1114659i64;
    l295 = 0i64;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l296 = s_i32_0;
    ops::i64_store(vm, 0, l296, 0u32, l294)?;
    ops::i64_store(vm, 0, l296, 8u32, l295)?;
    vm.set_mapped_i32(g_map, 110usize, l296)?;
    l297 = 1114660i64;
    l298 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l299 = s_i32_0;
    ops::i64_store(vm, 0, l299, 0u32, l297)?;
    ops::i64_store(vm, 0, l299, 8u32, l298)?;
    vm.set_mapped_i32(g_map, 111usize, l299)?;
    l300 = 1114661i64;
    l301 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l302 = s_i32_0;
    ops::i64_store(vm, 0, l302, 0u32, l300)?;
    ops::i64_store(vm, 0, l302, 8u32, l301)?;
    vm.set_mapped_i32(g_map, 112usize, l302)?;
    l303 = 1114662i64;
    l304 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l305 = s_i32_0;
    ops::i64_store(vm, 0, l305, 0u32, l303)?;
    ops::i64_store(vm, 0, l305, 8u32, l304)?;
    vm.set_mapped_i32(g_map, 113usize, l305)?;
    l306 = 1114663i64;
    l307 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l308 = s_i32_0;
    ops::i64_store(vm, 0, l308, 0u32, l306)?;
    ops::i64_store(vm, 0, l308, 8u32, l307)?;
    vm.set_mapped_i32(g_map, 114usize, l308)?;
    l309 = 1114664i64;
    l310 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l311 = s_i32_0;
    ops::i64_store(vm, 0, l311, 0u32, l309)?;
    ops::i64_store(vm, 0, l311, 8u32, l310)?;
    vm.set_mapped_i32(g_map, 115usize, l311)?;
    l312 = 1114665i64;
    l313 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l314 = s_i32_0;
    ops::i64_store(vm, 0, l314, 0u32, l312)?;
    ops::i64_store(vm, 0, l314, 8u32, l313)?;
    vm.set_mapped_i32(g_map, 116usize, l314)?;
    l315 = 1114666i64;
    l316 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l317 = s_i32_0;
    ops::i64_store(vm, 0, l317, 0u32, l315)?;
    ops::i64_store(vm, 0, l317, 8u32, l316)?;
    vm.set_mapped_i32(g_map, 117usize, l317)?;
    l318 = 1114667i64;
    l319 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l320 = s_i32_0;
    ops::i64_store(vm, 0, l320, 0u32, l318)?;
    ops::i64_store(vm, 0, l320, 8u32, l319)?;
    vm.set_mapped_i32(g_map, 118usize, l320)?;
    l321 = 1114668i64;
    l322 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l323 = s_i32_0;
    ops::i64_store(vm, 0, l323, 0u32, l321)?;
    ops::i64_store(vm, 0, l323, 8u32, l322)?;
    vm.set_mapped_i32(g_map, 119usize, l323)?;
    l324 = 1114669i64;
    l325 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l326 = s_i32_0;
    ops::i64_store(vm, 0, l326, 0u32, l324)?;
    ops::i64_store(vm, 0, l326, 8u32, l325)?;
    vm.set_mapped_i32(g_map, 120usize, l326)?;
    l327 = 1114670i64;
    l328 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l329 = s_i32_0;
    ops::i64_store(vm, 0, l329, 0u32, l327)?;
    ops::i64_store(vm, 0, l329, 8u32, l328)?;
    vm.set_mapped_i32(g_map, 121usize, l329)?;
    l330 = 1114671i64;
    l331 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l332 = s_i32_0;
    ops::i64_store(vm, 0, l332, 0u32, l330)?;
    ops::i64_store(vm, 0, l332, 8u32, l331)?;
    vm.set_mapped_i32(g_map, 122usize, l332)?;
    l333 = 1114672i64;
    l334 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l335 = s_i32_0;
    ops::i64_store(vm, 0, l335, 0u32, l333)?;
    ops::i64_store(vm, 0, l335, 8u32, l334)?;
    vm.set_mapped_i32(g_map, 123usize, l335)?;
    l336 = 1114673i64;
    l337 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l338 = s_i32_0;
    ops::i64_store(vm, 0, l338, 0u32, l336)?;
    ops::i64_store(vm, 0, l338, 8u32, l337)?;
    vm.set_mapped_i32(g_map, 124usize, l338)?;
    l339 = 1114677i64;
    l340 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l341 = s_i32_0;
    ops::i64_store(vm, 0, l341, 0u32, l339)?;
    ops::i64_store(vm, 0, l341, 8u32, l340)?;
    vm.set_mapped_i32(g_map, 125usize, l341)?;
    l342 = 1114678i64;
    l343 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l344 = s_i32_0;
    ops::i64_store(vm, 0, l344, 0u32, l342)?;
    ops::i64_store(vm, 0, l344, 8u32, l343)?;
    vm.set_mapped_i32(g_map, 126usize, l344)?;
    l345 = 1114679i64;
    l346 = 0i64;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l347 = s_i32_0;
    ops::i64_store(vm, 0, l347, 0u32, l345)?;
    ops::i64_store(vm, 0, l347, 8u32, l346)?;
    vm.set_mapped_i32(g_map, 127usize, l347)?;
    l348 = 1114680i64;
    l349 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l350 = s_i32_0;
    ops::i64_store(vm, 0, l350, 0u32, l348)?;
    ops::i64_store(vm, 0, l350, 8u32, l349)?;
    vm.set_mapped_i32(g_map, 128usize, l350)?;
    l351 = 1114681i64;
    l352 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l353 = s_i32_0;
    ops::i64_store(vm, 0, l353, 0u32, l351)?;
    ops::i64_store(vm, 0, l353, 8u32, l352)?;
    vm.set_mapped_i32(g_map, 129usize, l353)?;
    l354 = 1114682i64;
    l355 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l356 = s_i32_0;
    ops::i64_store(vm, 0, l356, 0u32, l354)?;
    ops::i64_store(vm, 0, l356, 8u32, l355)?;
    vm.set_mapped_i32(g_map, 130usize, l356)?;
    l357 = 1114683i64;
    l358 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l359 = s_i32_0;
    ops::i64_store(vm, 0, l359, 0u32, l357)?;
    ops::i64_store(vm, 0, l359, 8u32, l358)?;
    vm.set_mapped_i32(g_map, 131usize, l359)?;
    l360 = 1114684i64;
    l361 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l362 = s_i32_0;
    ops::i64_store(vm, 0, l362, 0u32, l360)?;
    ops::i64_store(vm, 0, l362, 8u32, l361)?;
    vm.set_mapped_i32(g_map, 132usize, l362)?;
    l363 = 1114685i64;
    l364 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l365 = s_i32_0;
    ops::i64_store(vm, 0, l365, 0u32, l363)?;
    ops::i64_store(vm, 0, l365, 8u32, l364)?;
    vm.set_mapped_i32(g_map, 133usize, l365)?;
    l366 = 1114686i64;
    l367 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l368 = s_i32_0;
    ops::i64_store(vm, 0, l368, 0u32, l366)?;
    ops::i64_store(vm, 0, l368, 8u32, l367)?;
    vm.set_mapped_i32(g_map, 134usize, l368)?;
    l369 = 1114687i64;
    l370 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l371 = s_i32_0;
    ops::i64_store(vm, 0, l371, 0u32, l369)?;
    ops::i64_store(vm, 0, l371, 8u32, l370)?;
    vm.set_mapped_i32(g_map, 135usize, l371)?;
    l372 = 1114688i64;
    l373 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l374 = s_i32_0;
    ops::i64_store(vm, 0, l374, 0u32, l372)?;
    ops::i64_store(vm, 0, l374, 8u32, l373)?;
    vm.set_mapped_i32(g_map, 136usize, l374)?;
    l375 = 1114689i64;
    l376 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l377 = s_i32_0;
    ops::i64_store(vm, 0, l377, 0u32, l375)?;
    ops::i64_store(vm, 0, l377, 8u32, l376)?;
    vm.set_mapped_i32(g_map, 137usize, l377)?;
    l378 = 1114690i64;
    l379 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l380 = s_i32_0;
    ops::i64_store(vm, 0, l380, 0u32, l378)?;
    ops::i64_store(vm, 0, l380, 8u32, l379)?;
    vm.set_mapped_i32(g_map, 138usize, l380)?;
    l381 = 1114691i64;
    l382 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l383 = s_i32_0;
    ops::i64_store(vm, 0, l383, 0u32, l381)?;
    ops::i64_store(vm, 0, l383, 8u32, l382)?;
    vm.set_mapped_i32(g_map, 139usize, l383)?;
    l384 = 1114692i64;
    l385 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l386 = s_i32_0;
    ops::i64_store(vm, 0, l386, 0u32, l384)?;
    ops::i64_store(vm, 0, l386, 8u32, l385)?;
    vm.set_mapped_i32(g_map, 140usize, l386)?;
    l387 = 1114693i64;
    l388 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l389 = s_i32_0;
    ops::i64_store(vm, 0, l389, 0u32, l387)?;
    ops::i64_store(vm, 0, l389, 8u32, l388)?;
    vm.set_mapped_i32(g_map, 141usize, l389)?;
    l390 = 1114694i64;
    l391 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l392 = s_i32_0;
    ops::i64_store(vm, 0, l392, 0u32, l390)?;
    ops::i64_store(vm, 0, l392, 8u32, l391)?;
    vm.set_mapped_i32(g_map, 142usize, l392)?;
    l393 = 1114695i64;
    l394 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l395 = s_i32_0;
    ops::i64_store(vm, 0, l395, 0u32, l393)?;
    ops::i64_store(vm, 0, l395, 8u32, l394)?;
    vm.set_mapped_i32(g_map, 143usize, l395)?;
    l396 = 1114696i64;
    l397 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    vm.deduct_1(host)?;
    l398 = s_i32_0;
    ops::i64_store(vm, 0, l398, 0u32, l396)?;
    ops::i64_store(vm, 0, l398, 8u32, l397)?;
    vm.set_mapped_i32(g_map, 144usize, l398)?;
    l399 = 1114697i64;
    l400 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l401 = s_i32_0;
    ops::i64_store(vm, 0, l401, 0u32, l399)?;
    ops::i64_store(vm, 0, l401, 8u32, l400)?;
    vm.set_mapped_i32(g_map, 145usize, l401)?;
    l402 = 1114698i64;
    l403 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l404 = s_i32_0;
    ops::i64_store(vm, 0, l404, 0u32, l402)?;
    ops::i64_store(vm, 0, l404, 8u32, l403)?;
    vm.set_mapped_i32(g_map, 146usize, l404)?;
    l405 = 1114699i64;
    l406 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l407 = s_i32_0;
    ops::i64_store(vm, 0, l407, 0u32, l405)?;
    ops::i64_store(vm, 0, l407, 8u32, l406)?;
    vm.set_mapped_i32(g_map, 147usize, l407)?;
    l408 = 1114700i64;
    l409 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l410 = s_i32_0;
    ops::i64_store(vm, 0, l410, 0u32, l408)?;
    ops::i64_store(vm, 0, l410, 8u32, l409)?;
    vm.set_mapped_i32(g_map, 148usize, l410)?;
    l411 = 1114701i64;
    l412 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l413 = s_i32_0;
    ops::i64_store(vm, 0, l413, 0u32, l411)?;
    ops::i64_store(vm, 0, l413, 8u32, l412)?;
    vm.set_mapped_i32(g_map, 149usize, l413)?;
    l414 = 1114702i64;
    l415 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l416 = s_i32_0;
    ops::i64_store(vm, 0, l416, 0u32, l414)?;
    ops::i64_store(vm, 0, l416, 8u32, l415)?;
    vm.set_mapped_i32(g_map, 150usize, l416)?;
    l417 = 1114703i64;
    l418 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l419 = s_i32_0;
    ops::i64_store(vm, 0, l419, 0u32, l417)?;
    ops::i64_store(vm, 0, l419, 8u32, l418)?;
    vm.set_mapped_i32(g_map, 151usize, l419)?;
    l420 = 1114704i64;
    l421 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l422 = s_i32_0;
    ops::i64_store(vm, 0, l422, 0u32, l420)?;
    ops::i64_store(vm, 0, l422, 8u32, l421)?;
    vm.set_mapped_i32(g_map, 152usize, l422)?;
    l423 = 1114705i64;
    l424 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l425 = s_i32_0;
    ops::i64_store(vm, 0, l425, 0u32, l423)?;
    ops::i64_store(vm, 0, l425, 8u32, l424)?;
    vm.set_mapped_i32(g_map, 153usize, l425)?;
    l426 = 1114706i64;
    l427 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l428 = s_i32_0;
    ops::i64_store(vm, 0, l428, 0u32, l426)?;
    ops::i64_store(vm, 0, l428, 8u32, l427)?;
    vm.set_mapped_i32(g_map, 154usize, l428)?;
    l429 = 1114707i64;
    l430 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l431 = s_i32_0;
    ops::i64_store(vm, 0, l431, 0u32, l429)?;
    ops::i64_store(vm, 0, l431, 8u32, l430)?;
    vm.set_mapped_i32(g_map, 155usize, l431)?;
    l432 = 1114708i64;
    l433 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l434 = s_i32_0;
    ops::i64_store(vm, 0, l434, 0u32, l432)?;
    ops::i64_store(vm, 0, l434, 8u32, l433)?;
    vm.set_mapped_i32(g_map, 156usize, l434)?;
    l435 = 1114709i64;
    l436 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l437 = s_i32_0;
    ops::i64_store(vm, 0, l437, 0u32, l435)?;
    ops::i64_store(vm, 0, l437, 8u32, l436)?;
    vm.set_mapped_i32(g_map, 157usize, l437)?;
    l438 = 1114710i64;
    l439 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l440 = s_i32_0;
    ops::i64_store(vm, 0, l440, 0u32, l438)?;
    ops::i64_store(vm, 0, l440, 8u32, l439)?;
    vm.set_mapped_i32(g_map, 158usize, l440)?;
    l441 = 1114711i64;
    l442 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l443 = s_i32_0;
    ops::i64_store(vm, 0, l443, 0u32, l441)?;
    ops::i64_store(vm, 0, l443, 8u32, l442)?;
    vm.set_mapped_i32(g_map, 159usize, l443)?;
    l444 = 1114712i64;
    l445 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l446 = s_i32_0;
    ops::i64_store(vm, 0, l446, 0u32, l444)?;
    ops::i64_store(vm, 0, l446, 8u32, l445)?;
    vm.set_mapped_i32(g_map, 160usize, l446)?;
    l447 = 1114713i64;
    l448 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l449 = s_i32_0;
    vm.deduct_1(host)?;
    ops::i64_store(vm, 0, l449, 0u32, l447)?;
    ops::i64_store(vm, 0, l449, 8u32, l448)?;
    vm.set_mapped_i32(g_map, 161usize, l449)?;
    l450 = 1114714i64;
    l451 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l452 = s_i32_0;
    ops::i64_store(vm, 0, l452, 0u32, l450)?;
    ops::i64_store(vm, 0, l452, 8u32, l451)?;
    vm.set_mapped_i32(g_map, 162usize, l452)?;
    l453 = 1114715i64;
    l454 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l455 = s_i32_0;
    ops::i64_store(vm, 0, l455, 0u32, l453)?;
    ops::i64_store(vm, 0, l455, 8u32, l454)?;
    vm.set_mapped_i32(g_map, 163usize, l455)?;
    l456 = 1114716i64;
    l457 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l458 = s_i32_0;
    ops::i64_store(vm, 0, l458, 0u32, l456)?;
    ops::i64_store(vm, 0, l458, 8u32, l457)?;
    vm.set_mapped_i32(g_map, 164usize, l458)?;
    l459 = 1114717i64;
    l460 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l461 = s_i32_0;
    ops::i64_store(vm, 0, l461, 0u32, l459)?;
    ops::i64_store(vm, 0, l461, 8u32, l460)?;
    vm.set_mapped_i32(g_map, 165usize, l461)?;
    l462 = 1114718i64;
    l463 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l464 = s_i32_0;
    ops::i64_store(vm, 0, l464, 0u32, l462)?;
    ops::i64_store(vm, 0, l464, 8u32, l463)?;
    vm.set_mapped_i32(g_map, 166usize, l464)?;
    l465 = 1114719i64;
    l466 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l467 = s_i32_0;
    ops::i64_store(vm, 0, l467, 0u32, l465)?;
    ops::i64_store(vm, 0, l467, 8u32, l466)?;
    vm.set_mapped_i32(g_map, 167usize, l467)?;
    l468 = 1114720i64;
    l469 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l470 = s_i32_0;
    ops::i64_store(vm, 0, l470, 0u32, l468)?;
    ops::i64_store(vm, 0, l470, 8u32, l469)?;
    vm.set_mapped_i32(g_map, 168usize, l470)?;
    l471 = 1114721i64;
    l472 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l473 = s_i32_0;
    ops::i64_store(vm, 0, l473, 0u32, l471)?;
    ops::i64_store(vm, 0, l473, 8u32, l472)?;
    vm.set_mapped_i32(g_map, 169usize, l473)?;
    l474 = 1114722i64;
    l475 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l476 = s_i32_0;
    ops::i64_store(vm, 0, l476, 0u32, l474)?;
    ops::i64_store(vm, 0, l476, 8u32, l475)?;
    vm.set_mapped_i32(g_map, 170usize, l476)?;
    l477 = 1114723i64;
    l478 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l479 = s_i32_0;
    ops::i64_store(vm, 0, l479, 0u32, l477)?;
    ops::i64_store(vm, 0, l479, 8u32, l478)?;
    vm.set_mapped_i32(g_map, 171usize, l479)?;
    l480 = 1114724i64;
    l481 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l482 = s_i32_0;
    ops::i64_store(vm, 0, l482, 0u32, l480)?;
    ops::i64_store(vm, 0, l482, 8u32, l481)?;
    vm.set_mapped_i32(g_map, 172usize, l482)?;
    l483 = 1114725i64;
    l484 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l485 = s_i32_0;
    ops::i64_store(vm, 0, l485, 0u32, l483)?;
    ops::i64_store(vm, 0, l485, 8u32, l484)?;
    vm.set_mapped_i32(g_map, 173usize, l485)?;
    l486 = 1114726i64;
    l487 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l488 = s_i32_0;
    ops::i64_store(vm, 0, l488, 0u32, l486)?;
    ops::i64_store(vm, 0, l488, 8u32, l487)?;
    vm.set_mapped_i32(g_map, 174usize, l488)?;
    l489 = 1114727i64;
    l490 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l491 = s_i32_0;
    ops::i64_store(vm, 0, l491, 0u32, l489)?;
    ops::i64_store(vm, 0, l491, 8u32, l490)?;
    vm.set_mapped_i32(g_map, 175usize, l491)?;
    l492 = 1114728i64;
    l493 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l494 = s_i32_0;
    ops::i64_store(vm, 0, l494, 0u32, l492)?;
    ops::i64_store(vm, 0, l494, 8u32, l493)?;
    vm.set_mapped_i32(g_map, 176usize, l494)?;
    l495 = 1114729i64;
    l496 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l497 = s_i32_0;
    ops::i64_store(vm, 0, l497, 0u32, l495)?;
    ops::i64_store(vm, 0, l497, 8u32, l496)?;
    vm.set_mapped_i32(g_map, 177usize, l497)?;
    l498 = 1114730i64;
    l499 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l500 = s_i32_0;
    vm.deduct_1(host)?;
    ops::i64_store(vm, 0, l500, 0u32, l498)?;
    ops::i64_store(vm, 0, l500, 8u32, l499)?;
    vm.set_mapped_i32(g_map, 178usize, l500)?;
    l501 = 1114731i64;
    l502 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l503 = s_i32_0;
    ops::i64_store(vm, 0, l503, 0u32, l501)?;
    ops::i64_store(vm, 0, l503, 8u32, l502)?;
    vm.set_mapped_i32(g_map, 179usize, l503)?;
    l504 = 1114732i64;
    l505 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l506 = s_i32_0;
    ops::i64_store(vm, 0, l506, 0u32, l504)?;
    ops::i64_store(vm, 0, l506, 8u32, l505)?;
    vm.set_mapped_i32(g_map, 180usize, l506)?;
    l507 = 1114733i64;
    l508 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l509 = s_i32_0;
    ops::i64_store(vm, 0, l509, 0u32, l507)?;
    ops::i64_store(vm, 0, l509, 8u32, l508)?;
    vm.set_mapped_i32(g_map, 181usize, l509)?;
    l510 = 1114734i64;
    l511 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l512 = s_i32_0;
    ops::i64_store(vm, 0, l512, 0u32, l510)?;
    ops::i64_store(vm, 0, l512, 8u32, l511)?;
    vm.set_mapped_i32(g_map, 182usize, l512)?;
    l513 = 1114735i64;
    l514 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l515 = s_i32_0;
    ops::i64_store(vm, 0, l515, 0u32, l513)?;
    ops::i64_store(vm, 0, l515, 8u32, l514)?;
    vm.set_mapped_i32(g_map, 183usize, l515)?;
    l516 = 1114736i64;
    l517 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l518 = s_i32_0;
    ops::i64_store(vm, 0, l518, 0u32, l516)?;
    ops::i64_store(vm, 0, l518, 8u32, l517)?;
    vm.set_mapped_i32(g_map, 184usize, l518)?;
    l519 = 1114737i64;
    l520 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l521 = s_i32_0;
    ops::i64_store(vm, 0, l521, 0u32, l519)?;
    ops::i64_store(vm, 0, l521, 8u32, l520)?;
    vm.set_mapped_i32(g_map, 185usize, l521)?;
    l522 = 1114738i64;
    l523 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l524 = s_i32_0;
    ops::i64_store(vm, 0, l524, 0u32, l522)?;
    ops::i64_store(vm, 0, l524, 8u32, l523)?;
    vm.set_mapped_i32(g_map, 186usize, l524)?;
    l525 = 1114739i64;
    l526 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l527 = s_i32_0;
    ops::i64_store(vm, 0, l527, 0u32, l525)?;
    ops::i64_store(vm, 0, l527, 8u32, l526)?;
    vm.set_mapped_i32(g_map, 187usize, l527)?;
    l528 = 1114740i64;
    l529 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l530 = s_i32_0;
    ops::i64_store(vm, 0, l530, 0u32, l528)?;
    ops::i64_store(vm, 0, l530, 8u32, l529)?;
    vm.set_mapped_i32(g_map, 188usize, l530)?;
    l531 = 1114741i64;
    l532 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l533 = s_i32_0;
    ops::i64_store(vm, 0, l533, 0u32, l531)?;
    ops::i64_store(vm, 0, l533, 8u32, l532)?;
    vm.set_mapped_i32(g_map, 189usize, l533)?;
    l534 = 1114742i64;
    l535 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l536 = s_i32_0;
    ops::i64_store(vm, 0, l536, 0u32, l534)?;
    ops::i64_store(vm, 0, l536, 8u32, l535)?;
    vm.set_mapped_i32(g_map, 190usize, l536)?;
    l537 = 1114743i64;
    l538 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l539 = s_i32_0;
    ops::i64_store(vm, 0, l539, 0u32, l537)?;
    ops::i64_store(vm, 0, l539, 8u32, l538)?;
    vm.set_mapped_i32(g_map, 191usize, l539)?;
    l540 = 1114744i64;
    l541 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l542 = s_i32_0;
    ops::i64_store(vm, 0, l542, 0u32, l540)?;
    ops::i64_store(vm, 0, l542, 8u32, l541)?;
    vm.set_mapped_i32(g_map, 192usize, l542)?;
    l543 = 1114745i64;
    l544 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l545 = s_i32_0;
    ops::i64_store(vm, 0, l545, 0u32, l543)?;
    ops::i64_store(vm, 0, l545, 8u32, l544)?;
    vm.set_mapped_i32(g_map, 193usize, l545)?;
    l546 = 1114746i64;
    l547 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l548 = s_i32_0;
    ops::i64_store(vm, 0, l548, 0u32, l546)?;
    ops::i64_store(vm, 0, l548, 8u32, l547)?;
    vm.set_mapped_i32(g_map, 194usize, l548)?;
    l549 = 1114747i64;
    l550 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l551 = s_i32_0;
    vm.deduct_1(host)?;
    ops::i64_store(vm, 0, l551, 0u32, l549)?;
    ops::i64_store(vm, 0, l551, 8u32, l550)?;
    vm.set_mapped_i32(g_map, 195usize, l551)?;
    l552 = 1114748i64;
    l553 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l554 = s_i32_0;
    ops::i64_store(vm, 0, l554, 0u32, l552)?;
    ops::i64_store(vm, 0, l554, 8u32, l553)?;
    vm.set_mapped_i32(g_map, 196usize, l554)?;
    l555 = 1114749i64;
    l556 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l557 = s_i32_0;
    ops::i64_store(vm, 0, l557, 0u32, l555)?;
    ops::i64_store(vm, 0, l557, 8u32, l556)?;
    vm.set_mapped_i32(g_map, 197usize, l557)?;
    l558 = 1114750i64;
    l559 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l560 = s_i32_0;
    ops::i64_store(vm, 0, l560, 0u32, l558)?;
    ops::i64_store(vm, 0, l560, 8u32, l559)?;
    vm.set_mapped_i32(g_map, 198usize, l560)?;
    l561 = 1114751i64;
    l562 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l563 = s_i32_0;
    ops::i64_store(vm, 0, l563, 0u32, l561)?;
    ops::i64_store(vm, 0, l563, 8u32, l562)?;
    vm.set_mapped_i32(g_map, 199usize, l563)?;
    l564 = 1114752i64;
    l565 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l566 = s_i32_0;
    ops::i64_store(vm, 0, l566, 0u32, l564)?;
    ops::i64_store(vm, 0, l566, 8u32, l565)?;
    vm.set_mapped_i32(g_map, 200usize, l566)?;
    l567 = 1114753i64;
    l568 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l569 = s_i32_0;
    ops::i64_store(vm, 0, l569, 0u32, l567)?;
    ops::i64_store(vm, 0, l569, 8u32, l568)?;
    vm.set_mapped_i32(g_map, 201usize, l569)?;
    l570 = 1114754i64;
    l571 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l572 = s_i32_0;
    ops::i64_store(vm, 0, l572, 0u32, l570)?;
    ops::i64_store(vm, 0, l572, 8u32, l571)?;
    vm.set_mapped_i32(g_map, 202usize, l572)?;
    l573 = 1114755i64;
    l574 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l575 = s_i32_0;
    ops::i64_store(vm, 0, l575, 0u32, l573)?;
    ops::i64_store(vm, 0, l575, 8u32, l574)?;
    vm.set_mapped_i32(g_map, 203usize, l575)?;
    l576 = 1114756i64;
    l577 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l578 = s_i32_0;
    ops::i64_store(vm, 0, l578, 0u32, l576)?;
    ops::i64_store(vm, 0, l578, 8u32, l577)?;
    vm.set_mapped_i32(g_map, 204usize, l578)?;
    l579 = 1114757i64;
    l580 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l581 = s_i32_0;
    ops::i64_store(vm, 0, l581, 0u32, l579)?;
    ops::i64_store(vm, 0, l581, 8u32, l580)?;
    vm.set_mapped_i32(g_map, 205usize, l581)?;
    l582 = 1114758i64;
    l583 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l584 = s_i32_0;
    ops::i64_store(vm, 0, l584, 0u32, l582)?;
    ops::i64_store(vm, 0, l584, 8u32, l583)?;
    vm.set_mapped_i32(g_map, 206usize, l584)?;
    l585 = 1114759i64;
    l586 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l587 = s_i32_0;
    ops::i64_store(vm, 0, l587, 0u32, l585)?;
    ops::i64_store(vm, 0, l587, 8u32, l586)?;
    vm.set_mapped_i32(g_map, 207usize, l587)?;
    l588 = 1115015i64;
    l589 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l590 = s_i32_0;
    ops::i64_store(vm, 0, l590, 0u32, l588)?;
    ops::i64_store(vm, 0, l590, 8u32, l589)?;
    vm.set_mapped_i32(g_map, 208usize, l590)?;
    l591 = 1115271i64;
    l592 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l593 = s_i32_0;
    ops::i64_store(vm, 0, l593, 0u32, l591)?;
    ops::i64_store(vm, 0, l593, 8u32, l592)?;
    vm.set_mapped_i32(g_map, 209usize, l593)?;
    l594 = 1115527i64;
    l595 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l596 = s_i32_0;
    ops::i64_store(vm, 0, l596, 0u32, l594)?;
    ops::i64_store(vm, 0, l596, 8u32, l595)?;
    vm.set_mapped_i32(g_map, 210usize, l596)?;
    l597 = 1115783i64;
    l598 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l599 = s_i32_0;
    ops::i64_store(vm, 0, l599, 0u32, l597)?;
    ops::i64_store(vm, 0, l599, 8u32, l598)?;
    vm.set_mapped_i32(g_map, 211usize, l599)?;
    l600 = 1116039i64;
    l601 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l602 = s_i32_0;
    ops::i64_store(vm, 0, l602, 0u32, l600)?;
    vm.deduct_1(host)?;
    ops::i64_store(vm, 0, l602, 8u32, l601)?;
    vm.set_mapped_i32(g_map, 212usize, l602)?;
    l603 = 1116040i64;
    l604 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l605 = s_i32_0;
    ops::i64_store(vm, 0, l605, 0u32, l603)?;
    ops::i64_store(vm, 0, l605, 8u32, l604)?;
    vm.set_mapped_i32(g_map, 213usize, l605)?;
    l606 = 1116048i64;
    l607 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l608 = s_i32_0;
    ops::i64_store(vm, 0, l608, 0u32, l606)?;
    ops::i64_store(vm, 0, l608, 8u32, l607)?;
    vm.set_mapped_i32(g_map, 214usize, l608)?;
    l609 = 1116049i64;
    l610 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l611 = s_i32_0;
    ops::i64_store(vm, 0, l611, 0u32, l609)?;
    ops::i64_store(vm, 0, l611, 8u32, l610)?;
    vm.set_mapped_i32(g_map, 215usize, l611)?;
    l612 = 1116050i64;
    l613 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l614 = s_i32_0;
    ops::i64_store(vm, 0, l614, 0u32, l612)?;
    ops::i64_store(vm, 0, l614, 8u32, l613)?;
    vm.set_mapped_i32(g_map, 216usize, l614)?;
    l615 = 1116051i64;
    l616 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l617 = s_i32_0;
    ops::i64_store(vm, 0, l617, 0u32, l615)?;
    ops::i64_store(vm, 0, l617, 8u32, l616)?;
    vm.set_mapped_i32(g_map, 217usize, l617)?;
    l618 = 1116052i64;
    l619 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l620 = s_i32_0;
    ops::i64_store(vm, 0, l620, 0u32, l618)?;
    ops::i64_store(vm, 0, l620, 8u32, l619)?;
    vm.set_mapped_i32(g_map, 218usize, l620)?;
    l621 = 1116053i64;
    l622 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l623 = s_i32_0;
    ops::i64_store(vm, 0, l623, 0u32, l621)?;
    ops::i64_store(vm, 0, l623, 8u32, l622)?;
    vm.set_mapped_i32(g_map, 219usize, l623)?;
    l624 = 1116054i64;
    l625 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l626 = s_i32_0;
    ops::i64_store(vm, 0, l626, 0u32, l624)?;
    ops::i64_store(vm, 0, l626, 8u32, l625)?;
    vm.set_mapped_i32(g_map, 220usize, l626)?;
    l627 = 1116304i64;
    l628 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l629 = s_i32_0;
    ops::i64_store(vm, 0, l629, 0u32, l627)?;
    ops::i64_store(vm, 0, l629, 8u32, l628)?;
    vm.set_mapped_i32(g_map, 221usize, l629)?;
    l630 = 1116305i64;
    l631 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l632 = s_i32_0;
    ops::i64_store(vm, 0, l632, 0u32, l630)?;
    ops::i64_store(vm, 0, l632, 8u32, l631)?;
    vm.set_mapped_i32(g_map, 222usize, l632)?;
    l633 = 1116306i64;
    l634 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l635 = s_i32_0;
    ops::i64_store(vm, 0, l635, 0u32, l633)?;
    ops::i64_store(vm, 0, l635, 8u32, l634)?;
    vm.set_mapped_i32(g_map, 223usize, l635)?;
    l636 = 1116307i64;
    l637 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l638 = s_i32_0;
    ops::i64_store(vm, 0, l638, 0u32, l636)?;
    ops::i64_store(vm, 0, l638, 8u32, l637)?;
    vm.set_mapped_i32(g_map, 224usize, l638)?;
    l639 = 1116308i64;
    l640 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l641 = s_i32_0;
    ops::i64_store(vm, 0, l641, 0u32, l639)?;
    ops::i64_store(vm, 0, l641, 8u32, l640)?;
    vm.set_mapped_i32(g_map, 225usize, l641)?;
    l642 = 1116309i64;
    l643 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l644 = s_i32_0;
    ops::i64_store(vm, 0, l644, 0u32, l642)?;
    ops::i64_store(vm, 0, l644, 8u32, l643)?;
    vm.set_mapped_i32(g_map, 226usize, l644)?;
    l645 = 1116310i64;
    l646 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l647 = s_i32_0;
    ops::i64_store(vm, 0, l647, 0u32, l645)?;
    ops::i64_store(vm, 0, l647, 8u32, l646)?;
    vm.set_mapped_i32(g_map, 227usize, l647)?;
    l648 = 1116311i64;
    l649 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l650 = s_i32_0;
    ops::i64_store(vm, 0, l650, 0u32, l648)?;
    ops::i64_store(vm, 0, l650, 8u32, l649)?;
    vm.set_mapped_i32(g_map, 228usize, l650)?;
    l651 = 1116312i64;
    l652 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l653 = s_i32_0;
    ops::i64_store(vm, 0, l653, 0u32, l651)?;
    vm.deduct_1(host)?;
    ops::i64_store(vm, 0, l653, 8u32, l652)?;
    vm.set_mapped_i32(g_map, 229usize, l653)?;
    l654 = 1116313i64;
    l655 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l656 = s_i32_0;
    ops::i64_store(vm, 0, l656, 0u32, l654)?;
    ops::i64_store(vm, 0, l656, 8u32, l655)?;
    vm.set_mapped_i32(g_map, 230usize, l656)?;
    l657 = 1116314i64;
    l658 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l659 = s_i32_0;
    ops::i64_store(vm, 0, l659, 0u32, l657)?;
    ops::i64_store(vm, 0, l659, 8u32, l658)?;
    vm.set_mapped_i32(g_map, 231usize, l659)?;
    l660 = 1116315i64;
    l661 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l662 = s_i32_0;
    ops::i64_store(vm, 0, l662, 0u32, l660)?;
    ops::i64_store(vm, 0, l662, 8u32, l661)?;
    vm.set_mapped_i32(g_map, 232usize, l662)?;
    l663 = 1116316i64;
    l664 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l665 = s_i32_0;
    ops::i64_store(vm, 0, l665, 0u32, l663)?;
    ops::i64_store(vm, 0, l665, 8u32, l664)?;
    vm.set_mapped_i32(g_map, 233usize, l665)?;
    l666 = 1116317i64;
    l667 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l668 = s_i32_0;
    ops::i64_store(vm, 0, l668, 0u32, l666)?;
    ops::i64_store(vm, 0, l668, 8u32, l667)?;
    vm.set_mapped_i32(g_map, 234usize, l668)?;
    l669 = 1116318i64;
    l670 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l671 = s_i32_0;
    ops::i64_store(vm, 0, l671, 0u32, l669)?;
    ops::i64_store(vm, 0, l671, 8u32, l670)?;
    vm.set_mapped_i32(g_map, 235usize, l671)?;
    l672 = 1116319i64;
    l673 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l674 = s_i32_0;
    ops::i64_store(vm, 0, l674, 0u32, l672)?;
    ops::i64_store(vm, 0, l674, 8u32, l673)?;
    vm.set_mapped_i32(g_map, 236usize, l674)?;
    l675 = 1116320i64;
    l676 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l677 = s_i32_0;
    ops::i64_store(vm, 0, l677, 0u32, l675)?;
    ops::i64_store(vm, 0, l677, 8u32, l676)?;
    vm.set_mapped_i32(g_map, 237usize, l677)?;
    l678 = 1116321i64;
    l679 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l680 = s_i32_0;
    ops::i64_store(vm, 0, l680, 0u32, l678)?;
    ops::i64_store(vm, 0, l680, 8u32, l679)?;
    vm.set_mapped_i32(g_map, 238usize, l680)?;
    l681 = 1116322i64;
    l682 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l683 = s_i32_0;
    ops::i64_store(vm, 0, l683, 0u32, l681)?;
    ops::i64_store(vm, 0, l683, 8u32, l682)?;
    vm.set_mapped_i32(g_map, 239usize, l683)?;
    l684 = 1116323i64;
    l685 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l686 = s_i32_0;
    ops::i64_store(vm, 0, l686, 0u32, l684)?;
    ops::i64_store(vm, 0, l686, 8u32, l685)?;
    vm.set_mapped_i32(g_map, 240usize, l686)?;
    l687 = 1116324i64;
    l688 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l689 = s_i32_0;
    ops::i64_store(vm, 0, l689, 0u32, l687)?;
    ops::i64_store(vm, 0, l689, 8u32, l688)?;
    vm.set_mapped_i32(g_map, 241usize, l689)?;
    l690 = 1116325i64;
    l691 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l692 = s_i32_0;
    ops::i64_store(vm, 0, l692, 0u32, l690)?;
    ops::i64_store(vm, 0, l692, 8u32, l691)?;
    vm.set_mapped_i32(g_map, 242usize, l692)?;
    l693 = 1116326i64;
    l694 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l695 = s_i32_0;
    ops::i64_store(vm, 0, l695, 0u32, l693)?;
    ops::i64_store(vm, 0, l695, 8u32, l694)?;
    vm.set_mapped_i32(g_map, 243usize, l695)?;
    l696 = 1116327i64;
    l697 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l698 = s_i32_0;
    ops::i64_store(vm, 0, l698, 0u32, l696)?;
    ops::i64_store(vm, 0, l698, 8u32, l697)?;
    vm.set_mapped_i32(g_map, 244usize, l698)?;
    l699 = 1116328i64;
    l700 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l701 = s_i32_0;
    ops::i64_store(vm, 0, l701, 0u32, l699)?;
    ops::i64_store(vm, 0, l701, 8u32, l700)?;
    vm.set_mapped_i32(g_map, 245usize, l701)?;
    l702 = 1116329i64;
    l703 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l704 = s_i32_0;
    ops::i64_store(vm, 0, l704, 0u32, l702)?;
    vm.deduct_1(host)?;
    ops::i64_store(vm, 0, l704, 8u32, l703)?;
    vm.set_mapped_i32(g_map, 246usize, l704)?;
    l705 = 1116330i64;
    l706 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l707 = s_i32_0;
    ops::i64_store(vm, 0, l707, 0u32, l705)?;
    ops::i64_store(vm, 0, l707, 8u32, l706)?;
    vm.set_mapped_i32(g_map, 247usize, l707)?;
    l708 = 1116331i64;
    l709 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l710 = s_i32_0;
    ops::i64_store(vm, 0, l710, 0u32, l708)?;
    ops::i64_store(vm, 0, l710, 8u32, l709)?;
    vm.set_mapped_i32(g_map, 248usize, l710)?;
    l711 = 1116332i64;
    l712 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l713 = s_i32_0;
    ops::i64_store(vm, 0, l713, 0u32, l711)?;
    ops::i64_store(vm, 0, l713, 8u32, l712)?;
    vm.set_mapped_i32(g_map, 249usize, l713)?;
    l714 = 1116333i64;
    l715 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l716 = s_i32_0;
    ops::i64_store(vm, 0, l716, 0u32, l714)?;
    ops::i64_store(vm, 0, l716, 8u32, l715)?;
    vm.set_mapped_i32(g_map, 250usize, l716)?;
    l717 = 1116334i64;
    l718 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l719 = s_i32_0;
    ops::i64_store(vm, 0, l719, 0u32, l717)?;
    ops::i64_store(vm, 0, l719, 8u32, l718)?;
    vm.set_mapped_i32(g_map, 251usize, l719)?;
    l720 = 1116335i64;
    l721 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l722 = s_i32_0;
    ops::i64_store(vm, 0, l722, 0u32, l720)?;
    ops::i64_store(vm, 0, l722, 8u32, l721)?;
    vm.set_mapped_i32(g_map, 252usize, l722)?;
    l723 = 1116336i64;
    l724 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l725 = s_i32_0;
    ops::i64_store(vm, 0, l725, 0u32, l723)?;
    ops::i64_store(vm, 0, l725, 8u32, l724)?;
    vm.set_mapped_i32(g_map, 253usize, l725)?;
    l726 = 1116337i64;
    l727 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l728 = s_i32_0;
    ops::i64_store(vm, 0, l728, 0u32, l726)?;
    ops::i64_store(vm, 0, l728, 8u32, l727)?;
    vm.set_mapped_i32(g_map, 254usize, l728)?;
    l729 = 1116338i64;
    l730 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l731 = s_i32_0;
    ops::i64_store(vm, 0, l731, 0u32, l729)?;
    ops::i64_store(vm, 0, l731, 8u32, l730)?;
    vm.set_mapped_i32(g_map, 255usize, l731)?;
    l732 = 1116339i64;
    l733 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l734 = s_i32_0;
    ops::i64_store(vm, 0, l734, 0u32, l732)?;
    ops::i64_store(vm, 0, l734, 8u32, l733)?;
    vm.set_mapped_i32(g_map, 256usize, l734)?;
    l735 = 1116340i64;
    l736 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l737 = s_i32_0;
    ops::i64_store(vm, 0, l737, 0u32, l735)?;
    ops::i64_store(vm, 0, l737, 8u32, l736)?;
    vm.set_mapped_i32(g_map, 257usize, l737)?;
    l738 = 1116341i64;
    l739 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l740 = s_i32_0;
    ops::i64_store(vm, 0, l740, 0u32, l738)?;
    ops::i64_store(vm, 0, l740, 8u32, l739)?;
    vm.set_mapped_i32(g_map, 258usize, l740)?;
    l741 = 1116342i64;
    l742 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l743 = s_i32_0;
    ops::i64_store(vm, 0, l743, 0u32, l741)?;
    ops::i64_store(vm, 0, l743, 8u32, l742)?;
    vm.set_mapped_i32(g_map, 259usize, l743)?;
    l744 = 1116343i64;
    l745 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l746 = s_i32_0;
    ops::i64_store(vm, 0, l746, 0u32, l744)?;
    ops::i64_store(vm, 0, l746, 8u32, l745)?;
    vm.set_mapped_i32(g_map, 260usize, l746)?;
    l747 = 1116344i64;
    l748 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l749 = s_i32_0;
    ops::i64_store(vm, 0, l749, 0u32, l747)?;
    ops::i64_store(vm, 0, l749, 8u32, l748)?;
    vm.set_mapped_i32(g_map, 261usize, l749)?;
    l750 = 1116345i64;
    l751 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l752 = s_i32_0;
    ops::i64_store(vm, 0, l752, 0u32, l750)?;
    ops::i64_store(vm, 0, l752, 8u32, l751)?;
    vm.set_mapped_i32(g_map, 262usize, l752)?;
    l753 = 1116346i64;
    l754 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l755 = s_i32_0;
    ops::i64_store(vm, 0, l755, 0u32, l753)?;
    ops::i64_store(vm, 0, l755, 8u32, l754)?;
    vm.deduct_1(host)?;
    vm.set_mapped_i32(g_map, 263usize, l755)?;
    l756 = 1116347i64;
    l757 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l758 = s_i32_0;
    ops::i64_store(vm, 0, l758, 0u32, l756)?;
    ops::i64_store(vm, 0, l758, 8u32, l757)?;
    vm.set_mapped_i32(g_map, 264usize, l758)?;
    l759 = 1116348i64;
    l760 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l761 = s_i32_0;
    ops::i64_store(vm, 0, l761, 0u32, l759)?;
    ops::i64_store(vm, 0, l761, 8u32, l760)?;
    vm.set_mapped_i32(g_map, 265usize, l761)?;
    l762 = 1116349i64;
    l763 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l764 = s_i32_0;
    ops::i64_store(vm, 0, l764, 0u32, l762)?;
    ops::i64_store(vm, 0, l764, 8u32, l763)?;
    vm.set_mapped_i32(g_map, 266usize, l764)?;
    l765 = 1116350i64;
    l766 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l767 = s_i32_0;
    ops::i64_store(vm, 0, l767, 0u32, l765)?;
    ops::i64_store(vm, 0, l767, 8u32, l766)?;
    vm.set_mapped_i32(g_map, 267usize, l767)?;
    l768 = 1116351i64;
    l769 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l770 = s_i32_0;
    ops::i64_store(vm, 0, l770, 0u32, l768)?;
    ops::i64_store(vm, 0, l770, 8u32, l769)?;
    vm.set_mapped_i32(g_map, 268usize, l770)?;
    l771 = 1116352i64;
    l772 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l773 = s_i32_0;
    ops::i64_store(vm, 0, l773, 0u32, l771)?;
    ops::i64_store(vm, 0, l773, 8u32, l772)?;
    vm.set_mapped_i32(g_map, 269usize, l773)?;
    l774 = 1116353i64;
    l775 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l776 = s_i32_0;
    ops::i64_store(vm, 0, l776, 0u32, l774)?;
    ops::i64_store(vm, 0, l776, 8u32, l775)?;
    vm.set_mapped_i32(g_map, 270usize, l776)?;
    l777 = 1116354i64;
    l778 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l779 = s_i32_0;
    ops::i64_store(vm, 0, l779, 0u32, l777)?;
    ops::i64_store(vm, 0, l779, 8u32, l778)?;
    vm.set_mapped_i32(g_map, 271usize, l779)?;
    l780 = 1116560i64;
    l781 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l782 = s_i32_0;
    ops::i64_store(vm, 0, l782, 0u32, l780)?;
    ops::i64_store(vm, 0, l782, 8u32, l781)?;
    vm.set_mapped_i32(g_map, 272usize, l782)?;
    l783 = 1116561i64;
    l784 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l785 = s_i32_0;
    ops::i64_store(vm, 0, l785, 0u32, l783)?;
    ops::i64_store(vm, 0, l785, 8u32, l784)?;
    vm.set_mapped_i32(g_map, 273usize, l785)?;
    l786 = 1116562i64;
    l787 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l788 = s_i32_0;
    ops::i64_store(vm, 0, l788, 0u32, l786)?;
    ops::i64_store(vm, 0, l788, 8u32, l787)?;
    vm.set_mapped_i32(g_map, 274usize, l788)?;
    l789 = 1116563i64;
    l790 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l791 = s_i32_0;
    ops::i64_store(vm, 0, l791, 0u32, l789)?;
    ops::i64_store(vm, 0, l791, 8u32, l790)?;
    vm.set_mapped_i32(g_map, 275usize, l791)?;
    l792 = 1116564i64;
    l793 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l794 = s_i32_0;
    ops::i64_store(vm, 0, l794, 0u32, l792)?;
    ops::i64_store(vm, 0, l794, 8u32, l793)?;
    vm.set_mapped_i32(g_map, 276usize, l794)?;
    l795 = 1116565i64;
    l796 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l797 = s_i32_0;
    ops::i64_store(vm, 0, l797, 0u32, l795)?;
    ops::i64_store(vm, 0, l797, 8u32, l796)?;
    vm.set_mapped_i32(g_map, 277usize, l797)?;
    l798 = 1116566i64;
    l799 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l800 = s_i32_0;
    ops::i64_store(vm, 0, l800, 0u32, l798)?;
    ops::i64_store(vm, 0, l800, 8u32, l799)?;
    vm.set_mapped_i32(g_map, 278usize, l800)?;
    l801 = 1116567i64;
    l802 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l803 = s_i32_0;
    ops::i64_store(vm, 0, l803, 0u32, l801)?;
    ops::i64_store(vm, 0, l803, 8u32, l802)?;
    vm.set_mapped_i32(g_map, 279usize, l803)?;
    l804 = 1116568i64;
    l805 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l806 = s_i32_0;
    ops::i64_store(vm, 0, l806, 0u32, l804)?;
    ops::i64_store(vm, 0, l806, 8u32, l805)?;
    vm.deduct_1(host)?;
    vm.set_mapped_i32(g_map, 280usize, l806)?;
    l807 = 1116569i64;
    l808 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l809 = s_i32_0;
    ops::i64_store(vm, 0, l809, 0u32, l807)?;
    ops::i64_store(vm, 0, l809, 8u32, l808)?;
    vm.set_mapped_i32(g_map, 281usize, l809)?;
    l810 = 1116570i64;
    l811 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l812 = s_i32_0;
    ops::i64_store(vm, 0, l812, 0u32, l810)?;
    ops::i64_store(vm, 0, l812, 8u32, l811)?;
    vm.set_mapped_i32(g_map, 282usize, l812)?;
    l813 = 1116571i64;
    l814 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l815 = s_i32_0;
    ops::i64_store(vm, 0, l815, 0u32, l813)?;
    ops::i64_store(vm, 0, l815, 8u32, l814)?;
    vm.set_mapped_i32(g_map, 283usize, l815)?;
    l816 = 1116624i64;
    l817 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l818 = s_i32_0;
    ops::i64_store(vm, 0, l818, 0u32, l816)?;
    ops::i64_store(vm, 0, l818, 8u32, l817)?;
    vm.set_mapped_i32(g_map, 284usize, l818)?;
    l819 = 1116625i64;
    l820 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l821 = s_i32_0;
    ops::i64_store(vm, 0, l821, 0u32, l819)?;
    ops::i64_store(vm, 0, l821, 8u32, l820)?;
    vm.set_mapped_i32(g_map, 285usize, l821)?;
    l822 = 1116626i64;
    l823 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l824 = s_i32_0;
    ops::i64_store(vm, 0, l824, 0u32, l822)?;
    ops::i64_store(vm, 0, l824, 8u32, l823)?;
    vm.set_mapped_i32(g_map, 286usize, l824)?;
    l825 = 1116627i64;
    l826 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l827 = s_i32_0;
    ops::i64_store(vm, 0, l827, 0u32, l825)?;
    ops::i64_store(vm, 0, l827, 8u32, l826)?;
    vm.set_mapped_i32(g_map, 287usize, l827)?;
    l828 = 1116628i64;
    l829 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l830 = s_i32_0;
    ops::i64_store(vm, 0, l830, 0u32, l828)?;
    ops::i64_store(vm, 0, l830, 8u32, l829)?;
    vm.set_mapped_i32(g_map, 288usize, l830)?;
    l831 = 1116629i64;
    l832 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l833 = s_i32_0;
    ops::i64_store(vm, 0, l833, 0u32, l831)?;
    ops::i64_store(vm, 0, l833, 8u32, l832)?;
    vm.set_mapped_i32(g_map, 289usize, l833)?;
    l834 = 1116630i64;
    l835 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l836 = s_i32_0;
    ops::i64_store(vm, 0, l836, 0u32, l834)?;
    ops::i64_store(vm, 0, l836, 8u32, l835)?;
    vm.set_mapped_i32(g_map, 290usize, l836)?;
    l837 = 1116631i64;
    l838 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l839 = s_i32_0;
    ops::i64_store(vm, 0, l839, 0u32, l837)?;
    ops::i64_store(vm, 0, l839, 8u32, l838)?;
    vm.set_mapped_i32(g_map, 291usize, l839)?;
    l840 = 1116632i64;
    l841 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l842 = s_i32_0;
    ops::i64_store(vm, 0, l842, 0u32, l840)?;
    ops::i64_store(vm, 0, l842, 8u32, l841)?;
    vm.set_mapped_i32(g_map, 292usize, l842)?;
    l843 = 1116633i64;
    l844 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l845 = s_i32_0;
    ops::i64_store(vm, 0, l845, 0u32, l843)?;
    ops::i64_store(vm, 0, l845, 8u32, l844)?;
    vm.set_mapped_i32(g_map, 293usize, l845)?;
    l846 = 1116634i64;
    l847 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l848 = s_i32_0;
    ops::i64_store(vm, 0, l848, 0u32, l846)?;
    ops::i64_store(vm, 0, l848, 8u32, l847)?;
    vm.set_mapped_i32(g_map, 294usize, l848)?;
    l849 = 1116635i64;
    l850 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l851 = s_i32_0;
    ops::i64_store(vm, 0, l851, 0u32, l849)?;
    ops::i64_store(vm, 0, l851, 8u32, l850)?;
    vm.set_mapped_i32(g_map, 295usize, l851)?;
    l852 = 1116636i64;
    l853 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l854 = s_i32_0;
    ops::i64_store(vm, 0, l854, 0u32, l852)?;
    ops::i64_store(vm, 0, l854, 8u32, l853)?;
    vm.set_mapped_i32(g_map, 296usize, l854)?;
    l855 = 1116637i64;
    l856 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l857 = s_i32_0;
    ops::i64_store(vm, 0, l857, 0u32, l855)?;
    ops::i64_store(vm, 0, l857, 8u32, l856)?;
    vm.set_mapped_i32(g_map, 297usize, l857)?;
    vm.deduct_1(host)?;
    l858 = 1116638i64;
    l859 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l860 = s_i32_0;
    ops::i64_store(vm, 0, l860, 0u32, l858)?;
    ops::i64_store(vm, 0, l860, 8u32, l859)?;
    vm.set_mapped_i32(g_map, 298usize, l860)?;
    l861 = 1116639i64;
    l862 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l863 = s_i32_0;
    ops::i64_store(vm, 0, l863, 0u32, l861)?;
    ops::i64_store(vm, 0, l863, 8u32, l862)?;
    vm.set_mapped_i32(g_map, 299usize, l863)?;
    l864 = 1116640i64;
    l865 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l866 = s_i32_0;
    ops::i64_store(vm, 0, l866, 0u32, l864)?;
    ops::i64_store(vm, 0, l866, 8u32, l865)?;
    vm.set_mapped_i32(g_map, 300usize, l866)?;
    l867 = 1116641i64;
    l868 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l869 = s_i32_0;
    ops::i64_store(vm, 0, l869, 0u32, l867)?;
    ops::i64_store(vm, 0, l869, 8u32, l868)?;
    vm.set_mapped_i32(g_map, 301usize, l869)?;
    l870 = 1116642i64;
    l871 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l872 = s_i32_0;
    ops::i64_store(vm, 0, l872, 0u32, l870)?;
    ops::i64_store(vm, 0, l872, 8u32, l871)?;
    vm.set_mapped_i32(g_map, 302usize, l872)?;
    l873 = 1116643i64;
    l874 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l875 = s_i32_0;
    ops::i64_store(vm, 0, l875, 0u32, l873)?;
    ops::i64_store(vm, 0, l875, 8u32, l874)?;
    vm.set_mapped_i32(g_map, 303usize, l875)?;
    l876 = 1116644i64;
    l877 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l878 = s_i32_0;
    ops::i64_store(vm, 0, l878, 0u32, l876)?;
    ops::i64_store(vm, 0, l878, 8u32, l877)?;
    vm.set_mapped_i32(g_map, 304usize, l878)?;
    l879 = 1116645i64;
    l880 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l881 = s_i32_0;
    ops::i64_store(vm, 0, l881, 0u32, l879)?;
    ops::i64_store(vm, 0, l881, 8u32, l880)?;
    vm.set_mapped_i32(g_map, 305usize, l881)?;
    l882 = 1116646i64;
    l883 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l884 = s_i32_0;
    ops::i64_store(vm, 0, l884, 0u32, l882)?;
    ops::i64_store(vm, 0, l884, 8u32, l883)?;
    vm.set_mapped_i32(g_map, 306usize, l884)?;
    l885 = 1116647i64;
    l886 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l887 = s_i32_0;
    ops::i64_store(vm, 0, l887, 0u32, l885)?;
    ops::i64_store(vm, 0, l887, 8u32, l886)?;
    vm.set_mapped_i32(g_map, 307usize, l887)?;
    l888 = 1116648i64;
    l889 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l890 = s_i32_0;
    ops::i64_store(vm, 0, l890, 0u32, l888)?;
    ops::i64_store(vm, 0, l890, 8u32, l889)?;
    vm.set_mapped_i32(g_map, 308usize, l890)?;
    l891 = 1116649i64;
    l892 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l893 = s_i32_0;
    ops::i64_store(vm, 0, l893, 0u32, l891)?;
    ops::i64_store(vm, 0, l893, 8u32, l892)?;
    vm.set_mapped_i32(g_map, 309usize, l893)?;
    l894 = 1116650i64;
    l895 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l896 = s_i32_0;
    ops::i64_store(vm, 0, l896, 0u32, l894)?;
    ops::i64_store(vm, 0, l896, 8u32, l895)?;
    vm.set_mapped_i32(g_map, 310usize, l896)?;
    l897 = 1116651i64;
    l898 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l899 = s_i32_0;
    ops::i64_store(vm, 0, l899, 0u32, l897)?;
    ops::i64_store(vm, 0, l899, 8u32, l898)?;
    vm.set_mapped_i32(g_map, 311usize, l899)?;
    l900 = 1116652i64;
    l901 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l902 = s_i32_0;
    ops::i64_store(vm, 0, l902, 0u32, l900)?;
    ops::i64_store(vm, 0, l902, 8u32, l901)?;
    vm.set_mapped_i32(g_map, 312usize, l902)?;
    l903 = 1116653i64;
    l904 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l905 = s_i32_0;
    ops::i64_store(vm, 0, l905, 0u32, l903)?;
    ops::i64_store(vm, 0, l905, 8u32, l904)?;
    vm.set_mapped_i32(g_map, 313usize, l905)?;
    l906 = 1116654i64;
    l907 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l908 = s_i32_0;
    ops::i64_store(vm, 0, l908, 0u32, l906)?;
    ops::i64_store(vm, 0, l908, 8u32, l907)?;
    vm.set_mapped_i32(g_map, 314usize, l908)?;
    vm.deduct_1(host)?;
    l909 = 1116655i64;
    l910 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l911 = s_i32_0;
    ops::i64_store(vm, 0, l911, 0u32, l909)?;
    ops::i64_store(vm, 0, l911, 8u32, l910)?;
    vm.set_mapped_i32(g_map, 315usize, l911)?;
    l912 = 1116656i64;
    l913 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l914 = s_i32_0;
    ops::i64_store(vm, 0, l914, 0u32, l912)?;
    ops::i64_store(vm, 0, l914, 8u32, l913)?;
    vm.set_mapped_i32(g_map, 316usize, l914)?;
    l915 = 1116657i64;
    l916 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l917 = s_i32_0;
    ops::i64_store(vm, 0, l917, 0u32, l915)?;
    ops::i64_store(vm, 0, l917, 8u32, l916)?;
    vm.set_mapped_i32(g_map, 317usize, l917)?;
    l918 = 1116658i64;
    l919 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l920 = s_i32_0;
    ops::i64_store(vm, 0, l920, 0u32, l918)?;
    ops::i64_store(vm, 0, l920, 8u32, l919)?;
    vm.set_mapped_i32(g_map, 318usize, l920)?;
    l921 = 1116659i64;
    l922 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l923 = s_i32_0;
    ops::i64_store(vm, 0, l923, 0u32, l921)?;
    ops::i64_store(vm, 0, l923, 8u32, l922)?;
    vm.set_mapped_i32(g_map, 319usize, l923)?;
    l924 = 1116660i64;
    l925 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l926 = s_i32_0;
    ops::i64_store(vm, 0, l926, 0u32, l924)?;
    ops::i64_store(vm, 0, l926, 8u32, l925)?;
    vm.set_mapped_i32(g_map, 320usize, l926)?;
    l927 = 1116661i64;
    l928 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l929 = s_i32_0;
    ops::i64_store(vm, 0, l929, 0u32, l927)?;
    ops::i64_store(vm, 0, l929, 8u32, l928)?;
    vm.set_mapped_i32(g_map, 321usize, l929)?;
    l930 = 1116662i64;
    l931 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l932 = s_i32_0;
    ops::i64_store(vm, 0, l932, 0u32, l930)?;
    ops::i64_store(vm, 0, l932, 8u32, l931)?;
    vm.set_mapped_i32(g_map, 322usize, l932)?;
    l933 = 1116663i64;
    l934 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l935 = s_i32_0;
    ops::i64_store(vm, 0, l935, 0u32, l933)?;
    ops::i64_store(vm, 0, l935, 8u32, l934)?;
    vm.set_mapped_i32(g_map, 323usize, l935)?;
    l936 = 1116664i64;
    l937 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l938 = s_i32_0;
    ops::i64_store(vm, 0, l938, 0u32, l936)?;
    ops::i64_store(vm, 0, l938, 8u32, l937)?;
    vm.set_mapped_i32(g_map, 324usize, l938)?;
    l939 = 1116665i64;
    l940 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l941 = s_i32_0;
    ops::i64_store(vm, 0, l941, 0u32, l939)?;
    ops::i64_store(vm, 0, l941, 8u32, l940)?;
    vm.set_mapped_i32(g_map, 325usize, l941)?;
    l942 = 1116666i64;
    l943 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l944 = s_i32_0;
    ops::i64_store(vm, 0, l944, 0u32, l942)?;
    ops::i64_store(vm, 0, l944, 8u32, l943)?;
    vm.set_mapped_i32(g_map, 326usize, l944)?;
    l945 = 1116667i64;
    l946 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l947 = s_i32_0;
    ops::i64_store(vm, 0, l947, 0u32, l945)?;
    ops::i64_store(vm, 0, l947, 8u32, l946)?;
    vm.set_mapped_i32(g_map, 327usize, l947)?;
    l948 = 1116668i64;
    l949 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l950 = s_i32_0;
    ops::i64_store(vm, 0, l950, 0u32, l948)?;
    ops::i64_store(vm, 0, l950, 8u32, l949)?;
    vm.set_mapped_i32(g_map, 328usize, l950)?;
    l951 = 1116669i64;
    l952 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l953 = s_i32_0;
    ops::i64_store(vm, 0, l953, 0u32, l951)?;
    ops::i64_store(vm, 0, l953, 8u32, l952)?;
    vm.set_mapped_i32(g_map, 329usize, l953)?;
    l954 = 1116670i64;
    l955 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l956 = s_i32_0;
    ops::i64_store(vm, 0, l956, 0u32, l954)?;
    ops::i64_store(vm, 0, l956, 8u32, l955)?;
    vm.set_mapped_i32(g_map, 330usize, l956)?;
    l957 = 1116671i64;
    l958 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l959 = s_i32_0;
    ops::i64_store(vm, 0, l959, 0u32, l957)?;
    ops::i64_store(vm, 0, l959, 8u32, l958)?;
    vm.set_mapped_i32(g_map, 331usize, l959)?;
    l960 = 1116672i64;
    vm.deduct_1(host)?;
    l961 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l962 = s_i32_0;
    ops::i64_store(vm, 0, l962, 0u32, l960)?;
    ops::i64_store(vm, 0, l962, 8u32, l961)?;
    vm.set_mapped_i32(g_map, 332usize, l962)?;
    l963 = 1116673i64;
    l964 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l965 = s_i32_0;
    ops::i64_store(vm, 0, l965, 0u32, l963)?;
    ops::i64_store(vm, 0, l965, 8u32, l964)?;
    vm.set_mapped_i32(g_map, 333usize, l965)?;
    l966 = 1116674i64;
    l967 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l968 = s_i32_0;
    ops::i64_store(vm, 0, l968, 0u32, l966)?;
    ops::i64_store(vm, 0, l968, 8u32, l967)?;
    vm.set_mapped_i32(g_map, 334usize, l968)?;
    l969 = 1116675i64;
    l970 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l971 = s_i32_0;
    ops::i64_store(vm, 0, l971, 0u32, l969)?;
    ops::i64_store(vm, 0, l971, 8u32, l970)?;
    vm.set_mapped_i32(g_map, 335usize, l971)?;
    l972 = 1116676i64;
    l973 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l974 = s_i32_0;
    ops::i64_store(vm, 0, l974, 0u32, l972)?;
    ops::i64_store(vm, 0, l974, 8u32, l973)?;
    vm.set_mapped_i32(g_map, 336usize, l974)?;
    l975 = 1116677i64;
    l976 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l977 = s_i32_0;
    ops::i64_store(vm, 0, l977, 0u32, l975)?;
    ops::i64_store(vm, 0, l977, 8u32, l976)?;
    vm.set_mapped_i32(g_map, 337usize, l977)?;
    l978 = 1116678i64;
    l979 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l980 = s_i32_0;
    ops::i64_store(vm, 0, l980, 0u32, l978)?;
    ops::i64_store(vm, 0, l980, 8u32, l979)?;
    vm.set_mapped_i32(g_map, 338usize, l980)?;
    l981 = 1116679i64;
    l982 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l983 = s_i32_0;
    ops::i64_store(vm, 0, l983, 0u32, l981)?;
    ops::i64_store(vm, 0, l983, 8u32, l982)?;
    vm.set_mapped_i32(g_map, 339usize, l983)?;
    l984 = 1116680i64;
    l985 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l986 = s_i32_0;
    ops::i64_store(vm, 0, l986, 0u32, l984)?;
    ops::i64_store(vm, 0, l986, 8u32, l985)?;
    vm.set_mapped_i32(g_map, 340usize, l986)?;
    l987 = 1116681i64;
    l988 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l989 = s_i32_0;
    ops::i64_store(vm, 0, l989, 0u32, l987)?;
    ops::i64_store(vm, 0, l989, 8u32, l988)?;
    vm.set_mapped_i32(g_map, 341usize, l989)?;
    l990 = 1116682i64;
    l991 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l992 = s_i32_0;
    ops::i64_store(vm, 0, l992, 0u32, l990)?;
    ops::i64_store(vm, 0, l992, 8u32, l991)?;
    vm.set_mapped_i32(g_map, 342usize, l992)?;
    l993 = 1116683i64;
    l994 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l995 = s_i32_0;
    ops::i64_store(vm, 0, l995, 0u32, l993)?;
    ops::i64_store(vm, 0, l995, 8u32, l994)?;
    vm.set_mapped_i32(g_map, 343usize, l995)?;
    l996 = 1116684i64;
    l997 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l998 = s_i32_0;
    ops::i64_store(vm, 0, l998, 0u32, l996)?;
    ops::i64_store(vm, 0, l998, 8u32, l997)?;
    vm.set_mapped_i32(g_map, 344usize, l998)?;
    l999 = 1116688i64;
    l1000 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1001 = s_i32_0;
    ops::i64_store(vm, 0, l1001, 0u32, l999)?;
    ops::i64_store(vm, 0, l1001, 8u32, l1000)?;
    vm.set_mapped_i32(g_map, 345usize, l1001)?;
    l1002 = 1116689i64;
    l1003 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1004 = s_i32_0;
    ops::i64_store(vm, 0, l1004, 0u32, l1002)?;
    ops::i64_store(vm, 0, l1004, 8u32, l1003)?;
    vm.set_mapped_i32(g_map, 346usize, l1004)?;
    l1005 = 1116690i64;
    l1006 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1007 = s_i32_0;
    ops::i64_store(vm, 0, l1007, 0u32, l1005)?;
    ops::i64_store(vm, 0, l1007, 8u32, l1006)?;
    vm.set_mapped_i32(g_map, 347usize, l1007)?;
    l1008 = 1116691i64;
    l1009 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1010 = s_i32_0;
    ops::i64_store(vm, 0, l1010, 0u32, l1008)?;
    ops::i64_store(vm, 0, l1010, 8u32, l1009)?;
    vm.set_mapped_i32(g_map, 348usize, l1010)?;
    l1011 = 1116692i64;
    vm.deduct_1(host)?;
    l1012 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1013 = s_i32_0;
    ops::i64_store(vm, 0, l1013, 0u32, l1011)?;
    ops::i64_store(vm, 0, l1013, 8u32, l1012)?;
    vm.set_mapped_i32(g_map, 349usize, l1013)?;
    l1014 = 1116693i64;
    l1015 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1016 = s_i32_0;
    ops::i64_store(vm, 0, l1016, 0u32, l1014)?;
    ops::i64_store(vm, 0, l1016, 8u32, l1015)?;
    vm.set_mapped_i32(g_map, 350usize, l1016)?;
    l1017 = 1116694i64;
    l1018 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1019 = s_i32_0;
    ops::i64_store(vm, 0, l1019, 0u32, l1017)?;
    ops::i64_store(vm, 0, l1019, 8u32, l1018)?;
    vm.set_mapped_i32(g_map, 351usize, l1019)?;
    l1020 = 1116695i64;
    l1021 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1022 = s_i32_0;
    ops::i64_store(vm, 0, l1022, 0u32, l1020)?;
    ops::i64_store(vm, 0, l1022, 8u32, l1021)?;
    vm.set_mapped_i32(g_map, 352usize, l1022)?;
    l1023 = 1116696i64;
    l1024 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1025 = s_i32_0;
    ops::i64_store(vm, 0, l1025, 0u32, l1023)?;
    ops::i64_store(vm, 0, l1025, 8u32, l1024)?;
    vm.set_mapped_i32(g_map, 353usize, l1025)?;
    l1026 = 1116697i64;
    l1027 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1028 = s_i32_0;
    ops::i64_store(vm, 0, l1028, 0u32, l1026)?;
    ops::i64_store(vm, 0, l1028, 8u32, l1027)?;
    vm.set_mapped_i32(g_map, 354usize, l1028)?;
    l1029 = 1116720i64;
    l1030 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1031 = s_i32_0;
    ops::i64_store(vm, 0, l1031, 0u32, l1029)?;
    ops::i64_store(vm, 0, l1031, 8u32, l1030)?;
    vm.set_mapped_i32(g_map, 355usize, l1031)?;
    l1032 = 1116721i64;
    l1033 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1034 = s_i32_0;
    ops::i64_store(vm, 0, l1034, 0u32, l1032)?;
    ops::i64_store(vm, 0, l1034, 8u32, l1033)?;
    vm.set_mapped_i32(g_map, 356usize, l1034)?;
    l1035 = 1116722i64;
    l1036 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1037 = s_i32_0;
    ops::i64_store(vm, 0, l1037, 0u32, l1035)?;
    ops::i64_store(vm, 0, l1037, 8u32, l1036)?;
    vm.set_mapped_i32(g_map, 357usize, l1037)?;
    l1038 = 1116723i64;
    l1039 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1040 = s_i32_0;
    ops::i64_store(vm, 0, l1040, 0u32, l1038)?;
    ops::i64_store(vm, 0, l1040, 8u32, l1039)?;
    vm.set_mapped_i32(g_map, 358usize, l1040)?;
    l1041 = 1116724i64;
    l1042 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1043 = s_i32_0;
    ops::i64_store(vm, 0, l1043, 0u32, l1041)?;
    ops::i64_store(vm, 0, l1043, 8u32, l1042)?;
    vm.set_mapped_i32(g_map, 359usize, l1043)?;
    l1044 = 1116725i64;
    l1045 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1046 = s_i32_0;
    ops::i64_store(vm, 0, l1046, 0u32, l1044)?;
    ops::i64_store(vm, 0, l1046, 8u32, l1045)?;
    vm.set_mapped_i32(g_map, 360usize, l1046)?;
    l1047 = 1116726i64;
    l1048 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1049 = s_i32_0;
    ops::i64_store(vm, 0, l1049, 0u32, l1047)?;
    ops::i64_store(vm, 0, l1049, 8u32, l1048)?;
    vm.set_mapped_i32(g_map, 361usize, l1049)?;
    l1050 = 1116727i64;
    l1051 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1052 = s_i32_0;
    ops::i64_store(vm, 0, l1052, 0u32, l1050)?;
    ops::i64_store(vm, 0, l1052, 8u32, l1051)?;
    vm.set_mapped_i32(g_map, 362usize, l1052)?;
    l1053 = 1116728i64;
    l1054 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1055 = s_i32_0;
    ops::i64_store(vm, 0, l1055, 0u32, l1053)?;
    ops::i64_store(vm, 0, l1055, 8u32, l1054)?;
    vm.set_mapped_i32(g_map, 363usize, l1055)?;
    l1056 = 1116784i64;
    l1057 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1058 = s_i32_0;
    ops::i64_store(vm, 0, l1058, 0u32, l1056)?;
    ops::i64_store(vm, 0, l1058, 8u32, l1057)?;
    vm.set_mapped_i32(g_map, 364usize, l1058)?;
    l1059 = 1116785i64;
    l1060 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1061 = s_i32_0;
    ops::i64_store(vm, 0, l1061, 0u32, l1059)?;
    ops::i64_store(vm, 0, l1061, 8u32, l1060)?;
    vm.set_mapped_i32(g_map, 365usize, l1061)?;
    l1062 = 1116786i64;
    l1063 = 0i64;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1064 = s_i32_0;
    ops::i64_store(vm, 0, l1064, 0u32, l1062)?;
    ops::i64_store(vm, 0, l1064, 8u32, l1063)?;
    vm.set_mapped_i32(g_map, 366usize, l1064)?;
    l1065 = 1116787i64;
    l1066 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1067 = s_i32_0;
    ops::i64_store(vm, 0, l1067, 0u32, l1065)?;
    ops::i64_store(vm, 0, l1067, 8u32, l1066)?;
    vm.set_mapped_i32(g_map, 367usize, l1067)?;
    l1068 = 1116788i64;
    l1069 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1070 = s_i32_0;
    ops::i64_store(vm, 0, l1070, 0u32, l1068)?;
    ops::i64_store(vm, 0, l1070, 8u32, l1069)?;
    vm.set_mapped_i32(g_map, 368usize, l1070)?;
    l1071 = 1116789i64;
    l1072 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1073 = s_i32_0;
    ops::i64_store(vm, 0, l1073, 0u32, l1071)?;
    ops::i64_store(vm, 0, l1073, 8u32, l1072)?;
    vm.set_mapped_i32(g_map, 369usize, l1073)?;
    l1074 = 1116790i64;
    l1075 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1076 = s_i32_0;
    ops::i64_store(vm, 0, l1076, 0u32, l1074)?;
    ops::i64_store(vm, 0, l1076, 8u32, l1075)?;
    vm.set_mapped_i32(g_map, 370usize, l1076)?;
    l1077 = 1116791i64;
    l1078 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1079 = s_i32_0;
    ops::i64_store(vm, 0, l1079, 0u32, l1077)?;
    ops::i64_store(vm, 0, l1079, 8u32, l1078)?;
    vm.set_mapped_i32(g_map, 371usize, l1079)?;
    l1080 = 1114226i64;
    l1081 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1082 = s_i32_0;
    ops::i64_store(vm, 0, l1082, 0u32, l1080)?;
    ops::i64_store(vm, 0, l1082, 8u32, l1081)?;
    vm.set_mapped_i32(g_map, 372usize, l1082)?;
    l1083 = 1114227i64;
    l1084 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1085 = s_i32_0;
    ops::i64_store(vm, 0, l1085, 0u32, l1083)?;
    ops::i64_store(vm, 0, l1085, 8u32, l1084)?;
    vm.set_mapped_i32(g_map, 373usize, l1085)?;
    l1086 = 1114364i64;
    l1087 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1088 = s_i32_0;
    ops::i64_store(vm, 0, l1088, 0u32, l1086)?;
    ops::i64_store(vm, 0, l1088, 8u32, l1087)?;
    vm.set_mapped_i32(g_map, 374usize, l1088)?;
    l1089 = 1114366i64;
    l1090 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1091 = s_i32_0;
    ops::i64_store(vm, 0, l1091, 0u32, l1089)?;
    ops::i64_store(vm, 0, l1091, 8u32, l1090)?;
    vm.set_mapped_i32(g_map, 375usize, l1091)?;
    l1092 = 1114416i64;
    l1093 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1094 = s_i32_0;
    ops::i64_store(vm, 0, l1094, 0u32, l1092)?;
    ops::i64_store(vm, 0, l1094, 8u32, l1093)?;
    vm.set_mapped_i32(g_map, 376usize, l1094)?;
    l1095 = 1114419i64;
    l1096 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1097 = s_i32_0;
    ops::i64_store(vm, 0, l1097, 0u32, l1095)?;
    ops::i64_store(vm, 0, l1097, 8u32, l1096)?;
    vm.set_mapped_i32(g_map, 377usize, l1097)?;
    l1098 = 1114760i64;
    l1099 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1100 = s_i32_0;
    ops::i64_store(vm, 0, l1100, 0u32, l1098)?;
    ops::i64_store(vm, 0, l1100, 8u32, l1099)?;
    vm.set_mapped_i32(g_map, 378usize, l1100)?;
    l1101 = 1114813i64;
    l1102 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1103 = s_i32_0;
    ops::i64_store(vm, 0, l1103, 0u32, l1101)?;
    ops::i64_store(vm, 0, l1103, 8u32, l1102)?;
    vm.set_mapped_i32(g_map, 379usize, l1103)?;
    l1104 = 1114824i64;
    l1105 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1106 = s_i32_0;
    ops::i64_store(vm, 0, l1106, 0u32, l1104)?;
    ops::i64_store(vm, 0, l1106, 8u32, l1105)?;
    vm.set_mapped_i32(g_map, 380usize, l1106)?;
    l1107 = 1116848i64;
    l1108 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1109 = s_i32_0;
    ops::i64_store(vm, 0, l1109, 0u32, l1107)?;
    ops::i64_store(vm, 0, l1109, 8u32, l1108)?;
    vm.set_mapped_i32(g_map, 381usize, l1109)?;
    vm.set_mapped_i32(g_map, 382usize, -1i32)?;
    l1110 = 0i64;
    l1111 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1112 = s_i32_0;
    ops::i64_store(vm, 0, l1112, 0u32, l1110)?;
    ops::i64_store(vm, 0, l1112, 8u32, l1111)?;
    vm.set_mapped_i32(g_map, 383usize, l1112)?;
    l1113 = 8589934592i64;
    vm.deduct_1(host)?;
    l1114 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1115 = s_i32_0;
    ops::i64_store(vm, 0, l1115, 0u32, l1113)?;
    ops::i64_store(vm, 0, l1115, 8u32, l1114)?;
    vm.set_mapped_i32(g_map, 384usize, l1115)?;
    l1116 = 12884901887i64;
    l1117 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1118 = s_i32_0;
    ops::i64_store(vm, 0, l1118, 0u32, l1116)?;
    ops::i64_store(vm, 0, l1118, 8u32, l1117)?;
    vm.set_mapped_i32(g_map, 385usize, l1118)?;
    l1119 = -1i64;
    l1120 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1121 = s_i32_0;
    ops::i64_store(vm, 0, l1121, 0u32, l1119)?;
    ops::i64_store(vm, 0, l1121, 8u32, l1120)?;
    vm.set_mapped_i32(g_map, 386usize, l1121)?;
    l1122 = 1114112i64;
    l1123 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1124 = s_i32_0;
    ops::i64_store(vm, 0, l1124, 0u32, l1122)?;
    ops::i64_store(vm, 0, l1124, 8u32, l1123)?;
    vm.set_mapped_i32(g_map, 387usize, l1124)?;
    l1125 = 2228224i64;
    l1126 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1127 = s_i32_0;
    ops::i64_store(vm, 0, l1127, 0u32, l1125)?;
    ops::i64_store(vm, 0, l1127, 8u32, l1126)?;
    vm.set_mapped_i32(g_map, 388usize, l1127)?;
    l1128 = 3342336i64;
    l1129 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1130 = s_i32_0;
    ops::i64_store(vm, 0, l1130, 0u32, l1128)?;
    ops::i64_store(vm, 0, l1130, 8u32, l1129)?;
    vm.set_mapped_i32(g_map, 389usize, l1130)?;
    l1131 = 1116039i64;
    l1132 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1133 = s_i32_0;
    ops::i64_store(vm, 0, l1133, 0u32, l1131)?;
    ops::i64_store(vm, 0, l1133, 8u32, l1132)?;
    vm.set_mapped_i32(g_map, 390usize, l1133)?;
    l1134 = 15i64;
    l1135 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1136 = s_i32_0;
    ops::i64_store(vm, 0, l1136, 0u32, l1134)?;
    ops::i64_store(vm, 0, l1136, 8u32, l1135)?;
    vm.set_mapped_i32(g_map, 391usize, l1136)?;
    l1137 = 1114111i64;
    l1138 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1139 = s_i32_0;
    ops::i64_store(vm, 0, l1139, 0u32, l1137)?;
    ops::i64_store(vm, 0, l1139, 8u32, l1138)?;
    vm.set_mapped_i32(g_map, 392usize, l1139)?;
    l1140 = 55296i64;
    l1141 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1142 = s_i32_0;
    ops::i64_store(vm, 0, l1142, 0u32, l1140)?;
    ops::i64_store(vm, 0, l1142, 8u32, l1141)?;
    vm.set_mapped_i32(g_map, 393usize, l1142)?;
    l1143 = 57343i64;
    l1144 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1145 = s_i32_0;
    ops::i64_store(vm, 0, l1145, 0u32, l1143)?;
    ops::i64_store(vm, 0, l1145, 8u32, l1144)?;
    vm.set_mapped_i32(g_map, 394usize, l1145)?;
    vm.set_mapped_i32(g_map, 1usize, l0)?;
    return Ok(());
    }

    #[inline(never)]
    pub fn f_e53557bf66a6(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l3 = s_i32_0;
    ops::i32_store(vm, 0, l3, 0u32, l0)?;
    ops::i32_store(vm, 0, l3, 4u32, l1)?;
    ops::i32_store(vm, 0, l3, 8u32, l2)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, s_i32_0, l3, host)?;
    return Ok(());
    }

    #[inline(never)]
    pub fn f_db52aed80eed(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_1 = ops::i32_load(vm, 0, s_i32_1, 4u32)?;
    ops::i32_store(vm, 0, s_i32_0, 4u32, ops::i32_sub(s_i32_1, 4i32))?;
    return Ok(());
    }

    #[inline(never)]
    pub fn f_d512512941df(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = 0i32;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 48i32, host)?;
    l0 = s_i32_0;
    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 1usize, host)?;
    l1 = s_i32_0;
    'blk_1: {
        if ops::i32_eq(l1, 1114629i32) != 0 {
            ops::i32_store(vm, 0, l0, 0u32, 1i32)?;
        } else {
            'blk_2: {
                if ops::i32_ne(l1, 1114630i32) != 0 {
                    return Err(WasmTrap::Unreachable);
                }
            }
            ops::i32_store(vm, 0, l0, 0u32, 0i32)?;
        }
    }
    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 2usize, host)?;
    l4 = s_i32_0;
    ops::i32_store(vm, 0, l0, 4u32, l4)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
    ops::i32_store(vm, 0, l0, 8u32, s_i32_1)?;
    s_i32_1 = dispatch.call_p_unit_ret_i32(vm, c_map, 3usize, host)?;
    ops::i32_store(vm, 0, l0, 12u32, s_i32_1)?;
    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 4usize, host)?;
    l4 = s_i32_0;
    ops::i32_store(vm, 0, l0, 16u32, l4)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
    ops::i32_store(vm, 0, l0, 20u32, s_i32_1)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
    l2 = s_i32_0;
    'blk_3: {
        'blk_4: loop {
            vm.deduct_1(host)?;
            s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 6usize, host)?;
            if ops::i32_ne(s_i32_0, 1116317i32) != 0 {
                break 'blk_3;
            }
            s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 1usize, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
            l3 = s_i32_0;
            s_i32_1 = dispatch.call_p_unit_ret_i32(vm, c_map, 3usize, host)?;
            ops::i32_store(vm, 0, l3, 0u32, s_i32_1)?;
            s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 4usize, host)?;
            l4 = s_i32_0;
            ops::i32_store(vm, 0, l3, 4u32, l4)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
            ops::i32_store(vm, 0, l3, 8u32, s_i32_1)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l2, l3, host)?;
            continue 'blk_4;
            break 'blk_4;
        }
    }
    ops::i32_store(vm, 0, l0, 24u32, l2)?;
    'blk_5: {
        'blk_6: loop {
            vm.deduct_1(host)?;
            s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 6usize, host)?;
            if ops::i32_ne(s_i32_0, 1116318i32) != 0 {
                break 'blk_5;
            }
            s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 1usize, host)?;
            dispatch.call_p_unit_ret_void(vm, c_map, 8usize, host)?;
            continue 'blk_6;
            break 'blk_6;
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l0, 8u32)?;
    'blk_7: {
        if ops::i32_gt_u(s_i32_0, 0i32) != 0 {
            s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
            s_i32_2 = ops::i32_load(vm, 0, l0, 8u32)?;
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 9usize, 1i32, s_i32_1, s_i32_2, host)?;
        } else {
            s_i32_1 = ops::i32_load(vm, 0, l0, 16u32)?;
            s_i32_2 = ops::i32_load(vm, 0, l0, 20u32)?;
            dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 9usize, 0i32, s_i32_1, s_i32_2, host)?;
        }
    }
    s_i32_1 = dispatch.call_p_unit_ret_i32(vm, c_map, 10usize, host)?;
    ops::i32_store(vm, 0, l0, 28u32, s_i32_1)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 11usize, host)?;
    dispatch.call_p_i32_ret_void(vm, c_map, 12usize, 1116316i32, host)?;
    return Ok(l0);
    }

    #[inline(never)]
    pub fn f_bfc3c3cb881f(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = 0i32;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l1 = s_i32_0;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l1, 36i32, host)?;
    dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 2usize, l1, 4i32, 1852796513i32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 1usize, l1, 95i32, host)?;
    s_i32_1 = dispatch.call_p_unit_ret_i32(vm, c_map, 3usize, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l1, s_i32_1, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 48i32, host)?;
    l0 = s_i32_0;
    ops::i32_store(vm, 0, l0, 0u32, 0i32)?;
    ops::i32_store(vm, 0, l0, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l0, 8u32, 0i32)?;
    s_i32_1 = dispatch.call_p_unit_ret_i32(vm, c_map, 6usize, host)?;
    ops::i32_store(vm, 0, l0, 12u32, s_i32_1)?;
    s_i32_1 = ops::i32_load(vm, 0, l1, 0u32)?;
    ops::i32_store(vm, 0, l0, 16u32, s_i32_1)?;
    s_i32_1 = ops::i32_load(vm, 0, l1, 4u32)?;
    ops::i32_store(vm, 0, l0, 20u32, s_i32_1)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2 = s_i32_0;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 7usize, host)?;
            if ops::i32_ne(s_i32_0, 1116317i32) != 0 {
                break 'blk_1;
            }
            s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 8usize, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l3 = s_i32_0;
            s_i32_1 = dispatch.call_p_unit_ret_i32(vm, c_map, 6usize, host)?;
            ops::i32_store(vm, 0, l3, 0u32, s_i32_1)?;
            s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 9usize, host)?;
            l4 = s_i32_0;
            ops::i32_store(vm, 0, l3, 4u32, l4)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
            ops::i32_store(vm, 0, l3, 8u32, s_i32_1)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 10usize, l2, l3, host)?;
            continue 'blk_2;
            break 'blk_2;
        }
    }
    ops::i32_store(vm, 0, l0, 24u32, l2)?;
    s_i32_1 = ops::i32_load(vm, 0, l0, 16u32)?;
    s_i32_2 = ops::i32_load(vm, 0, l0, 20u32)?;
    dispatch.call_p_i32_i32_i32_ret_void(vm, c_map, 11usize, 0i32, s_i32_1, s_i32_2, host)?;
    s_i32_1 = dispatch.call_p_unit_ret_i32(vm, c_map, 12usize, host)?;
    ops::i32_store(vm, 0, l0, 28u32, s_i32_1)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 13usize, host)?;
    dispatch.call_p_i32_ret_void(vm, c_map, 14usize, 1116353i32, host)?;
    return Ok(l0);
    }

    #[inline(never)]
    pub fn f_2b6eb9904982(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = 0i32;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 0usize, host)?;
    l0 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 32i32, host)?;
    l1 = s_i32_0;
    'blk_1: {
        if ops::i32_eq(l0, 1114629i32) != 0 {
            ops::i32_store(vm, 0, l1, 0u32, 1i32)?;
            ops::i32_store(vm, 0, l1, 4u32, 1i32)?;
            return Ok(l1);
        }
    }
    'blk_2: {
        if ops::i32_eq(l0, 1114630i32) != 0 {
            ops::i32_store(vm, 0, l1, 0u32, 1i32)?;
            ops::i32_store(vm, 0, l1, 4u32, 0i32)?;
            return Ok(l1);
        }
    }
    'blk_3: {
        if ops::i32_eq(l0, 1114118i32) != 0 {
            s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 2usize, host)?;
            return Ok(s_i32_0);
        }
    }
    'blk_4: {
        if ops::i32_eq(l0, 1114315i32) != 0 {
            s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 3usize, host)?;
            return Ok(s_i32_0);
        }
    }
    'blk_5: {
        if ops::i32_eq(l0, 1116690i32) != 0 {
            ops::i32_store(vm, 0, l1, 0u32, 4i32)?;
            s_i32_1 = dispatch.call_p_unit_ret_i32(vm, c_map, 4usize, host)?;
            ops::i32_store(vm, 0, l1, 4u32, s_i32_1)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l2 = s_i32_0;
            'blk_6: {
                'blk_7: loop {
                    vm.deduct_1(host)?;
                    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 6usize, host)?;
                    if ops::i32_eq(s_i32_0, 1116691i32) != 0 {
                        break 'blk_6;
                    }
                    vm.enter_call()?;
                    let __call_res = Self::f_2b6eb9904982(vm, dispatch, g_map, c_map, host);
                    vm.exit_call();
                    s_i32_1 = __call_res?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l2, s_i32_1, host)?;
                    continue 'blk_7;
                    break 'blk_7;
                }
            }
            dispatch.call_p_i32_ret_void(vm, c_map, 8usize, 1116691i32, host)?;
            ops::i32_store(vm, 0, l1, 8u32, l2)?;
            return Ok(l1);
        }
    }
    'blk_8: {
        if ops::i32_eq(l0, 1116327i32) != 0 {
            s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 9usize, host)?;
            l3 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l2 = s_i32_0;
            l4 = 0i32;
            'blk_9: {
                'blk_10: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l4, l3) != 0 {
                        break 'blk_9;
                    }
                    'blk_11: {
                        if ops::i32_gt_u(l4, 0i32) != 0 {
                            dispatch.call_p_i32_ret_void(vm, c_map, 8usize, 1114424i32, host)?;
                        }
                    }
                    vm.enter_call()?;
                    let __call_res = Self::f_2b6eb9904982(vm, dispatch, g_map, c_map, host);
                    vm.exit_call();
                    s_i32_1 = __call_res?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l2, s_i32_1, host)?;
                    l4 = ops::i32_add(l4, 1i32);
                    continue 'blk_10;
                    break 'blk_10;
                }
            }
            dispatch.call_p_i32_ret_void(vm, c_map, 8usize, 1116328i32, host)?;
            ops::i32_store(vm, 0, l1, 0u32, 5i32)?;
            ops::i32_store(vm, 0, l1, 4u32, l2)?;
            return Ok(l1);
        }
    }
    'blk_12: {
        if ops::i32_eq(l0, 1116331i32) != 0 {
            s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 10usize, host)?;
            l5 = s_i32_0;
            ops::i32_store(vm, 0, l1, 0u32, 6i32)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
            ops::i32_store(vm, 0, l1, 4u32, s_i32_1)?;
            ops::i32_store(vm, 0, l1, 8u32, l5)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            ops::i32_store(vm, 0, l1, 12u32, s_i32_1)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l2 = s_i32_0;
            'blk_13: {
                'blk_14: loop {
                    vm.deduct_1(host)?;
                    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 6usize, host)?;
                    if ops::i32_eq(s_i32_0, 1116332i32) != 0 {
                        break 'blk_13;
                    }
                    vm.enter_call()?;
                    let __call_res = Self::f_2b6eb9904982(vm, dispatch, g_map, c_map, host);
                    vm.exit_call();
                    s_i32_1 = __call_res?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l2, s_i32_1, host)?;
                    continue 'blk_14;
                    break 'blk_14;
                }
            }
            dispatch.call_p_i32_ret_void(vm, c_map, 8usize, 1116332i32, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l2, host)?;
            'blk_15: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    return Err(WasmTrap::Unreachable);
                }
            }
            ops::i32_store(vm, 0, l1, 16u32, l2)?;
            return Ok(l1);
        }
    }
    'blk_16: {
        if ops::i32_eq(l0, 1116659i32) != 0 {
            ops::i32_store(vm, 0, l1, 0u32, 7i32)?;
            vm.enter_call()?;
            let __call_res = Self::f_2b6eb9904982(vm, dispatch, g_map, c_map, host);
            vm.exit_call();
            s_i32_1 = __call_res?;
            ops::i32_store(vm, 0, l1, 4u32, s_i32_1)?;
            s_i32_1 = dispatch.call_p_unit_ret_i32(vm, c_map, 9usize, host)?;
            ops::i32_store(vm, 0, l1, 8u32, s_i32_1)?;
            return Ok(l1);
        }
    }
    'blk_17: {
        if ops::i32_eq(l0, 1116660i32) != 0 {
            ops::i32_store(vm, 0, l1, 0u32, 8i32)?;
            vm.enter_call()?;
            let __call_res = Self::f_2b6eb9904982(vm, dispatch, g_map, c_map, host);
            vm.exit_call();
            s_i32_1 = __call_res?;
            ops::i32_store(vm, 0, l1, 4u32, s_i32_1)?;
            s_i32_1 = dispatch.call_p_unit_ret_i32(vm, c_map, 9usize, host)?;
            ops::i32_store(vm, 0, l1, 8u32, s_i32_1)?;
            vm.enter_call()?;
            let __call_res = Self::f_2b6eb9904982(vm, dispatch, g_map, c_map, host);
            vm.exit_call();
            s_i32_1 = __call_res?;
            ops::i32_store(vm, 0, l1, 12u32, s_i32_1)?;
            return Ok(l1);
        }
    }
    'blk_18: {
        if ops::i32_eq(l0, 1116692i32) != 0 {
            ops::i32_store(vm, 0, l1, 0u32, 9i32)?;
            s_i32_1 = dispatch.call_p_unit_ret_i32(vm, c_map, 4usize, host)?;
            ops::i32_store(vm, 0, l1, 4u32, s_i32_1)?;
            vm.enter_call()?;
            let __call_res = Self::f_2b6eb9904982(vm, dispatch, g_map, c_map, host);
            vm.exit_call();
            s_i32_1 = __call_res?;
            ops::i32_store(vm, 0, l1, 8u32, s_i32_1)?;
            return Ok(l1);
        }
    }
    'blk_19: {
        if ops::i32_eq(l0, 1116314i32) != 0 {
            ops::i32_store(vm, 0, l1, 0u32, 10i32)?;
            s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 6usize, host)?;
            'blk_20: {
                if ops::i32_eq(s_i32_0, 1114428i32) != 0 {
                    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 0usize, host)?;
                    ops::i32_store(vm, 0, l1, 4u32, 0i32)?;
                } else {
                    s_i32_1 = dispatch.call_p_unit_ret_i32(vm, c_map, 4usize, host)?;
                    ops::i32_store(vm, 0, l1, 4u32, s_i32_1)?;
                }
            }
            s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 10usize, host)?;
            l5 = s_i32_0;
            s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
            ops::i32_store(vm, 0, l1, 8u32, s_i32_1)?;
            ops::i32_store(vm, 0, l1, 12u32, l5)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            ops::i32_store(vm, 0, l1, 16u32, s_i32_1)?;
            return Ok(l1);
        }
    }
    'blk_21: {
        if ops::i32_eq(l0, 1116310i32) != 0 {
            ops::i32_store(vm, 0, l1, 0u32, 11i32)?;
            s_i32_1 = dispatch.call_p_unit_ret_i32(vm, c_map, 4usize, host)?;
            ops::i32_store(vm, 0, l1, 4u32, s_i32_1)?;
            s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 12usize, host)?;
            l5 = s_i32_0;
            ops::i32_store(vm, 0, l1, 8u32, l5)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            ops::i32_store(vm, 0, l1, 12u32, s_i32_1)?;
            s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 6usize, host)?;
            'blk_22: {
                if ops::i32_eq(s_i32_0, 1114428i32) != 0 {
                    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 0usize, host)?;
                    ops::i32_store(vm, 0, l1, 16u32, 0i32)?;
                } else {
                    vm.enter_call()?;
                    let __call_res = Self::f_2b6eb9904982(vm, dispatch, g_map, c_map, host);
                    vm.exit_call();
                    s_i32_1 = __call_res?;
                    ops::i32_store(vm, 0, l1, 16u32, s_i32_1)?;
                }
            }
            return Ok(l1);
        }
    }
    'blk_23: {
        if ops::i32_eq(l0, 1116311i32) != 0 {
            ops::i32_store(vm, 0, l1, 0u32, 12i32)?;
            s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 13usize, host)?;
            s_i32_1 = dispatch.call_p_unit_ret_i32(vm, c_map, 4usize, host)?;
            ops::i32_store(vm, 0, l1, 4u32, s_i32_1)?;
            s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 12usize, host)?;
            l5 = s_i32_0;
            ops::i32_store(vm, 0, l1, 8u32, l5)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            ops::i32_store(vm, 0, l1, 12u32, s_i32_1)?;
            vm.enter_call()?;
            let __call_res = Self::f_2b6eb9904982(vm, dispatch, g_map, c_map, host);
            vm.exit_call();
            s_i32_1 = __call_res?;
            ops::i32_store(vm, 0, l1, 16u32, s_i32_1)?;
            return Ok(l1);
        }
    }
    'blk_24: {
        if ops::i32_eq(l0, 1116313i32) != 0 {
            ops::i32_store(vm, 0, l1, 0u32, 13i32)?;
            vm.deduct_1(host)?;
            s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 6usize, host)?;
            'blk_25: {
                if ops::i32_eq(s_i32_0, 1114428i32) != 0 {
                    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 0usize, host)?;
                    ops::i32_store(vm, 0, l1, 4u32, 0i32)?;
                } else {
                    s_i32_1 = dispatch.call_p_unit_ret_i32(vm, c_map, 4usize, host)?;
                    ops::i32_store(vm, 0, l1, 4u32, s_i32_1)?;
                }
            }
            s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 12usize, host)?;
            l5 = s_i32_0;
            ops::i32_store(vm, 0, l1, 8u32, l5)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            ops::i32_store(vm, 0, l1, 12u32, s_i32_1)?;
            vm.enter_call()?;
            let __call_res = Self::f_2b6eb9904982(vm, dispatch, g_map, c_map, host);
            vm.exit_call();
            s_i32_1 = __call_res?;
            ops::i32_store(vm, 0, l1, 16u32, s_i32_1)?;
            return Ok(l1);
        }
    }
    vm.deduct_1(host)?;
    'blk_26: {
        if ops::i32_eq(l0, 1116315i32) != 0 {
            vm.set_mapped_i32(g_map, 2usize, 1i32)?;
            ops::i32_store(vm, 0, l1, 0u32, 14i32)?;
            s_i32_1 = dispatch.call_p_unit_ret_i32(vm, c_map, 14usize, host)?;
            ops::i32_store(vm, 0, l1, 4u32, s_i32_1)?;
            return Ok(l1);
        }
    }
    'blk_27: {
        if ops::i32_eq(l0, 1116323i32) != 0 {
            s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 6usize, host)?;
            'blk_28: {
                if ops::i32_eq(s_i32_0, 1116352i32) != 0 {
                    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 0usize, host)?;
                    vm.set_mapped_i32(g_map, 2usize, 1i32)?;
                    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 15usize, host)?;
                    l5 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l2 = s_i32_0;
                    'blk_29: {
                        'blk_30: loop {
                            vm.deduct_1(host)?;
                            s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 6usize, host)?;
                            if ops::i32_eq(s_i32_0, 1116324i32) != 0 {
                                break 'blk_29;
                            }
                            vm.enter_call()?;
                            let __call_res = Self::f_2b6eb9904982(vm, dispatch, g_map, c_map, host);
                            vm.exit_call();
                            s_i32_1 = __call_res?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l2, s_i32_1, host)?;
                            continue 'blk_30;
                            break 'blk_30;
                        }
                    }
                    dispatch.call_p_i32_ret_void(vm, c_map, 8usize, 1116324i32, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 32i32, host)?;
                    l3 = s_i32_0;
                    ops::i32_store(vm, 0, l3, 0u32, 14i32)?;
                    ops::i32_store(vm, 0, l3, 4u32, l5)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 32i32, host)?;
                    l4 = s_i32_0;
                    ops::i32_store(vm, 0, l4, 0u32, 15i32)?;
                    ops::i32_store(vm, 0, l4, 4u32, 0i32)?;
                    s_i32_1 = ops::i32_load(vm, 0, l5, 16u32)?;
                    ops::i32_store(vm, 0, l4, 8u32, s_i32_1)?;
                    s_i32_1 = ops::i32_load(vm, 0, l5, 20u32)?;
                    ops::i32_store(vm, 0, l4, 12u32, s_i32_1)?;
                    ops::i32_store(vm, 0, l4, 16u32, l2)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l2 = s_i32_0;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l2, l3, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l2, l4, host)?;
                    ops::i32_store(vm, 0, l1, 0u32, 16i32)?;
                    ops::i32_store(vm, 0, l1, 4u32, l2)?;
                    return Ok(l1);
                } else {
                    ops::i32_store(vm, 0, l1, 0u32, 15i32)?;
                    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 10usize, host)?;
                    l5 = s_i32_0;
                    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
                    s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
                    'blk_31: {
                        if ops::i32_and(s_i32_0, ops::i32_eq(s_i32_1, 1114711i32)) != 0 {
                            s_i32_0 = vm.get_mapped_i32(g_map, 4usize)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, s_i32_0, host)?;
                            l4 = s_i32_0;
                            'blk_32: {
                                if ops::i32_eqz(l4) != 0 {
                                    return Err(WasmTrap::Unreachable);
                                }
                            }
                            s_i32_0 = vm.get_mapped_i32(g_map, 4usize)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 16usize, s_i32_0, ops::i32_sub(l4, 1i32), host)?;
                            l3 = s_i32_0;
                            s_i32_1 = ops::i32_load(vm, 0, l3, 0u32)?;
                            ops::i32_store(vm, 0, l1, 4u32, s_i32_1)?;
                            s_i32_1 = ops::i32_load(vm, 0, l3, 4u32)?;
                            ops::i32_store(vm, 0, l1, 8u32, s_i32_1)?;
                            s_i32_1 = ops::i32_load(vm, 0, l3, 8u32)?;
                            ops::i32_store(vm, 0, l1, 12u32, s_i32_1)?;
                        } else {
                            s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
                            ops::i32_store(vm, 0, l1, 4u32, s_i32_1)?;
                            ops::i32_store(vm, 0, l1, 8u32, l5)?;
                            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
                            ops::i32_store(vm, 0, l1, 12u32, s_i32_1)?;
                        }
                    }
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l2 = s_i32_0;
                    'blk_33: {
                        'blk_34: loop {
                            vm.deduct_1(host)?;
                            s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 6usize, host)?;
                            if ops::i32_eq(s_i32_0, 1116324i32) != 0 {
                                break 'blk_33;
                            }
                            vm.enter_call()?;
                            let __call_res = Self::f_2b6eb9904982(vm, dispatch, g_map, c_map, host);
                            vm.exit_call();
                            s_i32_1 = __call_res?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l2, s_i32_1, host)?;
                            continue 'blk_34;
                            break 'blk_34;
                        }
                    }
                    dispatch.call_p_i32_ret_void(vm, c_map, 8usize, 1116324i32, host)?;
                    ops::i32_store(vm, 0, l1, 16u32, l2)?;
                    return Ok(l1);
                }
            }
        }
    }
    'blk_35: {
        if ops::i32_eq(l0, 1116325i32) != 0 {
            ops::i32_store(vm, 0, l1, 0u32, 16i32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l2 = s_i32_0;
            'blk_36: {
                'blk_37: loop {
                    vm.deduct_1(host)?;
                    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 6usize, host)?;
                    if ops::i32_eq(s_i32_0, 1116326i32) != 0 {
                        break 'blk_36;
                    }
                    vm.enter_call()?;
                    let __call_res = Self::f_2b6eb9904982(vm, dispatch, g_map, c_map, host);
                    vm.exit_call();
                    s_i32_1 = __call_res?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l2, s_i32_1, host)?;
                    continue 'blk_37;
                    break 'blk_37;
                }
            }
            dispatch.call_p_i32_ret_void(vm, c_map, 8usize, 1116326i32, host)?;
            ops::i32_store(vm, 0, l1, 4u32, l2)?;
            return Ok(l1);
        }
    }
    'blk_38: {
        if ops::i32_eq(l0, 1116560i32) != 0 {
            ops::i32_store(vm, 0, l1, 0u32, 17i32)?;
            vm.enter_call()?;
            let __call_res = Self::f_2b6eb9904982(vm, dispatch, g_map, c_map, host);
            vm.exit_call();
            s_i32_1 = __call_res?;
            ops::i32_store(vm, 0, l1, 4u32, s_i32_1)?;
            vm.enter_call()?;
            let __call_res = Self::f_2b6eb9904982(vm, dispatch, g_map, c_map, host);
            vm.exit_call();
            s_i32_1 = __call_res?;
            ops::i32_store(vm, 0, l1, 8u32, s_i32_1)?;
            vm.enter_call()?;
            let __call_res = Self::f_2b6eb9904982(vm, dispatch, g_map, c_map, host);
            vm.exit_call();
            s_i32_1 = __call_res?;
            ops::i32_store(vm, 0, l1, 12u32, s_i32_1)?;
            return Ok(l1);
        }
    }
    'blk_39: {
        if ops::i32_eq(l0, 1116561i32) != 0 {
            ops::i32_store(vm, 0, l1, 0u32, 18i32)?;
            vm.enter_call()?;
            let __call_res = Self::f_2b6eb9904982(vm, dispatch, g_map, c_map, host);
            vm.exit_call();
            s_i32_1 = __call_res?;
            ops::i32_store(vm, 0, l1, 4u32, s_i32_1)?;
            vm.enter_call()?;
            let __call_res = Self::f_2b6eb9904982(vm, dispatch, g_map, c_map, host);
            vm.exit_call();
            s_i32_1 = __call_res?;
            ops::i32_store(vm, 0, l1, 8u32, s_i32_1)?;
            return Ok(l1);
        }
    }
    'blk_40: {
        if ops::i32_eq(l0, 1116562i32) != 0 {
            ops::i32_store(vm, 0, l1, 0u32, 19i32)?;
            s_i32_1 = dispatch.call_p_unit_ret_i32(vm, c_map, 4usize, host)?;
            ops::i32_store(vm, 0, l1, 4u32, s_i32_1)?;
            s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 12usize, host)?;
            l5 = s_i32_0;
            ops::i32_store(vm, 0, l1, 8u32, l5)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            ops::i32_store(vm, 0, l1, 12u32, s_i32_1)?;
            vm.enter_call()?;
            let __call_res = Self::f_2b6eb9904982(vm, dispatch, g_map, c_map, host);
            vm.exit_call();
            s_i32_1 = __call_res?;
            ops::i32_store(vm, 0, l1, 16u32, s_i32_1)?;
            vm.enter_call()?;
            let __call_res = Self::f_2b6eb9904982(vm, dispatch, g_map, c_map, host);
            vm.exit_call();
            s_i32_1 = __call_res?;
            ops::i32_store(vm, 0, l1, 20u32, s_i32_1)?;
            return Ok(l1);
        }
    }
    'blk_41: {
        if ops::i32_eq(l0, 1116563i32) != 0 {
            ops::i32_store(vm, 0, l1, 0u32, 20i32)?;
            return Ok(l1);
        }
    }
    'blk_42: {
        if ops::i32_eq(l0, 1116564i32) != 0 {
            ops::i32_store(vm, 0, l1, 0u32, 21i32)?;
            return Ok(l1);
        }
    }
    'blk_43: {
        if ops::i32_eq(l0, 1116565i32) != 0 {
            ops::i32_store(vm, 0, l1, 0u32, 22i32)?;
            s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 6usize, host)?;
            'blk_44: {
                if ops::i32_eq(s_i32_0, 1114428i32) != 0 {
                    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 0usize, host)?;
                    ops::i32_store(vm, 0, l1, 4u32, 0i32)?;
                } else {
                    vm.enter_call()?;
                    let __call_res = Self::f_2b6eb9904982(vm, dispatch, g_map, c_map, host);
                    vm.exit_call();
                    s_i32_1 = __call_res?;
                    ops::i32_store(vm, 0, l1, 4u32, s_i32_1)?;
                }
            }
            return Ok(l1);
        }
    }
    'blk_45: {
        if ops::i32_eq(l0, 1116566i32) != 0 {
            ops::i32_store(vm, 0, l1, 0u32, 23i32)?;
            return Ok(l1);
        }
    }
    'blk_46: {
        if ops::i32_eq(l0, 1116567i32) != 0 {
            ops::i32_store(vm, 0, l1, 0u32, 24i32)?;
            return Ok(l1);
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 17usize, l0, host)?;
    'blk_47: {
        if s_i32_0 != 0 {
            ops::i32_store(vm, 0, l1, 0u32, 25i32)?;
            ops::i32_store(vm, 0, l1, 4u32, l0)?;
            vm.enter_call()?;
            let __call_res = Self::f_2b6eb9904982(vm, dispatch, g_map, c_map, host);
            vm.exit_call();
            s_i32_1 = __call_res?;
            ops::i32_store(vm, 0, l1, 8u32, s_i32_1)?;
            return Ok(l1);
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 18usize, l0, host)?;
    'blk_48: {
        if s_i32_0 != 0 {
            ops::i32_store(vm, 0, l1, 0u32, 26i32)?;
            ops::i32_store(vm, 0, l1, 4u32, l0)?;
            vm.enter_call()?;
            let __call_res = Self::f_2b6eb9904982(vm, dispatch, g_map, c_map, host);
            vm.exit_call();
            s_i32_1 = __call_res?;
            ops::i32_store(vm, 0, l1, 8u32, s_i32_1)?;
            vm.enter_call()?;
            let __call_res = Self::f_2b6eb9904982(vm, dispatch, g_map, c_map, host);
            vm.exit_call();
            s_i32_1 = __call_res?;
            ops::i32_store(vm, 0, l1, 12u32, s_i32_1)?;
            return Ok(l1);
        }
    }
    'blk_49: {
        if ops::i32_or(ops::i32_eq(l0, 1116657i32), ops::i32_eq(l0, 1116696i32)) != 0 {
            ops::i32_store(vm, 0, l1, 0u32, 27i32)?;
            ops::i32_store(vm, 0, l1, 4u32, l0)?;
            vm.enter_call()?;
            let __call_res = Self::f_2b6eb9904982(vm, dispatch, g_map, c_map, host);
            vm.exit_call();
            s_i32_1 = __call_res?;
            ops::i32_store(vm, 0, l1, 8u32, s_i32_1)?;
            vm.deduct_1(host)?;
            vm.enter_call()?;
            let __call_res = Self::f_2b6eb9904982(vm, dispatch, g_map, c_map, host);
            vm.exit_call();
            s_i32_1 = __call_res?;
            ops::i32_store(vm, 0, l1, 12u32, s_i32_1)?;
            vm.enter_call()?;
            let __call_res = Self::f_2b6eb9904982(vm, dispatch, g_map, c_map, host);
            vm.exit_call();
            s_i32_1 = __call_res?;
            ops::i32_store(vm, 0, l1, 16u32, s_i32_1)?;
            return Ok(l1);
        }
    }
    'blk_50: {
        if ops::i32_eq(l0, 1116653i32) != 0 {
            ops::i32_store(vm, 0, l1, 0u32, 28i32)?;
            vm.enter_call()?;
            let __call_res = Self::f_2b6eb9904982(vm, dispatch, g_map, c_map, host);
            vm.exit_call();
            s_i32_1 = __call_res?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l1, 4u32, s_i32_1)?;
            s_i32_1 = dispatch.call_p_unit_ret_i32(vm, c_map, 4usize, host)?;
            ops::i32_store(vm, 0, l1, 8u32, s_i32_1)?;
            return Ok(l1);
        }
    }
    'blk_51: {
        if ops::i32_eq(l0, 1116654i32) != 0 {
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l1, 0u32, 29i32)?;
            vm.enter_call()?;
            let __call_res = Self::f_2b6eb9904982(vm, dispatch, g_map, c_map, host);
            vm.exit_call();
            s_i32_1 = __call_res?;
            ops::i32_store(vm, 0, l1, 4u32, s_i32_1)?;
            s_i32_1 = dispatch.call_p_unit_ret_i32(vm, c_map, 4usize, host)?;
            ops::i32_store(vm, 0, l1, 8u32, s_i32_1)?;
            return Ok(l1);
        }
    }
    return Err(WasmTrap::Unreachable);
    }

    #[inline(never)]
    pub fn f_606531429a4e(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    'blk_1: {
        if ops::i32_eqz(l0) != 0 {
            return Ok(());
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l0, 0u32)?;
    l4 = s_i32_0;
    'blk_2: {
        if ops::i32_eq(l4, 10i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l0, 8u32)?;
            'blk_3: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    s_i32_1 = ops::i32_load(vm, 0, l0, 12u32)?;
                    s_i32_2 = ops::i32_load(vm, 0, l0, 16u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 0usize, l1, s_i32_1, s_i32_2, host)?;
                    'blk_4: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            s_i32_1 = ops::i32_load(vm, 0, l0, 12u32)?;
                            s_i32_2 = ops::i32_load(vm, 0, l0, 16u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 1usize, l2, s_i32_1, s_i32_2, host)?;
                        }
                    }
                }
            }
            return Ok(());
        }
    }
    'blk_5: {
        if ops::i32_eq(l4, 13i32) != 0 {
            s_i32_1 = ops::i32_load(vm, 0, l0, 8u32)?;
            s_i32_2 = ops::i32_load(vm, 0, l0, 12u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 0usize, l1, s_i32_1, s_i32_2, host)?;
            'blk_6: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    s_i32_1 = ops::i32_load(vm, 0, l0, 8u32)?;
                    s_i32_2 = ops::i32_load(vm, 0, l0, 12u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 1usize, l2, s_i32_1, s_i32_2, host)?;
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l0, 16u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_606531429a4e(vm, dispatch, g_map, c_map, s_i32_0, l1, l2, l3, host);
            vm.exit_call();
            __call_res?;
            return Ok(());
        }
    }
    'blk_7: {
        if ops::i32_eq(l4, 15i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
            'blk_8: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    s_i32_1 = ops::i32_load(vm, 0, l0, 8u32)?;
                    s_i32_2 = ops::i32_load(vm, 0, l0, 12u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 1usize, l3, s_i32_1, s_i32_2, host)?;
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l0, 16u32)?;
            l5 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l5, host)?;
            l6 = s_i32_0;
            l7 = 0i32;
            'blk_9: {
                'blk_10: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l7, l6) != 0 {
                        break 'blk_9;
                    }
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l5, l7, host)?;
                    vm.enter_call()?;
                    let __call_res = Self::f_606531429a4e(vm, dispatch, g_map, c_map, s_i32_0, l1, l2, l3, host);
                    vm.exit_call();
                    __call_res?;
                    l7 = ops::i32_add(l7, 1i32);
                    continue 'blk_10;
                    break 'blk_10;
                }
            }
            return Ok(());
        }
    }
    'blk_11: {
        if ops::i32_or(ops::i32_eq(l4, 4i32), ops::i32_eq(l4, 6i32)) != 0 {
            'blk_12: {
                if ops::i32_eq(l4, 4i32) != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l0, 8u32)?;
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l0, 16u32)?;
                }
            }
            l5 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l5, host)?;
            l6 = s_i32_0;
            l7 = 0i32;
            'blk_13: {
                'blk_14: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l7, l6) != 0 {
                        break 'blk_13;
                    }
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l5, l7, host)?;
                    vm.enter_call()?;
                    let __call_res = Self::f_606531429a4e(vm, dispatch, g_map, c_map, s_i32_0, l1, l2, l3, host);
                    vm.exit_call();
                    __call_res?;
                    l7 = ops::i32_add(l7, 1i32);
                    continue 'blk_14;
                    break 'blk_14;
                }
            }
            return Ok(());
        }
    }
    'blk_15: {
        if ops::i32_eq(l4, 5i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
            l5 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l5, host)?;
            l6 = s_i32_0;
            l7 = 0i32;
            'blk_16: {
                'blk_17: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l7, l6) != 0 {
                        break 'blk_16;
                    }
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l5, l7, host)?;
                    vm.enter_call()?;
                    let __call_res = Self::f_606531429a4e(vm, dispatch, g_map, c_map, s_i32_0, l1, l2, l3, host);
                    vm.exit_call();
                    __call_res?;
                    l7 = ops::i32_add(l7, 1i32);
                    continue 'blk_17;
                    break 'blk_17;
                }
            }
            return Ok(());
        }
    }
    'blk_18: {
        if ops::i32_eq(l4, 16i32) != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l1, host)?;
            l9 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
            l5 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l5, host)?;
            l6 = s_i32_0;
            l7 = 0i32;
            'blk_19: {
                'blk_20: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l7, l6) != 0 {
                        break 'blk_19;
                    }
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l5, l7, host)?;
                    l8 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l8, 0u32)?;
                    s_i32_1 = ops::i32_load(vm, 0, l8, 0u32)?;
                    'blk_21: {
                        if ops::i32_or(ops::i32_eq(s_i32_0, 11i32), ops::i32_eq(s_i32_1, 12i32)) != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l8, 16u32)?;
                            vm.enter_call()?;
                            let __call_res = Self::f_606531429a4e(vm, dispatch, g_map, c_map, s_i32_0, l9, l2, l3, host);
                            vm.exit_call();
                            __call_res?;
                            s_i32_1 = ops::i32_load(vm, 0, l8, 8u32)?;
                            s_i32_2 = ops::i32_load(vm, 0, l8, 12u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 1usize, l9, s_i32_1, s_i32_2, host)?;
                        } else {
                            vm.enter_call()?;
                            let __call_res = Self::f_606531429a4e(vm, dispatch, g_map, c_map, l8, l9, l2, l3, host);
                            vm.exit_call();
                            __call_res?;
                        }
                    }
                    l7 = ops::i32_add(l7, 1i32);
                    continue 'blk_20;
                    break 'blk_20;
                }
            }
            return Ok(());
        }
    }
    'blk_22: {
        if ops::i32_eq(l4, 14i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
            l11 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l1, host)?;
            l10 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l11, 24u32)?;
            l12 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l12, host)?;
            l13 = s_i32_0;
            l14 = 0i32;
            'blk_23: {
                'blk_24: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l14, l13) != 0 {
                        break 'blk_23;
                    }
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, l12, l14, host)?;
                    l15 = s_i32_0;
                    s_i32_1 = ops::i32_load(vm, 0, l15, 4u32)?;
                    s_i32_2 = ops::i32_load(vm, 0, l15, 8u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 1usize, l10, s_i32_1, s_i32_2, host)?;
                    l14 = ops::i32_add(l14, 1i32);
                    continue 'blk_24;
                    break 'blk_24;
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l11, 28u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_606531429a4e(vm, dispatch, g_map, c_map, s_i32_0, l10, l2, l3, host);
            vm.exit_call();
            __call_res?;
            return Ok(());
        }
    }
    'blk_25: {
        if ops::i32_eq(l4, 19i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l0, 16u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_606531429a4e(vm, dispatch, g_map, c_map, s_i32_0, l1, l2, l3, host);
            vm.exit_call();
            __call_res?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l1, host)?;
            l9 = s_i32_0;
            s_i32_1 = ops::i32_load(vm, 0, l0, 8u32)?;
            s_i32_2 = ops::i32_load(vm, 0, l0, 12u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 1usize, l9, s_i32_1, s_i32_2, host)?;
            s_i32_0 = ops::i32_load(vm, 0, l0, 20u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_606531429a4e(vm, dispatch, g_map, c_map, s_i32_0, l9, l2, l3, host);
            vm.exit_call();
            __call_res?;
            return Ok(());
        }
    }
    'blk_26: {
        if ops::i32_or(ops::i32_eq(l4, 11i32), ops::i32_eq(l4, 12i32)) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l0, 16u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_606531429a4e(vm, dispatch, g_map, c_map, s_i32_0, l1, l2, l3, host);
            vm.exit_call();
            __call_res?;
            return Ok(());
        }
    }
    'blk_27: {
        if ops::i32_or(ops::i32_eq(l4, 7i32), ops::i32_or(ops::i32_eq(l4, 28i32), ops::i32_eq(l4, 29i32))) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_606531429a4e(vm, dispatch, g_map, c_map, s_i32_0, l1, l2, l3, host);
            vm.exit_call();
            __call_res?;
            return Ok(());
        }
    }
    'blk_28: {
        if ops::i32_or(ops::i32_eq(l4, 9i32), ops::i32_eq(l4, 25i32)) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l0, 8u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_606531429a4e(vm, dispatch, g_map, c_map, s_i32_0, l1, l2, l3, host);
            vm.exit_call();
            __call_res?;
            return Ok(());
        }
    }
    'blk_29: {
        if ops::i32_eq(l4, 22i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_606531429a4e(vm, dispatch, g_map, c_map, s_i32_0, l1, l2, l3, host);
            vm.exit_call();
            __call_res?;
            return Ok(());
        }
    }
    'blk_30: {
        if ops::i32_eq(l4, 8i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
            vm.deduct_1(host)?;
            vm.enter_call()?;
            let __call_res = Self::f_606531429a4e(vm, dispatch, g_map, c_map, s_i32_0, l1, l2, l3, host);
            vm.exit_call();
            __call_res?;
            s_i32_0 = ops::i32_load(vm, 0, l0, 12u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_606531429a4e(vm, dispatch, g_map, c_map, s_i32_0, l1, l2, l3, host);
            vm.exit_call();
            __call_res?;
            return Ok(());
        }
    }
    'blk_31: {
        if ops::i32_eq(l4, 18i32) != 0 {
            vm.deduct_1(host)?;
            s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_606531429a4e(vm, dispatch, g_map, c_map, s_i32_0, l1, l2, l3, host);
            vm.exit_call();
            __call_res?;
            s_i32_0 = ops::i32_load(vm, 0, l0, 8u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_606531429a4e(vm, dispatch, g_map, c_map, s_i32_0, l1, l2, l3, host);
            vm.exit_call();
            __call_res?;
            return Ok(());
        }
    }
    vm.deduct_1(host)?;
    'blk_32: {
        if ops::i32_eq(l4, 26i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l0, 8u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_606531429a4e(vm, dispatch, g_map, c_map, s_i32_0, l1, l2, l3, host);
            vm.exit_call();
            __call_res?;
            s_i32_0 = ops::i32_load(vm, 0, l0, 12u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_606531429a4e(vm, dispatch, g_map, c_map, s_i32_0, l1, l2, l3, host);
            vm.exit_call();
            __call_res?;
            return Ok(());
        }
    }
    'blk_33: {
        if ops::i32_eq(l4, 17i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_606531429a4e(vm, dispatch, g_map, c_map, s_i32_0, l1, l2, l3, host);
            vm.exit_call();
            __call_res?;
            s_i32_0 = ops::i32_load(vm, 0, l0, 8u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_606531429a4e(vm, dispatch, g_map, c_map, s_i32_0, l1, l2, l3, host);
            vm.exit_call();
            __call_res?;
            s_i32_0 = ops::i32_load(vm, 0, l0, 12u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_606531429a4e(vm, dispatch, g_map, c_map, s_i32_0, l1, l2, l3, host);
            vm.exit_call();
            __call_res?;
            return Ok(());
        }
    }
    'blk_34: {
        if ops::i32_eq(l4, 27i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l0, 8u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_606531429a4e(vm, dispatch, g_map, c_map, s_i32_0, l1, l2, l3, host);
            vm.exit_call();
            __call_res?;
            s_i32_0 = ops::i32_load(vm, 0, l0, 12u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_606531429a4e(vm, dispatch, g_map, c_map, s_i32_0, l1, l2, l3, host);
            vm.exit_call();
            __call_res?;
            s_i32_0 = ops::i32_load(vm, 0, l0, 16u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_606531429a4e(vm, dispatch, g_map, c_map, s_i32_0, l1, l2, l3, host);
            vm.exit_call();
            __call_res?;
            return Ok(());
        }
    }
    return Ok(());
    }

    #[inline(never)]
    pub fn f_f6d2ef4f3f2e(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    'blk_1: {
        if ops::i32_eqz(l0) != 0 {
            return Ok(0i32);
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l0, 0u32)?;
    l3 = s_i32_0;
    'blk_2: {
        if ops::i32_eq(l3, 13i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l0, 8u32)?;
            s_i32_1 = ops::i32_load(vm, 0, l0, 12u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 0usize, s_i32_0, s_i32_1, l1, l2, host)?;
            'blk_3: {
                if s_i32_0 != 0 {
                    return Ok(1i32);
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l0, 16u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_f6d2ef4f3f2e(vm, dispatch, g_map, c_map, s_i32_0, l1, l2, host);
            vm.exit_call();
            s_i32_0 = __call_res?;
            return Ok(s_i32_0);
        }
    }
    'blk_4: {
        if ops::i32_eq(l3, 16i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
            l4 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l4, host)?;
            l5 = s_i32_0;
            l6 = 0i32;
            'blk_5: {
                'blk_6: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l6, l5) != 0 {
                        break 'blk_5;
                    }
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l4, l6, host)?;
                    l7 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l7, 0u32)?;
                    s_i32_1 = ops::i32_load(vm, 0, l7, 0u32)?;
                    'blk_7: {
                        if ops::i32_or(ops::i32_eq(s_i32_0, 11i32), ops::i32_eq(s_i32_1, 12i32)) != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l7, 16u32)?;
                            vm.enter_call()?;
                            let __call_res = Self::f_f6d2ef4f3f2e(vm, dispatch, g_map, c_map, s_i32_0, l1, l2, host);
                            vm.exit_call();
                            s_i32_0 = __call_res?;
                            'blk_8: {
                                if s_i32_0 != 0 {
                                    return Ok(1i32);
                                }
                            }
                            s_i32_0 = ops::i32_load(vm, 0, l7, 8u32)?;
                            s_i32_1 = ops::i32_load(vm, 0, l7, 12u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 0usize, s_i32_0, s_i32_1, l1, l2, host)?;
                            'blk_9: {
                                if s_i32_0 != 0 {
                                    return Ok(0i32);
                                }
                            }
                        } else {
                            vm.enter_call()?;
                            let __call_res = Self::f_f6d2ef4f3f2e(vm, dispatch, g_map, c_map, l7, l1, l2, host);
                            vm.exit_call();
                            s_i32_0 = __call_res?;
                            'blk_10: {
                                if s_i32_0 != 0 {
                                    return Ok(1i32);
                                }
                            }
                        }
                    }
                    l6 = ops::i32_add(l6, 1i32);
                    continue 'blk_6;
                    break 'blk_6;
                }
            }
            return Ok(0i32);
        }
    }
    'blk_11: {
        if ops::i32_eq(l3, 14i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
            l8 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l8, 24u32)?;
            l9 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l9, host)?;
            l10 = s_i32_0;
            l6 = 0i32;
            'blk_12: {
                'blk_13: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l6, l10) != 0 {
                        break 'blk_12;
                    }
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l9, l6, host)?;
                    l11 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l11, 4u32)?;
                    s_i32_1 = ops::i32_load(vm, 0, l11, 8u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 0usize, s_i32_0, s_i32_1, l1, l2, host)?;
                    'blk_14: {
                        if s_i32_0 != 0 {
                            return Ok(0i32);
                        }
                    }
                    l6 = ops::i32_add(l6, 1i32);
                    continue 'blk_13;
                    break 'blk_13;
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l8, 28u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_f6d2ef4f3f2e(vm, dispatch, g_map, c_map, s_i32_0, l1, l2, host);
            vm.exit_call();
            s_i32_0 = __call_res?;
            return Ok(s_i32_0);
        }
    }
    'blk_15: {
        if ops::i32_eq(l3, 19i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l0, 16u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_f6d2ef4f3f2e(vm, dispatch, g_map, c_map, s_i32_0, l1, l2, host);
            vm.exit_call();
            s_i32_0 = __call_res?;
            'blk_16: {
                if s_i32_0 != 0 {
                    return Ok(1i32);
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l0, 8u32)?;
            s_i32_1 = ops::i32_load(vm, 0, l0, 12u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 0usize, s_i32_0, s_i32_1, l1, l2, host)?;
            'blk_17: {
                if s_i32_0 != 0 {
                    return Ok(0i32);
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l0, 20u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_f6d2ef4f3f2e(vm, dispatch, g_map, c_map, s_i32_0, l1, l2, host);
            vm.exit_call();
            s_i32_0 = __call_res?;
            return Ok(s_i32_0);
        }
    }
    'blk_18: {
        if ops::i32_or(ops::i32_eq(l3, 15i32), ops::i32_eq(l3, 6i32)) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l0, 16u32)?;
            l4 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l4, host)?;
            l5 = s_i32_0;
            l6 = 0i32;
            'blk_19: {
                'blk_20: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l6, l5) != 0 {
                        break 'blk_19;
                    }
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l4, l6, host)?;
                    vm.enter_call()?;
                    let __call_res = Self::f_f6d2ef4f3f2e(vm, dispatch, g_map, c_map, s_i32_0, l1, l2, host);
                    vm.exit_call();
                    s_i32_0 = __call_res?;
                    'blk_21: {
                        if s_i32_0 != 0 {
                            return Ok(1i32);
                        }
                    }
                    l6 = ops::i32_add(l6, 1i32);
                    continue 'blk_20;
                    break 'blk_20;
                }
            }
            return Ok(0i32);
        }
    }
    'blk_22: {
        if ops::i32_or(ops::i32_eq(l3, 4i32), ops::i32_eq(l3, 5i32)) != 0 {
            'blk_23: {
                if ops::i32_eq(l3, 4i32) != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l0, 8u32)?;
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
                }
            }
            l4 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l4, host)?;
            l5 = s_i32_0;
            l6 = 0i32;
            'blk_24: {
                'blk_25: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l6, l5) != 0 {
                        break 'blk_24;
                    }
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 2usize, l4, l6, host)?;
                    vm.enter_call()?;
                    let __call_res = Self::f_f6d2ef4f3f2e(vm, dispatch, g_map, c_map, s_i32_0, l1, l2, host);
                    vm.exit_call();
                    s_i32_0 = __call_res?;
                    'blk_26: {
                        if s_i32_0 != 0 {
                            return Ok(1i32);
                        }
                    }
                    l6 = ops::i32_add(l6, 1i32);
                    continue 'blk_25;
                    break 'blk_25;
                }
            }
            return Ok(0i32);
        }
    }
    'blk_27: {
        if ops::i32_or(ops::i32_eq(l3, 11i32), ops::i32_eq(l3, 12i32)) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l0, 16u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_f6d2ef4f3f2e(vm, dispatch, g_map, c_map, s_i32_0, l1, l2, host);
            vm.exit_call();
            s_i32_0 = __call_res?;
            return Ok(s_i32_0);
        }
    }
    'blk_28: {
        if ops::i32_or(ops::i32_eq(l3, 7i32), ops::i32_or(ops::i32_eq(l3, 28i32), ops::i32_or(ops::i32_eq(l3, 29i32), ops::i32_eq(l3, 22i32)))) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_f6d2ef4f3f2e(vm, dispatch, g_map, c_map, s_i32_0, l1, l2, host);
            vm.exit_call();
            s_i32_0 = __call_res?;
            return Ok(s_i32_0);
        }
    }
    'blk_29: {
        if ops::i32_or(ops::i32_eq(l3, 9i32), ops::i32_eq(l3, 25i32)) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l0, 8u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_f6d2ef4f3f2e(vm, dispatch, g_map, c_map, s_i32_0, l1, l2, host);
            vm.exit_call();
            s_i32_0 = __call_res?;
            return Ok(s_i32_0);
        }
    }
    'blk_30: {
        if ops::i32_eq(l3, 8i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_f6d2ef4f3f2e(vm, dispatch, g_map, c_map, s_i32_0, l1, l2, host);
            vm.exit_call();
            s_i32_0 = __call_res?;
            s_i32_1 = ops::i32_load(vm, 0, l0, 12u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_f6d2ef4f3f2e(vm, dispatch, g_map, c_map, s_i32_1, l1, l2, host);
            vm.exit_call();
            s_i32_1 = __call_res?;
            return Ok(ops::i32_or(s_i32_0, s_i32_1));
        }
    }
    'blk_31: {
        if ops::i32_eq(l3, 18i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_f6d2ef4f3f2e(vm, dispatch, g_map, c_map, s_i32_0, l1, l2, host);
            vm.exit_call();
            s_i32_0 = __call_res?;
            s_i32_1 = ops::i32_load(vm, 0, l0, 8u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_f6d2ef4f3f2e(vm, dispatch, g_map, c_map, s_i32_1, l1, l2, host);
            vm.exit_call();
            s_i32_1 = __call_res?;
            return Ok(ops::i32_or(s_i32_0, s_i32_1));
        }
    }
    'blk_32: {
        if ops::i32_eq(l3, 26i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l0, 8u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_f6d2ef4f3f2e(vm, dispatch, g_map, c_map, s_i32_0, l1, l2, host);
            vm.exit_call();
            s_i32_0 = __call_res?;
            s_i32_1 = ops::i32_load(vm, 0, l0, 12u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_f6d2ef4f3f2e(vm, dispatch, g_map, c_map, s_i32_1, l1, l2, host);
            vm.exit_call();
            s_i32_1 = __call_res?;
            return Ok(ops::i32_or(s_i32_0, s_i32_1));
        }
    }
    'blk_33: {
        if ops::i32_eq(l3, 17i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_f6d2ef4f3f2e(vm, dispatch, g_map, c_map, s_i32_0, l1, l2, host);
            vm.exit_call();
            s_i32_0 = __call_res?;
            s_i32_1 = ops::i32_load(vm, 0, l0, 8u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_f6d2ef4f3f2e(vm, dispatch, g_map, c_map, s_i32_1, l1, l2, host);
            vm.exit_call();
            s_i32_1 = __call_res?;
            s_i32_2 = ops::i32_load(vm, 0, l0, 12u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_f6d2ef4f3f2e(vm, dispatch, g_map, c_map, s_i32_2, l1, l2, host);
            vm.exit_call();
            s_i32_2 = __call_res?;
            return Ok(ops::i32_or(s_i32_0, ops::i32_or(s_i32_1, s_i32_2)));
        }
    }
    vm.deduct_1(host)?;
    'blk_34: {
        if ops::i32_eq(l3, 27i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l0, 8u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_f6d2ef4f3f2e(vm, dispatch, g_map, c_map, s_i32_0, l1, l2, host);
            vm.exit_call();
            s_i32_0 = __call_res?;
            s_i32_1 = ops::i32_load(vm, 0, l0, 12u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_f6d2ef4f3f2e(vm, dispatch, g_map, c_map, s_i32_1, l1, l2, host);
            vm.exit_call();
            s_i32_1 = __call_res?;
            s_i32_2 = ops::i32_load(vm, 0, l0, 16u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_f6d2ef4f3f2e(vm, dispatch, g_map, c_map, s_i32_2, l1, l2, host);
            vm.exit_call();
            s_i32_2 = __call_res?;
            return Ok(ops::i32_or(s_i32_0, ops::i32_or(s_i32_1, s_i32_2)));
        }
    }
    return Ok(0i32);
    }

    #[inline(never)]
    pub fn f_3f35394f3961(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = 0i32;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    s_i32_0 = ops::i32_load(vm, 0, 0i32, 0u32)?;
    l0 = s_i32_0;
    s_i32_1 = ops::i32_load(vm, 0, 4i32, 0u32)?;
    l1 = ops::i32_add(l0, s_i32_1);
    'blk_1: {
        if ops::i32_lt_u(l1, l0) != 0 {
            return Err(WasmTrap::Unreachable);
        }
    }
    s_i32_0 = vm.memory_size(0)?;
    vm.set_mapped_i32(g_map, 0usize, ops::i32_shl(s_i32_0, 16i32))?;
    'blk_2: {
        if ops::i32_gt_u(l1, 256i32) != 0 {
            s_i32_0 = l1;
        } else {
            s_i32_0 = 256i32;
        }
    }
    vm.set_mapped_i32(g_map, 1usize, ops::i32_and(ops::i32_add(s_i32_0, 15i32), -16i32))?;
    vm.set_mapped_i32(g_map, 2usize, l0)?;
    vm.set_mapped_i32(g_map, 3usize, l1)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 64i32, host)?;
    vm.set_mapped_i32(g_map, 4usize, s_i32_0)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 32i32, host)?;
    vm.set_mapped_i32(g_map, 5usize, s_i32_0)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 64i32, host)?;
    vm.set_mapped_i32(g_map, 6usize, s_i32_0)?;
    vm.set_mapped_i32(g_map, 7usize, 0i32)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 64i32, host)?;
    vm.set_mapped_i32(g_map, 8usize, s_i32_0)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 32i32, host)?;
    vm.set_mapped_i32(g_map, 9usize, s_i32_0)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    vm.set_mapped_i32(g_map, 10usize, s_i32_0)?;
    vm.set_mapped_i32(g_map, 11usize, 0i32)?;
    vm.set_mapped_i32(g_map, 12usize, 0i32)?;
    vm.set_mapped_i32(g_map, 13usize, 1i32)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    vm.set_mapped_i32(g_map, 14usize, s_i32_0)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 1usize, host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 2usize, host)?;
    l2 = 0i32;
    'blk_3: {
        'blk_4: loop {
            vm.deduct_1(host)?;
            dispatch.call_p_unit_ret_void(vm, c_map, 3usize, host)?;
            s_i32_0 = vm.get_mapped_i32(g_map, 2usize)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 3usize)?;
            if ops::i32_ge_u(s_i32_0, s_i32_1) != 0 {
                break 'blk_3;
            }
            s_i32_0 = vm.get_mapped_i32(g_map, 10usize)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l2, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, s_i32_0, s_i32_1, host)?;
            l2 = ops::i32_add(l2, 1i32);
            continue 'blk_4;
            break 'blk_4;
        }
    }
    s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
    s_i32_2 = vm.get_mapped_i32(g_map, 3usize)?;
    'blk_5: {
        if ops::i32_or(ops::i32_eqz(l2), ops::i32_ne(s_i32_1, s_i32_2)) != 0 {
            return Err(WasmTrap::Unreachable);
        }
    }
    dispatch.call_p_unit_ret_void(vm, c_map, 6usize, host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 7usize, host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 8usize, host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 9usize, host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 10usize, host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 11usize, host)?;
    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 12usize, host)?;
    l3 = s_i32_0;
    ops::i32_store(vm, 0, 8i32, 0u32, l3)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 15usize)?;
    ops::i32_store(vm, 0, 12i32, 0u32, s_i32_1)?;
    return Ok(0i32);
    }

    #[inline(never)]
    pub fn f_ae92d5ac78e1(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = 0i64;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i64 = 0i64;
    let mut l6: i32 = 0i32;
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
    let mut l61: i64 = 0i64;
    let mut l62: i32 = 0i32;
    let mut l63: i32 = 0i32;
    let mut l64: i32 = 0i32;
    let mut l65: i32 = 0i32;
    let mut l66: i32 = 0i32;
    let mut l67: i64 = 0i64;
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
    let mut l81: i32 = 0i32;
    let mut l82: i32 = 0i32;
    let mut l83: i64 = 0i64;
    let mut l84: i32 = 0i32;
    let mut l85: i32 = 0i32;
    let mut l86: i32 = 0i32;
    let mut l87: i64 = 0i64;
    let mut l88: i64 = 0i64;
    let mut l89: i64 = 0i64;
    let mut l90: i32 = 0i32;
    let mut l91: i64 = 0i64;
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
    let mut l102: i64 = 0i64;
    let mut l103: i32 = 0i32;
    let mut l104: i32 = 0i32;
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
    let mut l130: i64 = 0i64;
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
    let mut l144: i64 = 0i64;
    let mut l145: i32 = 0i32;
    let mut l146: i32 = 0i32;
    let mut l147: i32 = 0i32;
    let mut l148: i32 = 0i32;
    let mut l149: i64 = 0i64;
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
    let mut l176: i32 = 0i32;
    let mut l177: i32 = 0i32;
    let mut l178: i32 = 0i32;
    let mut l179: i64 = 0i64;
    let mut l180: i32 = 0i32;
    let mut l181: i32 = 0i32;
    let mut l182: i64 = 0i64;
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
    let mut l197: i64 = 0i64;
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
    let mut l210: i64 = 0i64;
    let mut l211: i32 = 0i32;
    let mut l212: i32 = 0i32;
    let mut l213: i64 = 0i64;
    let mut l214: i32 = 0i32;
    let mut l215: i64 = 0i64;
    let mut l216: i32 = 0i32;
    let mut l217: i32 = 0i32;
    let mut l218: i32 = 0i32;
    let mut l219: i32 = 0i32;
    let mut l220: i32 = 0i32;
    let mut l221: i32 = 0i32;
    let mut l222: i32 = 0i32;
    let mut l223: i32 = 0i32;
    let mut l224: i64 = 0i64;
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
    let mut l247: i32 = 0i32;
    let mut l248: i32 = 0i32;
    let mut l249: i32 = 0i32;
    let mut l250: i32 = 0i32;
    let mut l251: i32 = 0i32;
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
    let mut l269: i32 = 0i32;
    let mut l270: i32 = 0i32;
    let mut l271: i32 = 0i32;
    let mut l272: i32 = 0i32;
    let mut l273: i32 = 0i32;
    let mut l274: i32 = 0i32;
    let mut l275: i64 = 0i64;
    let mut l276: i32 = 0i32;
    let mut l277: i32 = 0i32;
    let mut l278: i32 = 0i32;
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
    let mut l290: i64 = 0i64;
    let mut l291: i32 = 0i32;
    let mut l292: i32 = 0i32;
    let mut l293: i64 = 0i64;
    let mut l294: i32 = 0i32;
    let mut l295: i32 = 0i32;
    let mut l296: i32 = 0i32;
    let mut l297: i32 = 0i32;
    let mut l298: i32 = 0i32;
    let mut l299: i64 = 0i64;
    let mut l300: i32 = 0i32;
    let mut l301: i32 = 0i32;
    let mut l302: i32 = 0i32;
    let mut l303: i64 = 0i64;
    let mut l304: i32 = 0i32;
    let mut l305: i32 = 0i32;
    let mut l306: i32 = 0i32;
    let mut l307: i32 = 0i32;
    let mut l308: i32 = 0i32;
    let mut l309: i32 = 0i32;
    let mut l310: i32 = 0i32;
    let mut l311: i32 = 0i32;
    let mut l312: i32 = 0i32;
    let mut l313: i32 = 0i32;
    let mut l314: i64 = 0i64;
    let mut l315: i32 = 0i32;
    let mut l316: i32 = 0i32;
    let mut l317: i32 = 0i32;
    let mut l318: i32 = 0i32;
    let mut l319: i32 = 0i32;
    let mut l320: i32 = 0i32;
    let mut l321: i32 = 0i32;
    let mut l322: i32 = 0i32;
    let mut l323: i64 = 0i64;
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
    let mut l345: i64 = 0i64;
    let mut l346: i32 = 0i32;
    let mut l347: i32 = 0i32;
    let mut l348: i32 = 0i32;
    let mut l349: i32 = 0i32;
    let mut l350: i64 = 0i64;
    let mut l351: i32 = 0i32;
    let mut l352: i32 = 0i32;
    let mut l353: i64 = 0i64;
    let mut l354: i32 = 0i32;
    let mut l355: i32 = 0i32;
    let mut l356: i64 = 0i64;
    let mut l357: i32 = 0i32;
    let mut l358: i32 = 0i32;
    let mut l359: i32 = 0i32;
    let mut l360: i32 = 0i32;
    let mut l361: i32 = 0i32;
    let mut l362: i32 = 0i32;
    let mut l363: i64 = 0i64;
    let mut l364: i32 = 0i32;
    let mut l365: i32 = 0i32;
    let mut l366: i32 = 0i32;
    let mut l367: i64 = 0i64;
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
    let mut l380: i32 = 0i32;
    let mut l381: i32 = 0i32;
    let mut l382: i32 = 0i32;
    let mut l383: i64 = 0i64;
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
    let mut l394: i64 = 0i64;
    let mut l395: i32 = 0i32;
    let mut l396: i32 = 0i32;
    let mut l397: i32 = 0i32;
    let mut l398: i32 = 0i32;
    let mut l399: i32 = 0i32;
    let mut l400: i32 = 0i32;
    let mut l401: i32 = 0i32;
    let mut l402: i32 = 0i32;
    let mut l403: i32 = 0i32;
    let mut l404: i32 = 0i32;
    let mut l405: i32 = 0i32;
    let mut l406: i32 = 0i32;
    let mut l407: i32 = 0i32;
    let mut l408: i32 = 0i32;
    let mut l409: i64 = 0i64;
    let mut l410: i32 = 0i32;
    let mut l411: i32 = 0i32;
    let mut l412: i32 = 0i32;
    let mut l413: i64 = 0i64;
    let mut l414: i32 = 0i32;
    let mut l415: i32 = 0i32;
    let mut l416: i32 = 0i32;
    let mut l417: i32 = 0i32;
    let mut l418: i32 = 0i32;
    let mut l419: i32 = 0i32;
    let mut l420: i32 = 0i32;
    let mut l421: i32 = 0i32;
    let mut l422: i32 = 0i32;
    let mut l423: i32 = 0i32;
    let mut l424: i32 = 0i32;
    let mut l425: i32 = 0i32;
    let mut l426: i32 = 0i32;
    let mut l427: i32 = 0i32;
    let mut l428: i64 = 0i64;
    let mut l429: i32 = 0i32;
    let mut l430: i32 = 0i32;
    let mut l431: i32 = 0i32;
    let mut l432: i32 = 0i32;
    let mut l433: i32 = 0i32;
    let mut l434: i32 = 0i32;
    let mut l435: i32 = 0i32;
    let mut l436: i32 = 0i32;
    let mut l437: i32 = 0i32;
    let mut l438: i32 = 0i32;
    let mut l439: i32 = 0i32;
    let mut l440: i32 = 0i32;
    let mut l441: i64 = 0i64;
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
    let mut l456: i64 = 0i64;
    let mut l457: i32 = 0i32;
    let mut l458: i32 = 0i32;
    let mut l459: i32 = 0i32;
    let mut l460: i32 = 0i32;
    let mut l461: i64 = 0i64;
    let mut l462: i32 = 0i32;
    let mut l463: i32 = 0i32;
    let mut l464: i32 = 0i32;
    let mut l465: i32 = 0i32;
    let mut l466: i32 = 0i32;
    let mut l467: i32 = 0i32;
    let mut l468: i32 = 0i32;
    let mut l469: i32 = 0i32;
    let mut l470: i32 = 0i32;
    let mut l471: i32 = 0i32;
    let mut l472: i32 = 0i32;
    let mut l473: i64 = 0i64;
    let mut l474: i32 = 0i32;
    let mut l475: i32 = 0i32;
    let mut l476: i32 = 0i32;
    let mut l477: i32 = 0i32;
    let mut l478: i32 = 0i32;
    let mut l479: i32 = 0i32;
    let mut l480: i32 = 0i32;
    let mut l481: i32 = 0i32;
    let mut l482: i32 = 0i32;
    let mut l483: i32 = 0i32;
    let mut l484: i32 = 0i32;
    let mut l485: i32 = 0i32;
    let mut l486: i64 = 0i64;
    let mut l487: i32 = 0i32;
    let mut l488: i32 = 0i32;
    let mut l489: i64 = 0i64;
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
    let mut l508: i32 = 0i32;
    let mut l509: i64 = 0i64;
    let mut l510: i32 = 0i32;
    let mut l511: i32 = 0i32;
    let mut l512: i32 = 0i32;
    let mut l513: i32 = 0i32;
    let mut l514: i32 = 0i32;
    let mut l515: i32 = 0i32;
    let mut l516: i32 = 0i32;
    let mut l517: i64 = 0i64;
    let mut l518: i32 = 0i32;
    let mut l519: i32 = 0i32;
    let mut l520: i32 = 0i32;
    let mut l521: i64 = 0i64;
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
    let mut l536: i32 = 0i32;
    let mut l537: i32 = 0i32;
    let mut l538: i32 = 0i32;
    let mut l539: i32 = 0i32;
    let mut l540: i32 = 0i32;
    let mut l541: i32 = 0i32;
    let mut l542: i32 = 0i32;
    let mut l543: i32 = 0i32;
    let mut l544: i32 = 0i32;
    let mut l545: i32 = 0i32;
    let mut l546: i32 = 0i32;
    let mut l547: i32 = 0i32;
    let mut l548: i32 = 0i32;
    let mut l549: i32 = 0i32;
    let mut l550: i32 = 0i32;
    let mut l551: i32 = 0i32;
    let mut l552: i64 = 0i64;
    let mut l553: i32 = 0i32;
    let mut l554: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    let mut s_i32_4: i32 = 0i32;
    let mut s_i32_5: i32 = 0i32;
    let mut s_i32_6: i32 = 0i32;
    let mut s_i32_7: i32 = 0i32;
    let mut s_i32_8: i32 = 0i32;
    let mut s_i32_9: i32 = 0i32;
    let mut s_i32_10: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, l1, host)?;
    l2 = s_i64_0;
    s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
    'blk_1: {
        if ops::i64_ge_u(l2, ops::i64_extend_i32_u(s_i32_1)) != 0 {
            return Err(WasmTrap::Unreachable);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l2, host)?;
    l3 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l3, host)?;
    l4 = s_i32_0;
    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l2, 1i64, host)?;
    l5 = s_i64_0;
    'blk_2: {
        if ops::i32_eq(l4, 517i32) != 0 {
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l6 = s_i32_2;
            ops::i32_store(vm, 0, l6, 0u32, ops::i32_add(l6, 16i32))?;
            ops::i32_store(vm, 0, l6, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l6, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l6, 12u32, 1i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 6usize, 0i32, 1i32, l6, host)?;
            l7 = s_i32_0;
            l8 = l5;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l9 = s_i32_0;
            ops::i32_store(vm, 0, l9, 0u32, l7)?;
            ops::i64_store(vm, 0, l9, 8u32, l8)?;
            l10 = l9;
            return Ok(l10);
        } else {
        }
    }
    'blk_3: {
        if ops::i32_eq(l4, 518i32) != 0 {
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l11 = s_i32_2;
            ops::i32_store(vm, 0, l11, 0u32, ops::i32_add(l11, 16i32))?;
            ops::i32_store(vm, 0, l11, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l11, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l11, 12u32, 1i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 6usize, 0i32, 0i32, l11, host)?;
            l12 = s_i32_0;
            l13 = l5;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l14 = s_i32_0;
            ops::i32_store(vm, 0, l14, 0u32, l12)?;
            ops::i64_store(vm, 0, l14, 8u32, l13)?;
            l15 = l14;
            return Ok(l15);
        } else {
        }
    }
    'blk_4: {
        if ops::i32_eq(l4, 6i32) != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l0, l2, host)?;
            l16 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l16, 0u32)?;
            'blk_5: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    return Err(WasmTrap::Unreachable);
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l16, 4u32)?;
            l17 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l16, 8u32)?;
            'blk_6: {
                if s_i32_0 != 0 {
                    s_i32_0 = 65536i32;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            l18 = s_i32_0;
            s_i32_2 = dispatch.call_p_unit_ret_i32(vm, c_map, 8usize, host)?;
            s_i32_3 = ops::i32_load(vm, 0, l16, 12u32)?;
            s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l19 = s_i32_4;
            ops::i32_store(vm, 0, l19, 0u32, ops::i32_add(l19, 16i32))?;
            ops::i32_store(vm, 0, l19, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l19, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l19, 12u32, 1i32)?;
            s_i32_5 = dispatch.call_p_unit_ret_i32(vm, c_map, 9usize, host)?;
            s_i32_6 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l20 = s_i32_6;
            ops::i32_store(vm, 0, l20, 0u32, ops::i32_add(l20, 16i32))?;
            ops::i32_store(vm, 0, l20, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l20, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l20, 12u32, 1i32)?;
            s_i32_7 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l21 = s_i32_7;
            ops::i32_store(vm, 0, l21, 0u32, ops::i32_add(l21, 16i32))?;
            ops::i32_store(vm, 0, l21, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l21, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l21, 12u32, 1i32)?;
            s_i32_8 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l22 = s_i32_8;
            ops::i32_store(vm, 0, l22, 0u32, ops::i32_add(l22, 16i32))?;
            ops::i32_store(vm, 0, l22, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l22, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l22, 12u32, 1i32)?;
            s_i32_9 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l23 = s_i32_9;
            ops::i32_store(vm, 0, l23, 0u32, ops::i32_add(l23, 16i32))?;
            ops::i32_store(vm, 0, l23, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l23, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l23, 12u32, 1i32)?;
            s_i32_10 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l24 = s_i32_10;
            ops::i32_store(vm, 0, l24, 0u32, ops::i32_add(l24, 16i32))?;
            ops::i32_store(vm, 0, l24, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l24, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l24, 12u32, 1i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 10usize, 1i32, ops::i32_or(l17, l18), s_i32_2, s_i32_3, l19, s_i32_5, l20, l21, l22, l23, l24, host)?;
            l25 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l16, 16u32)?;
            l26 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l27 = s_i32_0;
            ops::i32_store(vm, 0, l27, 0u32, l25)?;
            ops::i64_store(vm, 0, l27, 8u32, l26)?;
            vm.deduct_1(host)?;
            l28 = l27;
            return Ok(l28);
        } else {
        }
    }
    'blk_7: {
        if ops::i32_eq(l4, 203i32) != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 11usize, l0, l2, host)?;
            l29 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l29, 0u32)?;
            'blk_8: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    return Err(WasmTrap::Unreachable);
                } else {
                }
            }
            s_i32_2 = dispatch.call_p_unit_ret_i32(vm, c_map, 8usize, host)?;
            s_i32_3 = ops::i32_load(vm, 0, l29, 4u32)?;
            s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l30 = s_i32_4;
            ops::i32_store(vm, 0, l30, 0u32, ops::i32_add(l30, 16i32))?;
            ops::i32_store(vm, 0, l30, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l30, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l30, 12u32, 1i32)?;
            s_i32_5 = dispatch.call_p_unit_ret_i32(vm, c_map, 9usize, host)?;
            s_i32_6 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l31 = s_i32_6;
            ops::i32_store(vm, 0, l31, 0u32, ops::i32_add(l31, 16i32))?;
            ops::i32_store(vm, 0, l31, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l31, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l31, 12u32, 1i32)?;
            s_i32_7 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l32 = s_i32_7;
            ops::i32_store(vm, 0, l32, 0u32, ops::i32_add(l32, 16i32))?;
            ops::i32_store(vm, 0, l32, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l32, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l32, 12u32, 1i32)?;
            s_i32_8 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l33 = s_i32_8;
            ops::i32_store(vm, 0, l33, 0u32, ops::i32_add(l33, 16i32))?;
            ops::i32_store(vm, 0, l33, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l33, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l33, 12u32, 1i32)?;
            s_i32_9 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l34 = s_i32_9;
            ops::i32_store(vm, 0, l34, 0u32, ops::i32_add(l34, 16i32))?;
            ops::i32_store(vm, 0, l34, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l34, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l34, 12u32, 1i32)?;
            s_i32_10 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l35 = s_i32_10;
            ops::i32_store(vm, 0, l35, 0u32, ops::i32_add(l35, 16i32))?;
            ops::i32_store(vm, 0, l35, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l35, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l35, 12u32, 1i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 10usize, 2i32, 0i32, s_i32_2, s_i32_3, l30, s_i32_5, l31, l32, l33, l34, l35, host)?;
            l36 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l29, 8u32)?;
            l37 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l38 = s_i32_0;
            ops::i32_store(vm, 0, l38, 0u32, l36)?;
            ops::i64_store(vm, 0, l38, 8u32, l37)?;
            l39 = l38;
            return Ok(l39);
        } else {
        }
    }
    vm.deduct_1(host)?;
    'blk_9: {
        if ops::i32_eq(l4, 260i32) != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 12usize, l0, l2, host)?;
            l40 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l40, 0u32)?;
            'blk_10: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    return Err(WasmTrap::Unreachable);
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l40, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
            l41 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l40, 8u32)?;
            l42 = s_i32_0;
            'blk_11: {
                if ops::i32_eq(l41, 264i32) != 0 {
                    s_i32_2 = dispatch.call_p_unit_ret_i32(vm, c_map, 8usize, host)?;
                    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l43 = s_i32_3;
                    ops::i32_store(vm, 0, l43, 0u32, ops::i32_add(l43, 16i32))?;
                    ops::i32_store(vm, 0, l43, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l43, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l43, 12u32, 1i32)?;
                    s_i32_5 = dispatch.call_p_unit_ret_i32(vm, c_map, 9usize, host)?;
                    s_i32_6 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l44 = s_i32_6;
                    ops::i32_store(vm, 0, l44, 0u32, ops::i32_add(l44, 16i32))?;
                    ops::i32_store(vm, 0, l44, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l44, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l44, 12u32, 1i32)?;
                    s_i32_7 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l45 = s_i32_7;
                    ops::i32_store(vm, 0, l45, 0u32, ops::i32_add(l45, 16i32))?;
                    ops::i32_store(vm, 0, l45, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l45, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l45, 12u32, 1i32)?;
                    s_i32_8 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l46 = s_i32_8;
                    ops::i32_store(vm, 0, l46, 0u32, ops::i32_add(l46, 16i32))?;
                    ops::i32_store(vm, 0, l46, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l46, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l46, 12u32, 1i32)?;
                    s_i32_9 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l47 = s_i32_9;
                    ops::i32_store(vm, 0, l47, 0u32, ops::i32_add(l47, 16i32))?;
                    ops::i32_store(vm, 0, l47, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l47, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l47, 12u32, 1i32)?;
                    s_i32_10 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l48 = s_i32_10;
                    ops::i32_store(vm, 0, l48, 0u32, ops::i32_add(l48, 16i32))?;
                    ops::i32_store(vm, 0, l48, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l48, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l48, 12u32, 1i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 10usize, 3i32, 0i32, s_i32_2, l43, l42, s_i32_5, l44, l45, l46, l47, l48, host)?;
                    l49 = s_i32_0;
                    s_i64_0 = ops::i64_load(vm, 0, l40, 16u32)?;
                    l50 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l51 = s_i32_0;
                    ops::i32_store(vm, 0, l51, 0u32, l49)?;
                    ops::i64_store(vm, 0, l51, 8u32, l50)?;
                    l52 = l51;
                    return Ok(l52);
                } else {
                }
            }
            'blk_12: {
                if ops::i32_eq(l41, 640i32) != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l42, 4u32)?;
                    s_i32_0 = ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 1i64);
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_13: {
                if s_i32_0 != 0 {
                    s_i32_2 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l42, 0i64, host)?;
                    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l53 = s_i32_3;
                    ops::i32_store(vm, 0, l53, 0u32, ops::i32_add(l53, 16i32))?;
                    ops::i32_store(vm, 0, l53, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l53, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l53, 12u32, 1i32)?;
                    s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l54 = s_i32_4;
                    ops::i32_store(vm, 0, l54, 0u32, ops::i32_add(l54, 16i32))?;
                    ops::i32_store(vm, 0, l54, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l54, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l54, 12u32, 1i32)?;
                    s_i32_5 = dispatch.call_p_unit_ret_i32(vm, c_map, 9usize, host)?;
                    s_i32_6 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l55 = s_i32_6;
                    ops::i32_store(vm, 0, l55, 0u32, ops::i32_add(l55, 16i32))?;
                    ops::i32_store(vm, 0, l55, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l55, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l55, 12u32, 1i32)?;
                    s_i32_7 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l56 = s_i32_7;
                    ops::i32_store(vm, 0, l56, 0u32, ops::i32_add(l56, 16i32))?;
                    ops::i32_store(vm, 0, l56, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l56, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l56, 12u32, 1i32)?;
                    s_i32_8 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l57 = s_i32_8;
                    ops::i32_store(vm, 0, l57, 0u32, ops::i32_add(l57, 16i32))?;
                    ops::i32_store(vm, 0, l57, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l57, 8u32, 0i32)?;
                    vm.deduct_1(host)?;
                    ops::i32_store(vm, 0, l57, 12u32, 1i32)?;
                    s_i32_9 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l58 = s_i32_9;
                    ops::i32_store(vm, 0, l58, 0u32, ops::i32_add(l58, 16i32))?;
                    ops::i32_store(vm, 0, l58, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l58, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l58, 12u32, 1i32)?;
                    s_i32_10 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l59 = s_i32_10;
                    ops::i32_store(vm, 0, l59, 0u32, ops::i32_add(l59, 16i32))?;
                    ops::i32_store(vm, 0, l59, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l59, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l59, 12u32, 1i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 10usize, 4i32, 0i32, s_i32_2, l53, l54, s_i32_5, l55, l56, l57, l58, l59, host)?;
                    l60 = s_i32_0;
                    s_i64_0 = ops::i64_load(vm, 0, l40, 16u32)?;
                    l61 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l62 = s_i32_0;
                    ops::i32_store(vm, 0, l62, 0u32, l60)?;
                    ops::i64_store(vm, 0, l62, 8u32, l61)?;
                    l63 = l62;
                    return Ok(l63);
                } else {
                }
            }
            return Err(WasmTrap::Unreachable);
        } else {
        }
    }
    'blk_14: {
        if ops::i32_eq(l4, 2238i32) != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 13usize, l0, l5, host)?;
            l64 = s_i32_0;
            s_i32_1 = ops::i32_load(vm, 0, l64, 0u32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, s_i32_1, host)?;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l65 = s_i32_2;
            ops::i32_store(vm, 0, l65, 0u32, ops::i32_add(l65, 16i32))?;
            ops::i32_store(vm, 0, l65, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l65, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l65, 12u32, 1i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 6usize, 5i32, s_i32_1, l65, host)?;
            l66 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l64, 8u32)?;
            l67 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l68 = s_i32_0;
            ops::i32_store(vm, 0, l68, 0u32, l66)?;
            ops::i64_store(vm, 0, l68, 8u32, l67)?;
            l69 = l68;
            return Ok(l69);
        } else {
        }
    }
    'blk_15: {
        if ops::i32_eq(l4, 2578i32) != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 15usize, l0, l5, host)?;
            l70 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l70, 8u32)?;
            l71 = s_i64_0;
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 16usize, 4i64, host)?;
            l72 = s_i32_0;
            l73 = 0i32;
            'blk_16: {
                'blk_17: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_eqz(ops::i32_eqz(l73)) != 0 {
                        break 'blk_16;
                    }
                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, l71, host)?;
                    l71 = s_i64_0;
                    s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
                    'blk_18: {
                        if ops::i64_ge_u(l71, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                            return Err(WasmTrap::Unreachable);
                        } else {
                        }
                    }
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l71, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                    'blk_19: {
                        if ops::i32_eq(s_i32_0, 2579i32) != 0 {
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l71, 1i64, host)?;
                            l71 = s_i64_0;
                            l73 = 1i32;
                        } else {
                            vm.enter_call()?;
                            let __call_res = Self::f_ae92d5ac78e1(vm, dispatch, g_map, c_map, l0, l71, host);
                            vm.exit_call();
                            s_i32_0 = __call_res?;
                            l74 = s_i32_0;
                            s_i32_1 = ops::i32_load(vm, 0, l74, 0u32)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 17usize, l72, s_i32_1, host)?;
                            s_i64_0 = ops::i64_load(vm, 0, l74, 8u32)?;
                            l71 = s_i64_0;
                        }
                    }
                    continue 'blk_17;
                    break 'blk_17;
                }
            }
            s_i32_2 = dispatch.call_p_unit_ret_i32(vm, c_map, 8usize, host)?;
            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l75 = s_i32_3;
            ops::i32_store(vm, 0, l75, 0u32, ops::i32_add(l75, 16i32))?;
            ops::i32_store(vm, 0, l75, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l75, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l75, 12u32, 1i32)?;
            s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l76 = s_i32_4;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l76, 0u32, ops::i32_add(l76, 16i32))?;
            ops::i32_store(vm, 0, l76, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l76, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l76, 12u32, 1i32)?;
            s_i32_5 = dispatch.call_p_unit_ret_i32(vm, c_map, 9usize, host)?;
            s_i32_6 = ops::i32_load(vm, 0, l70, 0u32)?;
            l77 = s_i32_6;
            s_i32_6 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 20i32, host)?;
            l78 = s_i32_6;
            ops::i32_store(vm, 0, l78, 0u32, ops::i32_add(l78, 16i32))?;
            ops::i32_store(vm, 0, l78, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l78, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l78, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l78, 16u32, l77)?;
            s_i32_7 = dispatch.call_p_i32_ret_i32(vm, c_map, 18usize, l72, host)?;
            s_i32_8 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l79 = s_i32_8;
            ops::i32_store(vm, 0, l79, 0u32, ops::i32_add(l79, 16i32))?;
            ops::i32_store(vm, 0, l79, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l79, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l79, 12u32, 1i32)?;
            s_i32_9 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l80 = s_i32_9;
            ops::i32_store(vm, 0, l80, 0u32, ops::i32_add(l80, 16i32))?;
            ops::i32_store(vm, 0, l80, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l80, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l80, 12u32, 1i32)?;
            s_i32_10 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l81 = s_i32_10;
            ops::i32_store(vm, 0, l81, 0u32, ops::i32_add(l81, 16i32))?;
            ops::i32_store(vm, 0, l81, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l81, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l81, 12u32, 1i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 10usize, 6i32, 0i32, s_i32_2, l75, l76, s_i32_5, l78, s_i32_7, l79, l80, l81, host)?;
            l82 = s_i32_0;
            l83 = l71;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l84 = s_i32_0;
            ops::i32_store(vm, 0, l84, 0u32, l82)?;
            ops::i64_store(vm, 0, l84, 8u32, l83)?;
            l85 = l84;
            return Ok(l85);
        } else {
        }
    }
    'blk_20: {
        if ops::i32_eq(l4, 2215i32) != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 19usize, l0, l5, host)?;
            l86 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l86, 0u32)?;
            l87 = s_i64_0;
            s_i64_0 = ops::i64_load(vm, 0, l86, 8u32)?;
            l88 = s_i64_0;
            l89 = 0i64;
            'blk_21: {
                'blk_22: loop {
                    vm.deduct_1(host)?;
                    'blk_23: {
                        if ops::i64_lt_u(l89, l87) != 0 {
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 20usize, l0, l88, host)?;
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    if ops::i32_eqz(s_i32_0) != 0 {
                        break 'blk_21;
                    }
                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 21usize, l0, l88, host)?;
                    l88 = s_i64_0;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l89, 1i64, host)?;
                    l89 = s_i64_0;
                    continue 'blk_22;
                    break 'blk_22;
                }
            }
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 16usize, l87, host)?;
            l90 = s_i32_0;
            l91 = 0i64;
            'blk_24: {
                'blk_25: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_eqz(ops::i64_lt_u(l91, l87)) != 0 {
                        break 'blk_24;
                    }
                    'blk_26: {
                        if ops::i64_gt_u(l91, 0i64) != 0 {
                            s_i64_0 = dispatch.call_p_i32_i64_i32_ret_i64(vm, c_map, 22usize, l0, l88, 312i32, host)?;
                            l88 = s_i64_0;
                        } else {
                        }
                    }
                    vm.enter_call()?;
                    let __call_res = Self::f_ae92d5ac78e1(vm, dispatch, g_map, c_map, l0, l88, host);
                    vm.exit_call();
                    s_i32_0 = __call_res?;
                    l92 = s_i32_0;
                    s_i32_1 = ops::i32_load(vm, 0, l92, 0u32)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 17usize, l90, s_i32_1, host)?;
                    s_i64_0 = ops::i64_load(vm, 0, l92, 8u32)?;
                    l88 = s_i64_0;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l91, 1i64, host)?;
                    l91 = s_i64_0;
                    continue 'blk_25;
                    break 'blk_25;
                }
            }
            s_i64_0 = dispatch.call_p_i32_i64_i32_ret_i64(vm, c_map, 22usize, l0, l88, 2216i32, host)?;
            l88 = s_i64_0;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 18usize, l90, host)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 6usize, 7i32, 0i32, s_i32_2, host)?;
            l93 = s_i32_0;
            l94 = l88;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l95 = s_i32_0;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l95, 0u32, l93)?;
            ops::i64_store(vm, 0, l95, 8u32, l94)?;
            l96 = l95;
            return Ok(l96);
        } else {
        }
    }
    'blk_27: {
        if ops::i32_eq(l4, 2547i32) != 0 {
            vm.enter_call()?;
            let __call_res = Self::f_ae92d5ac78e1(vm, dispatch, g_map, c_map, l0, l5, host);
            vm.exit_call();
            s_i32_0 = __call_res?;
            l97 = s_i32_0;
            s_i64_1 = ops::i64_load(vm, 0, l97, 8u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 19usize, l0, s_i64_1, host)?;
            l98 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l98, 0u32)?;
            'blk_28: {
                if ops::i64_gt_u(s_i64_0, 4294967295i64) != 0 {
                    return Err(WasmTrap::Unreachable);
                } else {
                }
            }
            s_i64_1 = ops::i64_load(vm, 0, l98, 0u32)?;
            s_i32_1 = dispatch.call_p_i64_ret_i32(vm, c_map, 23usize, s_i64_1, host)?;
            s_i32_2 = ops::i32_load(vm, 0, l97, 0u32)?;
            l99 = s_i32_2;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 20i32, host)?;
            l100 = s_i32_2;
            ops::i32_store(vm, 0, l100, 0u32, ops::i32_add(l100, 16i32))?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l100, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l100, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l100, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l100, 16u32, l99)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 6usize, 8i32, s_i32_1, l100, host)?;
            l101 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l98, 8u32)?;
            l102 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l103 = s_i32_0;
            ops::i32_store(vm, 0, l103, 0u32, l101)?;
            ops::i64_store(vm, 0, l103, 8u32, l102)?;
            l104 = l103;
            return Ok(l104);
        } else {
        }
    }
    'blk_29: {
        if ops::i32_eq(l4, 2548i32) != 0 {
            vm.enter_call()?;
            let __call_res = Self::f_ae92d5ac78e1(vm, dispatch, g_map, c_map, l0, l5, host);
            vm.exit_call();
            s_i32_0 = __call_res?;
            l105 = s_i32_0;
            s_i64_1 = ops::i64_load(vm, 0, l105, 8u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 19usize, l0, s_i64_1, host)?;
            l106 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l106, 0u32)?;
            'blk_30: {
                if ops::i64_gt_u(s_i64_0, 4294967295i64) != 0 {
                    return Err(WasmTrap::Unreachable);
                } else {
                }
            }
            s_i64_1 = ops::i64_load(vm, 0, l106, 8u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_ae92d5ac78e1(vm, dispatch, g_map, c_map, l0, s_i64_1, host);
            vm.exit_call();
            s_i32_0 = __call_res?;
            l107 = s_i32_0;
            s_i64_1 = ops::i64_load(vm, 0, l106, 0u32)?;
            s_i32_1 = dispatch.call_p_i64_ret_i32(vm, c_map, 23usize, s_i64_1, host)?;
            s_i32_2 = ops::i32_load(vm, 0, l105, 0u32)?;
            l108 = s_i32_2;
            vm.deduct_1(host)?;
            s_i32_2 = ops::i32_load(vm, 0, l107, 0u32)?;
            l109 = s_i32_2;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 24i32, host)?;
            l110 = s_i32_2;
            ops::i32_store(vm, 0, l110, 0u32, ops::i32_add(l110, 16i32))?;
            ops::i32_store(vm, 0, l110, 4u32, 2i32)?;
            ops::i32_store(vm, 0, l110, 8u32, 2i32)?;
            ops::i32_store(vm, 0, l110, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l110, 16u32, l108)?;
            ops::i32_store(vm, 0, l110, 20u32, l109)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 6usize, 9i32, s_i32_1, l110, host)?;
            l111 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l107, 8u32)?;
            l112 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l113 = s_i32_0;
            ops::i32_store(vm, 0, l113, 0u32, l111)?;
            ops::i64_store(vm, 0, l113, 8u32, l112)?;
            l114 = l113;
            return Ok(l114);
        } else {
        }
    }
    'blk_31: {
        if ops::i32_eq(l4, 2580i32) != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 15usize, l0, l5, host)?;
            l115 = s_i32_0;
            s_i64_1 = ops::i64_load(vm, 0, l115, 8u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_ae92d5ac78e1(vm, dispatch, g_map, c_map, l0, s_i64_1, host);
            vm.exit_call();
            s_i32_0 = __call_res?;
            l116 = s_i32_0;
            s_i32_2 = dispatch.call_p_unit_ret_i32(vm, c_map, 8usize, host)?;
            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l117 = s_i32_3;
            ops::i32_store(vm, 0, l117, 0u32, ops::i32_add(l117, 16i32))?;
            ops::i32_store(vm, 0, l117, 4u32, 0i32)?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l117, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l117, 12u32, 1i32)?;
            s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l118 = s_i32_4;
            ops::i32_store(vm, 0, l118, 0u32, ops::i32_add(l118, 16i32))?;
            ops::i32_store(vm, 0, l118, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l118, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l118, 12u32, 1i32)?;
            s_i32_5 = dispatch.call_p_unit_ret_i32(vm, c_map, 9usize, host)?;
            s_i32_6 = ops::i32_load(vm, 0, l115, 0u32)?;
            l119 = s_i32_6;
            s_i32_6 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 20i32, host)?;
            l120 = s_i32_6;
            ops::i32_store(vm, 0, l120, 0u32, ops::i32_add(l120, 16i32))?;
            ops::i32_store(vm, 0, l120, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l120, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l120, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l120, 16u32, l119)?;
            s_i32_7 = ops::i32_load(vm, 0, l116, 0u32)?;
            l121 = s_i32_7;
            s_i32_7 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 20i32, host)?;
            l122 = s_i32_7;
            ops::i32_store(vm, 0, l122, 0u32, ops::i32_add(l122, 16i32))?;
            ops::i32_store(vm, 0, l122, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l122, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l122, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l122, 16u32, l121)?;
            s_i32_8 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l123 = s_i32_8;
            ops::i32_store(vm, 0, l123, 0u32, ops::i32_add(l123, 16i32))?;
            ops::i32_store(vm, 0, l123, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l123, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l123, 12u32, 1i32)?;
            s_i32_9 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l124 = s_i32_9;
            ops::i32_store(vm, 0, l124, 0u32, ops::i32_add(l124, 16i32))?;
            ops::i32_store(vm, 0, l124, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l124, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l124, 12u32, 1i32)?;
            s_i32_10 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l125 = s_i32_10;
            ops::i32_store(vm, 0, l125, 0u32, ops::i32_add(l125, 16i32))?;
            ops::i32_store(vm, 0, l125, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l125, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l125, 12u32, 1i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 10usize, 10i32, 0i32, s_i32_2, l117, l118, s_i32_5, l120, l122, l123, l124, l125, host)?;
            l126 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l116, 8u32)?;
            l127 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l128 = s_i32_0;
            ops::i32_store(vm, 0, l128, 0u32, l126)?;
            ops::i64_store(vm, 0, l128, 8u32, l127)?;
            l129 = l128;
            return Ok(l129);
        } else {
        }
    }
    'blk_32: {
        if ops::i32_eq(l4, 2202i32) != 0 {
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, l5, host)?;
            l130 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l132 = s_i32_0;
            ops::i32_store(vm, 0, l132, 0u32, ops::i32_add(l132, 16i32))?;
            ops::i32_store(vm, 0, l132, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l132, 8u32, 0i32)?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l132, 12u32, 1i32)?;
            l131 = l132;
            s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
            'blk_33: {
                if ops::i64_lt_u(l130, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l130, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                    s_i32_0 = ops::i32_eq(s_i32_0, 316i32);
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_34: {
                if s_i32_0 != 0 {
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l130, 1i64, host)?;
                    l130 = s_i64_0;
                } else {
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 15usize, l0, l130, host)?;
                    l133 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l133, 0u32)?;
                    l134 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 20i32, host)?;
                    l135 = s_i32_0;
                    ops::i32_store(vm, 0, l135, 0u32, ops::i32_add(l135, 16i32))?;
                    ops::i32_store(vm, 0, l135, 4u32, 1i32)?;
                    ops::i32_store(vm, 0, l135, 8u32, 1i32)?;
                    ops::i32_store(vm, 0, l135, 12u32, 1i32)?;
                    ops::i32_store(vm, 0, l135, 16u32, l134)?;
                    l131 = l135;
                    s_i64_0 = ops::i64_load(vm, 0, l133, 8u32)?;
                    l130 = s_i64_0;
                }
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 24usize, l0, l130, host)?;
            l136 = s_i32_0;
            s_i32_2 = dispatch.call_p_unit_ret_i32(vm, c_map, 8usize, host)?;
            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l137 = s_i32_3;
            ops::i32_store(vm, 0, l137, 0u32, ops::i32_add(l137, 16i32))?;
            ops::i32_store(vm, 0, l137, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l137, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l137, 12u32, 1i32)?;
            s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l138 = s_i32_4;
            ops::i32_store(vm, 0, l138, 0u32, ops::i32_add(l138, 16i32))?;
            ops::i32_store(vm, 0, l138, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l138, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l138, 12u32, 1i32)?;
            s_i32_5 = ops::i32_load(vm, 0, l136, 0u32)?;
            s_i32_7 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l139 = s_i32_7;
            ops::i32_store(vm, 0, l139, 0u32, ops::i32_add(l139, 16i32))?;
            ops::i32_store(vm, 0, l139, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l139, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l139, 12u32, 1i32)?;
            s_i32_8 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l140 = s_i32_8;
            ops::i32_store(vm, 0, l140, 0u32, ops::i32_add(l140, 16i32))?;
            ops::i32_store(vm, 0, l140, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l140, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l140, 12u32, 1i32)?;
            s_i32_9 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l141 = s_i32_9;
            ops::i32_store(vm, 0, l141, 0u32, ops::i32_add(l141, 16i32))?;
            ops::i32_store(vm, 0, l141, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l141, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l141, 12u32, 1i32)?;
            s_i32_10 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l142 = s_i32_10;
            ops::i32_store(vm, 0, l142, 0u32, ops::i32_add(l142, 16i32))?;
            ops::i32_store(vm, 0, l142, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l142, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l142, 12u32, 1i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 10usize, 11i32, 0i32, s_i32_2, l137, l138, s_i32_5, l131, l139, l140, l141, l142, host)?;
            l143 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l136, 8u32)?;
            l144 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l145 = s_i32_0;
            ops::i32_store(vm, 0, l145, 0u32, l143)?;
            ops::i64_store(vm, 0, l145, 8u32, l144)?;
            l146 = l145;
            return Ok(l146);
        } else {
        }
    }
    'blk_35: {
        if ops::i32_eq(l4, 2198i32) != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 15usize, l0, l5, host)?;
            l147 = s_i32_0;
            s_i64_1 = ops::i64_load(vm, 0, l147, 8u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 13usize, l0, s_i64_1, host)?;
            l148 = s_i32_0;
            s_i64_1 = ops::i64_load(vm, 0, l148, 8u32)?;
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, s_i64_1, host)?;
            l149 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            vm.deduct_1(host)?;
            l151 = s_i32_0;
            ops::i32_store(vm, 0, l151, 0u32, ops::i32_add(l151, 16i32))?;
            ops::i32_store(vm, 0, l151, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l151, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l151, 12u32, 1i32)?;
            l150 = l151;
            s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
            'blk_36: {
                if ops::i64_lt_u(l149, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l149, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                    s_i32_0 = ops::i32_eq(s_i32_0, 316i32);
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_37: {
                if s_i32_0 != 0 {
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l149, 1i64, host)?;
                    l149 = s_i64_0;
                } else {
                    vm.enter_call()?;
                    let __call_res = Self::f_ae92d5ac78e1(vm, dispatch, g_map, c_map, l0, l149, host);
                    vm.exit_call();
                    s_i32_0 = __call_res?;
                    l152 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l152, 0u32)?;
                    l153 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 20i32, host)?;
                    l154 = s_i32_0;
                    ops::i32_store(vm, 0, l154, 0u32, ops::i32_add(l154, 16i32))?;
                    ops::i32_store(vm, 0, l154, 4u32, 1i32)?;
                    ops::i32_store(vm, 0, l154, 8u32, 1i32)?;
                    ops::i32_store(vm, 0, l154, 12u32, 1i32)?;
                    ops::i32_store(vm, 0, l154, 16u32, l153)?;
                    l150 = l154;
                    s_i64_0 = ops::i64_load(vm, 0, l152, 8u32)?;
                    l149 = s_i64_0;
                }
            }
            s_i32_2 = dispatch.call_p_unit_ret_i32(vm, c_map, 8usize, host)?;
            s_i32_3 = ops::i32_load(vm, 0, l148, 0u32)?;
            s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l155 = s_i32_4;
            ops::i32_store(vm, 0, l155, 0u32, ops::i32_add(l155, 16i32))?;
            ops::i32_store(vm, 0, l155, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l155, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l155, 12u32, 1i32)?;
            s_i32_5 = dispatch.call_p_unit_ret_i32(vm, c_map, 9usize, host)?;
            s_i32_6 = ops::i32_load(vm, 0, l147, 0u32)?;
            l156 = s_i32_6;
            s_i32_6 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 20i32, host)?;
            l157 = s_i32_6;
            ops::i32_store(vm, 0, l157, 0u32, ops::i32_add(l157, 16i32))?;
            ops::i32_store(vm, 0, l157, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l157, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l157, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l157, 16u32, l156)?;
            s_i32_8 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l158 = s_i32_8;
            ops::i32_store(vm, 0, l158, 0u32, ops::i32_add(l158, 16i32))?;
            ops::i32_store(vm, 0, l158, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l158, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l158, 12u32, 1i32)?;
            s_i32_9 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l159 = s_i32_9;
            ops::i32_store(vm, 0, l159, 0u32, ops::i32_add(l159, 16i32))?;
            ops::i32_store(vm, 0, l159, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l159, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l159, 12u32, 1i32)?;
            s_i32_10 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l160 = s_i32_10;
            ops::i32_store(vm, 0, l160, 0u32, ops::i32_add(l160, 16i32))?;
            ops::i32_store(vm, 0, l160, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l160, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l160, 12u32, 1i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 10usize, 12i32, 0i32, s_i32_2, s_i32_3, l155, s_i32_5, l157, l150, l158, l159, l160, host)?;
            l161 = s_i32_0;
            l162 = l149;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l163 = s_i32_0;
            ops::i32_store(vm, 0, l163, 0u32, l161)?;
            ops::i64_store(vm, 0, l163, 8u32, l162)?;
            l164 = l163;
            return Ok(l164);
        } else {
        }
    }
    'blk_38: {
        if ops::i32_eq(l4, 2199i32) != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 25usize, l0, l5, host)?;
            l165 = s_i32_0;
            s_i64_1 = ops::i64_load(vm, 0, l165, 8u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 15usize, l0, s_i64_1, host)?;
            l166 = s_i32_0;
            s_i64_1 = ops::i64_load(vm, 0, l166, 8u32)?;
            vm.deduct_1(host)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 13usize, l0, s_i64_1, host)?;
            l167 = s_i32_0;
            s_i64_1 = ops::i64_load(vm, 0, l167, 8u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_ae92d5ac78e1(vm, dispatch, g_map, c_map, l0, s_i64_1, host);
            vm.exit_call();
            s_i32_0 = __call_res?;
            l168 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l165, 0u32)?;
            l169 = s_i32_0;
            s_i32_1 = ops::i32_load8_u(vm, 0, l169, 0u32)?;
            s_i32_0 = 13i32;
            'blk_39: {
                if s_i32_1 != 0 {
                    s_i32_1 = 1i32;
                } else {
                    s_i32_1 = 0i32;
                }
            }
            s_i32_2 = ops::i32_load(vm, 0, l169, 4u32)?;
            s_i32_3 = ops::i32_load(vm, 0, l167, 0u32)?;
            s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l170 = s_i32_4;
            ops::i32_store(vm, 0, l170, 0u32, ops::i32_add(l170, 16i32))?;
            ops::i32_store(vm, 0, l170, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l170, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l170, 12u32, 1i32)?;
            s_i32_5 = dispatch.call_p_unit_ret_i32(vm, c_map, 9usize, host)?;
            s_i32_6 = ops::i32_load(vm, 0, l166, 0u32)?;
            l171 = s_i32_6;
            s_i32_6 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 20i32, host)?;
            l172 = s_i32_6;
            ops::i32_store(vm, 0, l172, 0u32, ops::i32_add(l172, 16i32))?;
            ops::i32_store(vm, 0, l172, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l172, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l172, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l172, 16u32, l171)?;
            s_i32_7 = ops::i32_load(vm, 0, l168, 0u32)?;
            l173 = s_i32_7;
            s_i32_7 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 20i32, host)?;
            l174 = s_i32_7;
            ops::i32_store(vm, 0, l174, 0u32, ops::i32_add(l174, 16i32))?;
            ops::i32_store(vm, 0, l174, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l174, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l174, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l174, 16u32, l173)?;
            s_i32_8 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l175 = s_i32_8;
            ops::i32_store(vm, 0, l175, 0u32, ops::i32_add(l175, 16i32))?;
            ops::i32_store(vm, 0, l175, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l175, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l175, 12u32, 1i32)?;
            s_i32_9 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l176 = s_i32_9;
            ops::i32_store(vm, 0, l176, 0u32, ops::i32_add(l176, 16i32))?;
            ops::i32_store(vm, 0, l176, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l176, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l176, 12u32, 1i32)?;
            s_i32_10 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l177 = s_i32_10;
            ops::i32_store(vm, 0, l177, 0u32, ops::i32_add(l177, 16i32))?;
            ops::i32_store(vm, 0, l177, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l177, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l177, 12u32, 1i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 10usize, s_i32_0, s_i32_1, s_i32_2, s_i32_3, l170, s_i32_5, l172, l174, l175, l176, l177, host)?;
            l178 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l168, 8u32)?;
            l179 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l180 = s_i32_0;
            ops::i32_store(vm, 0, l180, 0u32, l178)?;
            ops::i64_store(vm, 0, l180, 8u32, l179)?;
            l181 = l180;
            return Ok(l181);
        } else {
        }
    }
    'blk_40: {
        if ops::i32_eq(l4, 2201i32) != 0 {
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, l5, host)?;
            l182 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l184 = s_i32_0;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l184, 0u32, ops::i32_add(l184, 16i32))?;
            ops::i32_store(vm, 0, l184, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l184, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l184, 12u32, 1i32)?;
            l183 = l184;
            s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
            'blk_41: {
                if ops::i64_lt_u(l182, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l182, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                    s_i32_0 = ops::i32_eq(s_i32_0, 316i32);
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_42: {
                if s_i32_0 != 0 {
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l182, 1i64, host)?;
                    l182 = s_i64_0;
                } else {
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 15usize, l0, l182, host)?;
                    l185 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l185, 0u32)?;
                    l186 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 20i32, host)?;
                    l187 = s_i32_0;
                    ops::i32_store(vm, 0, l187, 0u32, ops::i32_add(l187, 16i32))?;
                    ops::i32_store(vm, 0, l187, 4u32, 1i32)?;
                    ops::i32_store(vm, 0, l187, 8u32, 1i32)?;
                    ops::i32_store(vm, 0, l187, 12u32, 1i32)?;
                    ops::i32_store(vm, 0, l187, 16u32, l186)?;
                    l183 = l187;
                    s_i64_0 = ops::i64_load(vm, 0, l185, 8u32)?;
                    l182 = s_i64_0;
                }
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 13usize, l0, l182, host)?;
            l188 = s_i32_0;
            s_i64_1 = ops::i64_load(vm, 0, l188, 8u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_ae92d5ac78e1(vm, dispatch, g_map, c_map, l0, s_i64_1, host);
            vm.exit_call();
            s_i32_0 = __call_res?;
            l189 = s_i32_0;
            s_i32_2 = dispatch.call_p_unit_ret_i32(vm, c_map, 8usize, host)?;
            s_i32_3 = ops::i32_load(vm, 0, l188, 0u32)?;
            s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l190 = s_i32_4;
            ops::i32_store(vm, 0, l190, 0u32, ops::i32_add(l190, 16i32))?;
            ops::i32_store(vm, 0, l190, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l190, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l190, 12u32, 1i32)?;
            s_i32_5 = dispatch.call_p_unit_ret_i32(vm, c_map, 9usize, host)?;
            s_i32_7 = ops::i32_load(vm, 0, l189, 0u32)?;
            l191 = s_i32_7;
            s_i32_7 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 20i32, host)?;
            l192 = s_i32_7;
            ops::i32_store(vm, 0, l192, 0u32, ops::i32_add(l192, 16i32))?;
            ops::i32_store(vm, 0, l192, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l192, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l192, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l192, 16u32, l191)?;
            s_i32_8 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l193 = s_i32_8;
            ops::i32_store(vm, 0, l193, 0u32, ops::i32_add(l193, 16i32))?;
            ops::i32_store(vm, 0, l193, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l193, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l193, 12u32, 1i32)?;
            s_i32_9 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l194 = s_i32_9;
            ops::i32_store(vm, 0, l194, 0u32, ops::i32_add(l194, 16i32))?;
            ops::i32_store(vm, 0, l194, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l194, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l194, 12u32, 1i32)?;
            s_i32_10 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l195 = s_i32_10;
            ops::i32_store(vm, 0, l195, 0u32, ops::i32_add(l195, 16i32))?;
            ops::i32_store(vm, 0, l195, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l195, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l195, 12u32, 1i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 10usize, 14i32, 0i32, s_i32_2, s_i32_3, l190, s_i32_5, l183, l192, l193, l194, l195, host)?;
            l196 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l189, 8u32)?;
            l197 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l198 = s_i32_0;
            ops::i32_store(vm, 0, l198, 0u32, l196)?;
            ops::i64_store(vm, 0, l198, 8u32, l197)?;
            l199 = l198;
            return Ok(l199);
        } else {
        }
    }
    'blk_43: {
        if ops::i32_eq(l4, 2203i32) != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 26usize, l0, l2, host)?;
            l200 = s_i32_0;
            vm.deduct_1(host)?;
            s_i32_2 = dispatch.call_p_unit_ret_i32(vm, c_map, 8usize, host)?;
            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l201 = s_i32_3;
            ops::i32_store(vm, 0, l201, 0u32, ops::i32_add(l201, 16i32))?;
            ops::i32_store(vm, 0, l201, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l201, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l201, 12u32, 1i32)?;
            s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l202 = s_i32_4;
            ops::i32_store(vm, 0, l202, 0u32, ops::i32_add(l202, 16i32))?;
            ops::i32_store(vm, 0, l202, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l202, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l202, 12u32, 1i32)?;
            s_i32_5 = dispatch.call_p_unit_ret_i32(vm, c_map, 9usize, host)?;
            s_i32_6 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l203 = s_i32_6;
            ops::i32_store(vm, 0, l203, 0u32, ops::i32_add(l203, 16i32))?;
            ops::i32_store(vm, 0, l203, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l203, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l203, 12u32, 1i32)?;
            s_i32_7 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l204 = s_i32_7;
            ops::i32_store(vm, 0, l204, 0u32, ops::i32_add(l204, 16i32))?;
            ops::i32_store(vm, 0, l204, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l204, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l204, 12u32, 1i32)?;
            s_i32_8 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l205 = s_i32_8;
            ops::i32_store(vm, 0, l205, 0u32, ops::i32_add(l205, 16i32))?;
            ops::i32_store(vm, 0, l205, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l205, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l205, 12u32, 1i32)?;
            s_i32_9 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l206 = s_i32_9;
            ops::i32_store(vm, 0, l206, 0u32, ops::i32_add(l206, 16i32))?;
            ops::i32_store(vm, 0, l206, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l206, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l206, 12u32, 1i32)?;
            s_i32_10 = ops::i32_load(vm, 0, l200, 0u32)?;
            l207 = s_i32_10;
            s_i32_10 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 20i32, host)?;
            l208 = s_i32_10;
            ops::i32_store(vm, 0, l208, 0u32, ops::i32_add(l208, 16i32))?;
            ops::i32_store(vm, 0, l208, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l208, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l208, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l208, 16u32, l207)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 10usize, 15i32, 0i32, s_i32_2, l201, l202, s_i32_5, l203, l204, l205, l206, l208, host)?;
            l209 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l200, 8u32)?;
            l210 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l211 = s_i32_0;
            ops::i32_store(vm, 0, l211, 0u32, l209)?;
            ops::i64_store(vm, 0, l211, 8u32, l210)?;
            l212 = l211;
            return Ok(l212);
        } else {
        }
    }
    'blk_44: {
        if ops::i32_eq(l4, 2211i32) != 0 {
            vm.deduct_1(host)?;
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, l5, host)?;
            l213 = s_i64_0;
            s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
            'blk_45: {
                if ops::i64_lt_u(l213, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l213, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                    s_i32_0 = ops::i32_eq(s_i32_0, 2240i32);
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_46: {
                if s_i32_0 != 0 {
                    s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l213, 1i64, host)?;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 15usize, l0, s_i64_1, host)?;
                    l214 = s_i32_0;
                    s_i64_0 = ops::i64_load(vm, 0, l214, 8u32)?;
                    l215 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 16usize, 4i64, host)?;
                    l216 = s_i32_0;
                    l217 = 0i32;
                    'blk_47: {
                        'blk_48: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_eqz(ops::i32_eqz(l217)) != 0 {
                                break 'blk_47;
                            }
                            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, l215, host)?;
                            l215 = s_i64_0;
                            s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
                            'blk_49: {
                                if ops::i64_lt_u(l215, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l215, host)?;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                                    s_i32_0 = ops::i32_eq(s_i32_0, 2205i32);
                                } else {
                                    s_i32_0 = 0i32;
                                }
                            }
                            'blk_50: {
                                if s_i32_0 != 0 {
                                    s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l215, 1i64, host)?;
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 15usize, l0, s_i64_1, host)?;
                                    l218 = s_i32_0;
                                    s_i64_1 = ops::i64_load(vm, 0, l218, 8u32)?;
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 13usize, l0, s_i64_1, host)?;
                                    l219 = s_i32_0;
                                    s_i32_1 = ops::i32_load(vm, 0, l218, 0u32)?;
                                    l220 = s_i32_1;
                                    s_i32_1 = ops::i32_load(vm, 0, l219, 0u32)?;
                                    l221 = s_i32_1;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 8i32, host)?;
                                    l222 = s_i32_1;
                                    ops::i32_store(vm, 0, l222, 0u32, l220)?;
                                    ops::i32_store(vm, 0, l222, 4u32, l221)?;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 17usize, l216, l222, host)?;
                                    s_i64_0 = ops::i64_load(vm, 0, l219, 8u32)?;
                                    l215 = s_i64_0;
                                } else {
                                    l217 = 1i32;
                                }
                            }
                            continue 'blk_48;
                            break 'blk_48;
                        }
                    }
                    vm.enter_call()?;
                    let __call_res = Self::f_ae92d5ac78e1(vm, dispatch, g_map, c_map, l0, l215, host);
                    vm.exit_call();
                    s_i32_0 = __call_res?;
                    l223 = s_i32_0;
                    s_i64_1 = ops::i64_load(vm, 0, l223, 8u32)?;
                    s_i64_0 = dispatch.call_p_i32_i64_i32_ret_i64(vm, c_map, 22usize, l0, s_i64_1, 2241i32, host)?;
                    l224 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 26i32, host)?;
                    l225 = s_i32_0;
                    ops::i32_store(vm, 0, l225, 0u32, ops::i32_add(l225, 16i32))?;
                    ops::i32_store(vm, 0, l225, 4u32, 10i32)?;
                    ops::i32_store(vm, 0, l225, 8u32, 10i32)?;
                    ops::i32_store(vm, 0, l225, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l225, 16u32, 8029462248218124127i64)?;
                    ops::i32_store8(vm, 0, l225, 24u32, 110i32)?;
                    ops::i32_store8(vm, 0, l225, 25u32, 95i32)?;
                    s_i32_1 = dispatch.call_p_i64_ret_i32(vm, c_map, 27usize, l213, host)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 28usize, l225, s_i32_1, host)?;
                    l226 = s_i32_0;
                    l227 = 0i32;
                    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 8usize, host)?;
                    l228 = s_i32_0;
                    l229 = l226;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 12i32, host)?;
                    l230 = s_i32_0;
                    ops::i32_store8(vm, 0, l230, 0u32, l227)?;
                    ops::i32_store(vm, 0, l230, 4u32, l228)?;
                    ops::i32_store(vm, 0, l230, 8u32, l229)?;
                    l231 = l230;
                    s_i32_0 = ops::i32_load(vm, 0, l223, 0u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 29usize, s_i32_0, l231, host)?;
                    l232 = s_i32_0;
                    l233 = 0i32;
                    l234 = 0i32;
                    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 8usize, host)?;
                    l235 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 8i32, host)?;
                    l236 = s_i32_0;
                    ops::i32_store8(vm, 0, l236, 0u32, l234)?;
                    ops::i32_store(vm, 0, l236, 4u32, l235)?;
                    l237 = l236;
                    s_i32_0 = ops::i32_load(vm, 0, l214, 0u32)?;
                    l238 = s_i32_0;
                    l239 = l226;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 18usize, l216, host)?;
                    l240 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l241 = s_i32_0;
                    ops::i32_store(vm, 0, l241, 0u32, ops::i32_add(l241, 16i32))?;
                    ops::i32_store(vm, 0, l241, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l241, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l241, 12u32, 1i32)?;
                    l242 = l241;
                    l243 = l232;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 28i32, host)?;
                    l244 = s_i32_0;
                    ops::i32_store8(vm, 0, l244, 0u32, l233)?;
                    ops::i32_store(vm, 0, l244, 4u32, l237)?;
                    ops::i32_store(vm, 0, l244, 8u32, l238)?;
                    ops::i32_store(vm, 0, l244, 12u32, l239)?;
                    ops::i32_store(vm, 0, l244, 16u32, l240)?;
                    ops::i32_store(vm, 0, l244, 20u32, l242)?;
                    ops::i32_store(vm, 0, l244, 24u32, l243)?;
                    l245 = l244;
                    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 16usize, 4i64, host)?;
                    l246 = s_i32_0;
                    l247 = 0i32;
                    'blk_51: {
                        'blk_52: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_eqz(ops::i32_eqz(l247)) != 0 {
                                break 'blk_51;
                            }
                            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, l224, host)?;
                            l224 = s_i64_0;
                            s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
                            'blk_53: {
                                if ops::i64_ge_u(l224, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                    return Err(WasmTrap::Unreachable);
                                } else {
                                }
                            }
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l224, host)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                            'blk_54: {
                                if ops::i32_eq(s_i32_0, 2212i32) != 0 {
                                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l224, 1i64, host)?;
                                    l224 = s_i64_0;
                                    l247 = 1i32;
                                } else {
                                    vm.enter_call()?;
                                    let __call_res = Self::f_ae92d5ac78e1(vm, dispatch, g_map, c_map, l0, l224, host);
                                    vm.exit_call();
                                    s_i32_0 = __call_res?;
                                    l248 = s_i32_0;
                                    s_i32_1 = ops::i32_load(vm, 0, l248, 0u32)?;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 17usize, l246, s_i32_1, host)?;
                                    s_i64_0 = ops::i64_load(vm, 0, l248, 8u32)?;
                                    l224 = s_i64_0;
                                }
                            }
                            continue 'blk_52;
                            break 'blk_52;
                        }
                    }
                    s_i32_2 = dispatch.call_p_unit_ret_i32(vm, c_map, 8usize, host)?;
                    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l249 = s_i32_3;
                    ops::i32_store(vm, 0, l249, 0u32, ops::i32_add(l249, 16i32))?;
                    ops::i32_store(vm, 0, l249, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l249, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l249, 12u32, 1i32)?;
                    s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l250 = s_i32_4;
                    ops::i32_store(vm, 0, l250, 0u32, ops::i32_add(l250, 16i32))?;
                    ops::i32_store(vm, 0, l250, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l250, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l250, 12u32, 1i32)?;
                    s_i32_5 = dispatch.call_p_unit_ret_i32(vm, c_map, 9usize, host)?;
                    s_i32_6 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l251 = s_i32_6;
                    ops::i32_store(vm, 0, l251, 0u32, ops::i32_add(l251, 16i32))?;
                    ops::i32_store(vm, 0, l251, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l251, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l251, 12u32, 1i32)?;
                    s_i32_7 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l252 = s_i32_7;
                    ops::i32_store(vm, 0, l252, 0u32, ops::i32_add(l252, 16i32))?;
                    ops::i32_store(vm, 0, l252, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l252, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l252, 12u32, 1i32)?;
                    s_i32_8 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l253 = s_i32_8;
                    vm.deduct_1(host)?;
                    ops::i32_store(vm, 0, l253, 0u32, ops::i32_add(l253, 16i32))?;
                    ops::i32_store(vm, 0, l253, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l253, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l253, 12u32, 1i32)?;
                    s_i32_9 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l254 = s_i32_9;
                    ops::i32_store(vm, 0, l254, 0u32, ops::i32_add(l254, 16i32))?;
                    ops::i32_store(vm, 0, l254, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l254, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l254, 12u32, 1i32)?;
                    l255 = l245;
                    s_i32_10 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 20i32, host)?;
                    l256 = s_i32_10;
                    ops::i32_store(vm, 0, l256, 0u32, ops::i32_add(l256, 16i32))?;
                    ops::i32_store(vm, 0, l256, 4u32, 1i32)?;
                    ops::i32_store(vm, 0, l256, 8u32, 1i32)?;
                    ops::i32_store(vm, 0, l256, 12u32, 1i32)?;
                    ops::i32_store(vm, 0, l256, 16u32, l255)?;
                    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 10usize, 15i32, 0i32, s_i32_2, l249, l250, s_i32_5, l251, l252, l253, l254, l256, host)?;
                    l257 = s_i32_0;
                    s_i32_2 = dispatch.call_p_unit_ret_i32(vm, c_map, 8usize, host)?;
                    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l258 = s_i32_3;
                    ops::i32_store(vm, 0, l258, 0u32, ops::i32_add(l258, 16i32))?;
                    ops::i32_store(vm, 0, l258, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l258, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l258, 12u32, 1i32)?;
                    s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l259 = s_i32_4;
                    ops::i32_store(vm, 0, l259, 0u32, ops::i32_add(l259, 16i32))?;
                    ops::i32_store(vm, 0, l259, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l259, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l259, 12u32, 1i32)?;
                    s_i32_6 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l260 = s_i32_6;
                    ops::i32_store(vm, 0, l260, 0u32, ops::i32_add(l260, 16i32))?;
                    ops::i32_store(vm, 0, l260, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l260, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l260, 12u32, 1i32)?;
                    s_i32_7 = dispatch.call_p_i32_ret_i32(vm, c_map, 18usize, l246, host)?;
                    s_i32_8 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l261 = s_i32_8;
                    ops::i32_store(vm, 0, l261, 0u32, ops::i32_add(l261, 16i32))?;
                    ops::i32_store(vm, 0, l261, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l261, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l261, 12u32, 1i32)?;
                    s_i32_9 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l262 = s_i32_9;
                    ops::i32_store(vm, 0, l262, 0u32, ops::i32_add(l262, 16i32))?;
                    ops::i32_store(vm, 0, l262, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l262, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l262, 12u32, 1i32)?;
                    s_i32_10 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l263 = s_i32_10;
                    ops::i32_store(vm, 0, l263, 0u32, ops::i32_add(l263, 16i32))?;
                    ops::i32_store(vm, 0, l263, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l263, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l263, 12u32, 1i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 10usize, 16i32, 0i32, s_i32_2, l258, l259, l231, l260, s_i32_7, l261, l262, l263, host)?;
                    l264 = s_i32_0;
                    s_i32_2 = dispatch.call_p_unit_ret_i32(vm, c_map, 8usize, host)?;
                    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l265 = s_i32_3;
                    ops::i32_store(vm, 0, l265, 0u32, ops::i32_add(l265, 16i32))?;
                    ops::i32_store(vm, 0, l265, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l265, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l265, 12u32, 1i32)?;
                    s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l266 = s_i32_4;
                    ops::i32_store(vm, 0, l266, 0u32, ops::i32_add(l266, 16i32))?;
                    ops::i32_store(vm, 0, l266, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l266, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l266, 12u32, 1i32)?;
                    s_i32_5 = dispatch.call_p_unit_ret_i32(vm, c_map, 9usize, host)?;
                    s_i32_6 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l267 = s_i32_6;
                    ops::i32_store(vm, 0, l267, 0u32, ops::i32_add(l267, 16i32))?;
                    ops::i32_store(vm, 0, l267, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l267, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l267, 12u32, 1i32)?;
                    l268 = l257;
                    l269 = l264;
                    s_i32_7 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 24i32, host)?;
                    l270 = s_i32_7;
                    ops::i32_store(vm, 0, l270, 0u32, ops::i32_add(l270, 16i32))?;
                    ops::i32_store(vm, 0, l270, 4u32, 2i32)?;
                    ops::i32_store(vm, 0, l270, 8u32, 2i32)?;
                    ops::i32_store(vm, 0, l270, 12u32, 1i32)?;
                    ops::i32_store(vm, 0, l270, 16u32, l268)?;
                    vm.deduct_1(host)?;
                    ops::i32_store(vm, 0, l270, 20u32, l269)?;
                    s_i32_8 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l271 = s_i32_8;
                    ops::i32_store(vm, 0, l271, 0u32, ops::i32_add(l271, 16i32))?;
                    ops::i32_store(vm, 0, l271, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l271, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l271, 12u32, 1i32)?;
                    s_i32_9 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l272 = s_i32_9;
                    ops::i32_store(vm, 0, l272, 0u32, ops::i32_add(l272, 16i32))?;
                    ops::i32_store(vm, 0, l272, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l272, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l272, 12u32, 1i32)?;
                    s_i32_10 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l273 = s_i32_10;
                    ops::i32_store(vm, 0, l273, 0u32, ops::i32_add(l273, 16i32))?;
                    ops::i32_store(vm, 0, l273, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l273, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l273, 12u32, 1i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 10usize, 17i32, 0i32, s_i32_2, l265, l266, s_i32_5, l267, l270, l271, l272, l273, host)?;
                    l274 = s_i32_0;
                    l275 = l224;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l276 = s_i32_0;
                    ops::i32_store(vm, 0, l276, 0u32, l274)?;
                    ops::i64_store(vm, 0, l276, 8u32, l275)?;
                    l277 = l276;
                    return Ok(l277);
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 24usize, l0, l5, host)?;
            l278 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l278, 8u32)?;
            l279 = s_i64_0;
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 16usize, 4i64, host)?;
            l280 = s_i32_0;
            l281 = 0i32;
            'blk_55: {
                'blk_56: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_eqz(ops::i32_eqz(l281)) != 0 {
                        break 'blk_55;
                    }
                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, l279, host)?;
                    l279 = s_i64_0;
                    s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
                    'blk_57: {
                        if ops::i64_ge_u(l279, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                            return Err(WasmTrap::Unreachable);
                        } else {
                        }
                    }
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l279, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                    'blk_58: {
                        if ops::i32_eq(s_i32_0, 2212i32) != 0 {
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l279, 1i64, host)?;
                            l279 = s_i64_0;
                            l281 = 1i32;
                        } else {
                            vm.enter_call()?;
                            let __call_res = Self::f_ae92d5ac78e1(vm, dispatch, g_map, c_map, l0, l279, host);
                            vm.exit_call();
                            s_i32_0 = __call_res?;
                            l282 = s_i32_0;
                            s_i32_1 = ops::i32_load(vm, 0, l282, 0u32)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 17usize, l280, s_i32_1, host)?;
                            s_i64_0 = ops::i64_load(vm, 0, l282, 8u32)?;
                            l279 = s_i64_0;
                        }
                    }
                    continue 'blk_56;
                    break 'blk_56;
                }
            }
            s_i32_2 = dispatch.call_p_unit_ret_i32(vm, c_map, 8usize, host)?;
            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l283 = s_i32_3;
            ops::i32_store(vm, 0, l283, 0u32, ops::i32_add(l283, 16i32))?;
            ops::i32_store(vm, 0, l283, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l283, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l283, 12u32, 1i32)?;
            s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l284 = s_i32_4;
            ops::i32_store(vm, 0, l284, 0u32, ops::i32_add(l284, 16i32))?;
            ops::i32_store(vm, 0, l284, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l284, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l284, 12u32, 1i32)?;
            s_i32_5 = ops::i32_load(vm, 0, l278, 0u32)?;
            s_i32_6 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l285 = s_i32_6;
            ops::i32_store(vm, 0, l285, 0u32, ops::i32_add(l285, 16i32))?;
            ops::i32_store(vm, 0, l285, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l285, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l285, 12u32, 1i32)?;
            s_i32_7 = dispatch.call_p_i32_ret_i32(vm, c_map, 18usize, l280, host)?;
            s_i32_8 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l286 = s_i32_8;
            ops::i32_store(vm, 0, l286, 0u32, ops::i32_add(l286, 16i32))?;
            ops::i32_store(vm, 0, l286, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l286, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l286, 12u32, 1i32)?;
            s_i32_9 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l287 = s_i32_9;
            ops::i32_store(vm, 0, l287, 0u32, ops::i32_add(l287, 16i32))?;
            ops::i32_store(vm, 0, l287, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l287, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l287, 12u32, 1i32)?;
            s_i32_10 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l288 = s_i32_10;
            ops::i32_store(vm, 0, l288, 0u32, ops::i32_add(l288, 16i32))?;
            ops::i32_store(vm, 0, l288, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l288, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l288, 12u32, 1i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 10usize, 16i32, 0i32, s_i32_2, l283, l284, s_i32_5, l285, s_i32_7, l286, l287, l288, host)?;
            l289 = s_i32_0;
            l290 = l279;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l291 = s_i32_0;
            ops::i32_store(vm, 0, l291, 0u32, l289)?;
            ops::i64_store(vm, 0, l291, 8u32, l290)?;
            l292 = l291;
            return Ok(l292);
        } else {
        }
    }
    vm.deduct_1(host)?;
    'blk_59: {
        if ops::i32_eq(l4, 2213i32) != 0 {
            l293 = l5;
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 16usize, 8i64, host)?;
            l294 = s_i32_0;
            l295 = 0i32;
            'blk_60: {
                'blk_61: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_eqz(ops::i32_eqz(l295)) != 0 {
                        break 'blk_60;
                    }
                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, l293, host)?;
                    l293 = s_i64_0;
                    s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
                    'blk_62: {
                        if ops::i64_ge_u(l293, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                            return Err(WasmTrap::Unreachable);
                        } else {
                        }
                    }
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l293, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                    'blk_63: {
                        if ops::i32_eq(s_i32_0, 2214i32) != 0 {
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l293, 1i64, host)?;
                            l293 = s_i64_0;
                            l295 = 1i32;
                        } else {
                            vm.enter_call()?;
                            let __call_res = Self::f_ae92d5ac78e1(vm, dispatch, g_map, c_map, l0, l293, host);
                            vm.exit_call();
                            s_i32_0 = __call_res?;
                            l296 = s_i32_0;
                            s_i32_1 = ops::i32_load(vm, 0, l296, 0u32)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 17usize, l294, s_i32_1, host)?;
                            s_i64_0 = ops::i64_load(vm, 0, l296, 8u32)?;
                            l293 = s_i64_0;
                        }
                    }
                    continue 'blk_61;
                    break 'blk_61;
                }
            }
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 18usize, l294, host)?;
            l297 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l297, 4u32)?;
            'blk_64: {
                if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 30usize, host)?;
                    l298 = s_i32_0;
                    l299 = l293;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l300 = s_i32_0;
                    ops::i32_store(vm, 0, l300, 0u32, l298)?;
                    ops::i64_store(vm, 0, l300, 8u32, l299)?;
                    l301 = l300;
                    return Ok(l301);
                } else {
                    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 6usize, 17i32, 0i32, l297, host)?;
                    l302 = s_i32_0;
                    l303 = l293;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l304 = s_i32_0;
                    ops::i32_store(vm, 0, l304, 0u32, l302)?;
                    ops::i64_store(vm, 0, l304, 8u32, l303)?;
                    l305 = l304;
                    return Ok(l305);
                }
            }
            return Err(WasmTrap::Unreachable);
        } else {
        }
    }
    'blk_65: {
        if ops::i32_eq(l4, 2448i32) != 0 {
            vm.enter_call()?;
            let __call_res = Self::f_ae92d5ac78e1(vm, dispatch, g_map, c_map, l0, l5, host);
            vm.exit_call();
            s_i32_0 = __call_res?;
            l306 = s_i32_0;
            s_i64_1 = ops::i64_load(vm, 0, l306, 8u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_ae92d5ac78e1(vm, dispatch, g_map, c_map, l0, s_i64_1, host);
            vm.exit_call();
            s_i32_0 = __call_res?;
            l307 = s_i32_0;
            s_i64_1 = ops::i64_load(vm, 0, l307, 8u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_ae92d5ac78e1(vm, dispatch, g_map, c_map, l0, s_i64_1, host);
            vm.exit_call();
            s_i32_0 = __call_res?;
            l308 = s_i32_0;
            s_i32_2 = ops::i32_load(vm, 0, l306, 0u32)?;
            l309 = s_i32_2;
            s_i32_2 = ops::i32_load(vm, 0, l307, 0u32)?;
            l310 = s_i32_2;
            s_i32_2 = ops::i32_load(vm, 0, l308, 0u32)?;
            l311 = s_i32_2;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 28i32, host)?;
            l312 = s_i32_2;
            ops::i32_store(vm, 0, l312, 0u32, ops::i32_add(l312, 16i32))?;
            ops::i32_store(vm, 0, l312, 4u32, 3i32)?;
            ops::i32_store(vm, 0, l312, 8u32, 3i32)?;
            ops::i32_store(vm, 0, l312, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l312, 16u32, l309)?;
            ops::i32_store(vm, 0, l312, 20u32, l310)?;
            ops::i32_store(vm, 0, l312, 24u32, l311)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 6usize, 18i32, 0i32, l312, host)?;
            l313 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l308, 8u32)?;
            l314 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l315 = s_i32_0;
            ops::i32_store(vm, 0, l315, 0u32, l313)?;
            ops::i64_store(vm, 0, l315, 8u32, l314)?;
            l316 = l315;
            return Ok(l316);
        } else {
        }
    }
    'blk_66: {
        if ops::i32_eq(l4, 2449i32) != 0 {
            vm.enter_call()?;
            let __call_res = Self::f_ae92d5ac78e1(vm, dispatch, g_map, c_map, l0, l5, host);
            vm.exit_call();
            s_i32_0 = __call_res?;
            l317 = s_i32_0;
            s_i64_1 = ops::i64_load(vm, 0, l317, 8u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_ae92d5ac78e1(vm, dispatch, g_map, c_map, l0, s_i64_1, host);
            vm.exit_call();
            s_i32_0 = __call_res?;
            l318 = s_i32_0;
            s_i32_2 = ops::i32_load(vm, 0, l317, 0u32)?;
            l319 = s_i32_2;
            s_i32_2 = ops::i32_load(vm, 0, l318, 0u32)?;
            l320 = s_i32_2;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 24i32, host)?;
            l321 = s_i32_2;
            ops::i32_store(vm, 0, l321, 0u32, ops::i32_add(l321, 16i32))?;
            ops::i32_store(vm, 0, l321, 4u32, 2i32)?;
            ops::i32_store(vm, 0, l321, 8u32, 2i32)?;
            ops::i32_store(vm, 0, l321, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l321, 16u32, l319)?;
            ops::i32_store(vm, 0, l321, 20u32, l320)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 6usize, 19i32, 0i32, l321, host)?;
            l322 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l318, 8u32)?;
            l323 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l324 = s_i32_0;
            ops::i32_store(vm, 0, l324, 0u32, l322)?;
            ops::i64_store(vm, 0, l324, 8u32, l323)?;
            l325 = l324;
            return Ok(l325);
        } else {
        }
    }
    'blk_67: {
        if ops::i32_eq(l4, 2450i32) != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 15usize, l0, l5, host)?;
            l326 = s_i32_0;
            s_i64_1 = ops::i64_load(vm, 0, l326, 8u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 13usize, l0, s_i64_1, host)?;
            l327 = s_i32_0;
            s_i64_1 = ops::i64_load(vm, 0, l327, 8u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_ae92d5ac78e1(vm, dispatch, g_map, c_map, l0, s_i64_1, host);
            vm.exit_call();
            s_i32_0 = __call_res?;
            l328 = s_i32_0;
            s_i64_1 = ops::i64_load(vm, 0, l328, 8u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_ae92d5ac78e1(vm, dispatch, g_map, c_map, l0, s_i64_1, host);
            vm.exit_call();
            s_i32_0 = __call_res?;
            l329 = s_i32_0;
            s_i32_2 = dispatch.call_p_unit_ret_i32(vm, c_map, 8usize, host)?;
            s_i32_3 = ops::i32_load(vm, 0, l327, 0u32)?;
            s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l330 = s_i32_4;
            ops::i32_store(vm, 0, l330, 0u32, ops::i32_add(l330, 16i32))?;
            ops::i32_store(vm, 0, l330, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l330, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l330, 12u32, 1i32)?;
            s_i32_5 = dispatch.call_p_unit_ret_i32(vm, c_map, 9usize, host)?;
            s_i32_6 = ops::i32_load(vm, 0, l326, 0u32)?;
            l331 = s_i32_6;
            s_i32_6 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 20i32, host)?;
            l332 = s_i32_6;
            ops::i32_store(vm, 0, l332, 0u32, ops::i32_add(l332, 16i32))?;
            ops::i32_store(vm, 0, l332, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l332, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l332, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l332, 16u32, l331)?;
            s_i32_7 = ops::i32_load(vm, 0, l328, 0u32)?;
            l333 = s_i32_7;
            s_i32_7 = ops::i32_load(vm, 0, l329, 0u32)?;
            l334 = s_i32_7;
            vm.deduct_1(host)?;
            s_i32_7 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 24i32, host)?;
            l335 = s_i32_7;
            ops::i32_store(vm, 0, l335, 0u32, ops::i32_add(l335, 16i32))?;
            ops::i32_store(vm, 0, l335, 4u32, 2i32)?;
            ops::i32_store(vm, 0, l335, 8u32, 2i32)?;
            ops::i32_store(vm, 0, l335, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l335, 16u32, l333)?;
            ops::i32_store(vm, 0, l335, 20u32, l334)?;
            s_i32_8 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l336 = s_i32_8;
            ops::i32_store(vm, 0, l336, 0u32, ops::i32_add(l336, 16i32))?;
            ops::i32_store(vm, 0, l336, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l336, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l336, 12u32, 1i32)?;
            s_i32_9 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l337 = s_i32_9;
            ops::i32_store(vm, 0, l337, 0u32, ops::i32_add(l337, 16i32))?;
            ops::i32_store(vm, 0, l337, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l337, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l337, 12u32, 1i32)?;
            s_i32_10 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l338 = s_i32_10;
            ops::i32_store(vm, 0, l338, 0u32, ops::i32_add(l338, 16i32))?;
            ops::i32_store(vm, 0, l338, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l338, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l338, 12u32, 1i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 10usize, 20i32, 0i32, s_i32_2, s_i32_3, l330, s_i32_5, l332, l335, l336, l337, l338, host)?;
            l339 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l329, 8u32)?;
            l340 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l341 = s_i32_0;
            ops::i32_store(vm, 0, l341, 0u32, l339)?;
            ops::i64_store(vm, 0, l341, 8u32, l340)?;
            l342 = l341;
            return Ok(l342);
        } else {
        }
    }
    'blk_68: {
        if ops::i32_eq(l4, 2451i32) != 0 {
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l343 = s_i32_2;
            ops::i32_store(vm, 0, l343, 0u32, ops::i32_add(l343, 16i32))?;
            ops::i32_store(vm, 0, l343, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l343, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l343, 12u32, 1i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 6usize, 21i32, 0i32, l343, host)?;
            l344 = s_i32_0;
            l345 = l5;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l346 = s_i32_0;
            ops::i32_store(vm, 0, l346, 0u32, l344)?;
            ops::i64_store(vm, 0, l346, 8u32, l345)?;
            l347 = l346;
            return Ok(l347);
        } else {
        }
    }
    'blk_69: {
        if ops::i32_eq(l4, 2452i32) != 0 {
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l348 = s_i32_2;
            ops::i32_store(vm, 0, l348, 0u32, ops::i32_add(l348, 16i32))?;
            ops::i32_store(vm, 0, l348, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l348, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l348, 12u32, 1i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 6usize, 22i32, 0i32, l348, host)?;
            l349 = s_i32_0;
            l350 = l5;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l351 = s_i32_0;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l351, 0u32, l349)?;
            ops::i64_store(vm, 0, l351, 8u32, l350)?;
            l352 = l351;
            return Ok(l352);
        } else {
        }
    }
    'blk_70: {
        if ops::i32_eq(l4, 2453i32) != 0 {
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, l5, host)?;
            l353 = s_i64_0;
            s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
            'blk_71: {
                if ops::i64_lt_u(l353, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l353, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                    s_i32_0 = ops::i32_eq(s_i32_0, 316i32);
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_72: {
                if s_i32_0 != 0 {
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l354 = s_i32_2;
                    vm.deduct_1(host)?;
                    ops::i32_store(vm, 0, l354, 0u32, ops::i32_add(l354, 16i32))?;
                    ops::i32_store(vm, 0, l354, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l354, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l354, 12u32, 1i32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 6usize, 23i32, 0i32, l354, host)?;
                    l355 = s_i32_0;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l353, 1i64, host)?;
                    l356 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l357 = s_i32_0;
                    ops::i32_store(vm, 0, l357, 0u32, l355)?;
                    ops::i64_store(vm, 0, l357, 8u32, l356)?;
                    l358 = l357;
                    return Ok(l358);
                } else {
                    vm.enter_call()?;
                    let __call_res = Self::f_ae92d5ac78e1(vm, dispatch, g_map, c_map, l0, l353, host);
                    vm.exit_call();
                    s_i32_0 = __call_res?;
                    l359 = s_i32_0;
                    vm.deduct_1(host)?;
                    s_i32_2 = ops::i32_load(vm, 0, l359, 0u32)?;
                    l360 = s_i32_2;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 20i32, host)?;
                    l361 = s_i32_2;
                    ops::i32_store(vm, 0, l361, 0u32, ops::i32_add(l361, 16i32))?;
                    ops::i32_store(vm, 0, l361, 4u32, 1i32)?;
                    ops::i32_store(vm, 0, l361, 8u32, 1i32)?;
                    ops::i32_store(vm, 0, l361, 12u32, 1i32)?;
                    ops::i32_store(vm, 0, l361, 16u32, l360)?;
                    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 6usize, 23i32, 0i32, l361, host)?;
                    l362 = s_i32_0;
                    s_i64_0 = ops::i64_load(vm, 0, l359, 8u32)?;
                    l363 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l364 = s_i32_0;
                    ops::i32_store(vm, 0, l364, 0u32, l362)?;
                    ops::i64_store(vm, 0, l364, 8u32, l363)?;
                    l365 = l364;
                    return Ok(l365);
                }
            }
            return Err(WasmTrap::Unreachable);
        } else {
        }
    }
    'blk_73: {
        if ops::i32_eq(l4, 2455i32) != 0 {
            s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 30usize, host)?;
            l366 = s_i32_0;
            l367 = l5;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l368 = s_i32_0;
            ops::i32_store(vm, 0, l368, 0u32, l366)?;
            ops::i64_store(vm, 0, l368, 8u32, l367)?;
            l369 = l368;
            return Ok(l369);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 31usize, l4, host)?;
    'blk_74: {
        if s_i32_0 != 0 {
            vm.deduct_1(host)?;
            vm.enter_call()?;
            let __call_res = Self::f_ae92d5ac78e1(vm, dispatch, g_map, c_map, l0, l5, host);
            vm.exit_call();
            s_i32_0 = __call_res?;
            l370 = s_i32_0;
            s_i32_2 = ops::i32_load(vm, 0, l370, 0u32)?;
            l371 = s_i32_2;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 20i32, host)?;
            l372 = s_i32_2;
            ops::i32_store(vm, 0, l372, 0u32, ops::i32_add(l372, 16i32))?;
            ops::i32_store(vm, 0, l372, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l372, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l372, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l372, 16u32, l371)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 6usize, 25i32, l4, l372, host)?;
            l373 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l370, 8u32)?;
            l374 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l375 = s_i32_0;
            ops::i32_store(vm, 0, l375, 0u32, l373)?;
            ops::i64_store(vm, 0, l375, 8u32, l374)?;
            l376 = l375;
            return Ok(l376);
        } else {
        }
    }
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 32usize, l4, host)?;
    'blk_75: {
        if s_i32_0 != 0 {
            vm.enter_call()?;
            let __call_res = Self::f_ae92d5ac78e1(vm, dispatch, g_map, c_map, l0, l5, host);
            vm.exit_call();
            s_i32_0 = __call_res?;
            l377 = s_i32_0;
            s_i64_1 = ops::i64_load(vm, 0, l377, 8u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_ae92d5ac78e1(vm, dispatch, g_map, c_map, l0, s_i64_1, host);
            vm.exit_call();
            s_i32_0 = __call_res?;
            l378 = s_i32_0;
            s_i32_2 = ops::i32_load(vm, 0, l377, 0u32)?;
            l379 = s_i32_2;
            s_i32_2 = ops::i32_load(vm, 0, l378, 0u32)?;
            l380 = s_i32_2;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 24i32, host)?;
            l381 = s_i32_2;
            ops::i32_store(vm, 0, l381, 0u32, ops::i32_add(l381, 16i32))?;
            ops::i32_store(vm, 0, l381, 4u32, 2i32)?;
            ops::i32_store(vm, 0, l381, 8u32, 2i32)?;
            ops::i32_store(vm, 0, l381, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l381, 16u32, l379)?;
            ops::i32_store(vm, 0, l381, 20u32, l380)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 6usize, 26i32, l4, l381, host)?;
            l382 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l378, 8u32)?;
            l383 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l384 = s_i32_0;
            ops::i32_store(vm, 0, l384, 0u32, l382)?;
            ops::i64_store(vm, 0, l384, 8u32, l383)?;
            l385 = l384;
            return Ok(l385);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 33usize, l4, host)?;
    'blk_76: {
        if s_i32_0 != 0 {
            vm.enter_call()?;
            let __call_res = Self::f_ae92d5ac78e1(vm, dispatch, g_map, c_map, l0, l5, host);
            vm.exit_call();
            s_i32_0 = __call_res?;
            l386 = s_i32_0;
            s_i64_1 = ops::i64_load(vm, 0, l386, 8u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_ae92d5ac78e1(vm, dispatch, g_map, c_map, l0, s_i64_1, host);
            vm.exit_call();
            s_i32_0 = __call_res?;
            l387 = s_i32_0;
            s_i64_1 = ops::i64_load(vm, 0, l387, 8u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_ae92d5ac78e1(vm, dispatch, g_map, c_map, l0, s_i64_1, host);
            vm.exit_call();
            s_i32_0 = __call_res?;
            l388 = s_i32_0;
            s_i32_2 = ops::i32_load(vm, 0, l386, 0u32)?;
            l389 = s_i32_2;
            s_i32_2 = ops::i32_load(vm, 0, l387, 0u32)?;
            l390 = s_i32_2;
            s_i32_2 = ops::i32_load(vm, 0, l388, 0u32)?;
            l391 = s_i32_2;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 28i32, host)?;
            l392 = s_i32_2;
            ops::i32_store(vm, 0, l392, 0u32, ops::i32_add(l392, 16i32))?;
            ops::i32_store(vm, 0, l392, 4u32, 3i32)?;
            ops::i32_store(vm, 0, l392, 8u32, 3i32)?;
            ops::i32_store(vm, 0, l392, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l392, 16u32, l389)?;
            ops::i32_store(vm, 0, l392, 20u32, l390)?;
            ops::i32_store(vm, 0, l392, 24u32, l391)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 6usize, 27i32, l4, l392, host)?;
            l393 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l388, 8u32)?;
            l394 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l395 = s_i32_0;
            ops::i32_store(vm, 0, l395, 0u32, l393)?;
            ops::i64_store(vm, 0, l395, 8u32, l394)?;
            l396 = l395;
            return Ok(l396);
        } else {
        }
    }
    'blk_77: {
        if ops::i32_eq(l4, 2562i32) != 0 {
            vm.enter_call()?;
            let __call_res = Self::f_ae92d5ac78e1(vm, dispatch, g_map, c_map, l0, l5, host);
            vm.exit_call();
            s_i32_0 = __call_res?;
            l397 = s_i32_0;
            s_i64_1 = ops::i64_load(vm, 0, l397, 8u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 15usize, l0, s_i64_1, host)?;
            l398 = s_i32_0;
            s_i32_2 = dispatch.call_p_unit_ret_i32(vm, c_map, 8usize, host)?;
            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l399 = s_i32_3;
            ops::i32_store(vm, 0, l399, 0u32, ops::i32_add(l399, 16i32))?;
            ops::i32_store(vm, 0, l399, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l399, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l399, 12u32, 1i32)?;
            s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l400 = s_i32_4;
            ops::i32_store(vm, 0, l400, 0u32, ops::i32_add(l400, 16i32))?;
            ops::i32_store(vm, 0, l400, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l400, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l400, 12u32, 1i32)?;
            s_i32_5 = dispatch.call_p_unit_ret_i32(vm, c_map, 9usize, host)?;
            s_i32_6 = ops::i32_load(vm, 0, l398, 0u32)?;
            l401 = s_i32_6;
            s_i32_6 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 20i32, host)?;
            l402 = s_i32_6;
            ops::i32_store(vm, 0, l402, 0u32, ops::i32_add(l402, 16i32))?;
            ops::i32_store(vm, 0, l402, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l402, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l402, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l402, 16u32, l401)?;
            s_i32_7 = ops::i32_load(vm, 0, l397, 0u32)?;
            l403 = s_i32_7;
            s_i32_7 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 20i32, host)?;
            l404 = s_i32_7;
            ops::i32_store(vm, 0, l404, 0u32, ops::i32_add(l404, 16i32))?;
            ops::i32_store(vm, 0, l404, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l404, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l404, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l404, 16u32, l403)?;
            s_i32_8 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l405 = s_i32_8;
            ops::i32_store(vm, 0, l405, 0u32, ops::i32_add(l405, 16i32))?;
            ops::i32_store(vm, 0, l405, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l405, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l405, 12u32, 1i32)?;
            s_i32_9 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            vm.deduct_1(host)?;
            l406 = s_i32_9;
            ops::i32_store(vm, 0, l406, 0u32, ops::i32_add(l406, 16i32))?;
            ops::i32_store(vm, 0, l406, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l406, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l406, 12u32, 1i32)?;
            s_i32_10 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l407 = s_i32_10;
            ops::i32_store(vm, 0, l407, 0u32, ops::i32_add(l407, 16i32))?;
            ops::i32_store(vm, 0, l407, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l407, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l407, 12u32, 1i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 10usize, 28i32, 0i32, s_i32_2, l399, l400, s_i32_5, l402, l404, l405, l406, l407, host)?;
            l408 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l398, 8u32)?;
            l409 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l410 = s_i32_0;
            ops::i32_store(vm, 0, l410, 0u32, l408)?;
            ops::i64_store(vm, 0, l410, 8u32, l409)?;
            l411 = l410;
            return Ok(l411);
        } else {
        }
    }
    'blk_78: {
        if ops::i32_eq(l4, 2227i32) != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 24usize, l0, l5, host)?;
            l412 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l412, 8u32)?;
            l413 = s_i64_0;
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 16usize, 4i64, host)?;
            l414 = s_i32_0;
            l415 = 0i32;
            'blk_79: {
                'blk_80: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_eqz(ops::i32_eqz(l415)) != 0 {
                        break 'blk_79;
                    }
                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, l413, host)?;
                    l413 = s_i64_0;
                    s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
                    'blk_81: {
                        if ops::i64_ge_u(l413, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                            return Err(WasmTrap::Unreachable);
                        } else {
                        }
                    }
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l413, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                    'blk_82: {
                        if ops::i32_eq(s_i32_0, 2228i32) != 0 {
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l413, 1i64, host)?;
                            l413 = s_i64_0;
                            l415 = 1i32;
                        } else {
                            s_i64_0 = dispatch.call_p_i32_i64_i32_ret_i64(vm, c_map, 22usize, l0, l413, 2229i32, host)?;
                            l413 = s_i64_0;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 13usize, l0, l413, host)?;
                            l416 = s_i32_0;
                            s_i64_1 = ops::i64_load(vm, 0, l416, 8u32)?;
                            vm.enter_call()?;
                            let __call_res = Self::f_ae92d5ac78e1(vm, dispatch, g_map, c_map, l0, s_i64_1, host);
                            vm.exit_call();
                            s_i32_0 = __call_res?;
                            l417 = s_i32_0;
                            s_i32_1 = ops::i32_load(vm, 0, l416, 0u32)?;
                            l418 = s_i32_1;
                            s_i32_1 = ops::i32_load(vm, 0, l417, 0u32)?;
                            l419 = s_i32_1;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 8i32, host)?;
                            l420 = s_i32_1;
                            ops::i32_store(vm, 0, l420, 0u32, l418)?;
                            ops::i32_store(vm, 0, l420, 4u32, l419)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 17usize, l414, l420, host)?;
                            s_i64_0 = ops::i64_load(vm, 0, l417, 8u32)?;
                            l413 = s_i64_0;
                        }
                    }
                    continue 'blk_80;
                    break 'blk_80;
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l414, 4u32)?;
            'blk_83: {
                if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                    return Err(WasmTrap::Unreachable);
                } else {
                }
            }
            s_i32_2 = dispatch.call_p_unit_ret_i32(vm, c_map, 8usize, host)?;
            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l421 = s_i32_3;
            ops::i32_store(vm, 0, l421, 0u32, ops::i32_add(l421, 16i32))?;
            ops::i32_store(vm, 0, l421, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l421, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l421, 12u32, 1i32)?;
            s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l422 = s_i32_4;
            ops::i32_store(vm, 0, l422, 0u32, ops::i32_add(l422, 16i32))?;
            ops::i32_store(vm, 0, l422, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l422, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l422, 12u32, 1i32)?;
            s_i32_5 = ops::i32_load(vm, 0, l412, 0u32)?;
            s_i32_6 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l423 = s_i32_6;
            ops::i32_store(vm, 0, l423, 0u32, ops::i32_add(l423, 16i32))?;
            ops::i32_store(vm, 0, l423, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l423, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l423, 12u32, 1i32)?;
            s_i32_7 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l424 = s_i32_7;
            ops::i32_store(vm, 0, l424, 0u32, ops::i32_add(l424, 16i32))?;
            ops::i32_store(vm, 0, l424, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l424, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l424, 12u32, 1i32)?;
            s_i32_8 = dispatch.call_p_i32_ret_i32(vm, c_map, 18usize, l414, host)?;
            s_i32_9 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l425 = s_i32_9;
            ops::i32_store(vm, 0, l425, 0u32, ops::i32_add(l425, 16i32))?;
            ops::i32_store(vm, 0, l425, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l425, 8u32, 0i32)?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l425, 12u32, 1i32)?;
            s_i32_10 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l426 = s_i32_10;
            ops::i32_store(vm, 0, l426, 0u32, ops::i32_add(l426, 16i32))?;
            ops::i32_store(vm, 0, l426, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l426, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l426, 12u32, 1i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 10usize, 29i32, 0i32, s_i32_2, l421, l422, s_i32_5, l423, l424, s_i32_8, l425, l426, host)?;
            l427 = s_i32_0;
            l428 = l413;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l429 = s_i32_0;
            ops::i32_store(vm, 0, l429, 0u32, l427)?;
            ops::i64_store(vm, 0, l429, 8u32, l428)?;
            l430 = l429;
            return Ok(l430);
        } else {
        }
    }
    'blk_84: {
        if ops::i32_eq(l4, 2549i32) != 0 {
            vm.enter_call()?;
            let __call_res = Self::f_ae92d5ac78e1(vm, dispatch, g_map, c_map, l0, l5, host);
            vm.exit_call();
            s_i32_0 = __call_res?;
            l431 = s_i32_0;
            s_i64_1 = ops::i64_load(vm, 0, l431, 8u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 13usize, l0, s_i64_1, host)?;
            l432 = s_i32_0;
            s_i32_2 = dispatch.call_p_unit_ret_i32(vm, c_map, 8usize, host)?;
            s_i32_3 = ops::i32_load(vm, 0, l432, 0u32)?;
            s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l433 = s_i32_4;
            ops::i32_store(vm, 0, l433, 0u32, ops::i32_add(l433, 16i32))?;
            ops::i32_store(vm, 0, l433, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l433, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l433, 12u32, 1i32)?;
            s_i32_5 = dispatch.call_p_unit_ret_i32(vm, c_map, 9usize, host)?;
            s_i32_6 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l434 = s_i32_6;
            ops::i32_store(vm, 0, l434, 0u32, ops::i32_add(l434, 16i32))?;
            ops::i32_store(vm, 0, l434, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l434, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l434, 12u32, 1i32)?;
            s_i32_7 = ops::i32_load(vm, 0, l431, 0u32)?;
            l435 = s_i32_7;
            s_i32_7 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 20i32, host)?;
            l436 = s_i32_7;
            ops::i32_store(vm, 0, l436, 0u32, ops::i32_add(l436, 16i32))?;
            ops::i32_store(vm, 0, l436, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l436, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l436, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l436, 16u32, l435)?;
            s_i32_8 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l437 = s_i32_8;
            ops::i32_store(vm, 0, l437, 0u32, ops::i32_add(l437, 16i32))?;
            ops::i32_store(vm, 0, l437, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l437, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l437, 12u32, 1i32)?;
            s_i32_9 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l438 = s_i32_9;
            ops::i32_store(vm, 0, l438, 0u32, ops::i32_add(l438, 16i32))?;
            ops::i32_store(vm, 0, l438, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l438, 8u32, 0i32)?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l438, 12u32, 1i32)?;
            s_i32_10 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l439 = s_i32_10;
            ops::i32_store(vm, 0, l439, 0u32, ops::i32_add(l439, 16i32))?;
            ops::i32_store(vm, 0, l439, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l439, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l439, 12u32, 1i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 10usize, 30i32, 0i32, s_i32_2, s_i32_3, l433, s_i32_5, l434, l436, l437, l438, l439, host)?;
            l440 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l432, 8u32)?;
            l441 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l442 = s_i32_0;
            ops::i32_store(vm, 0, l442, 0u32, l440)?;
            ops::i64_store(vm, 0, l442, 8u32, l441)?;
            l443 = l442;
            return Ok(l443);
        } else {
        }
    }
    'blk_85: {
        if ops::i32_eq(l4, 2550i32) != 0 {
            vm.enter_call()?;
            let __call_res = Self::f_ae92d5ac78e1(vm, dispatch, g_map, c_map, l0, l5, host);
            vm.exit_call();
            s_i32_0 = __call_res?;
            l444 = s_i32_0;
            s_i64_1 = ops::i64_load(vm, 0, l444, 8u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 13usize, l0, s_i64_1, host)?;
            l445 = s_i32_0;
            s_i64_1 = ops::i64_load(vm, 0, l445, 8u32)?;
            vm.enter_call()?;
            let __call_res = Self::f_ae92d5ac78e1(vm, dispatch, g_map, c_map, l0, s_i64_1, host);
            vm.exit_call();
            s_i32_0 = __call_res?;
            l446 = s_i32_0;
            s_i32_2 = dispatch.call_p_unit_ret_i32(vm, c_map, 8usize, host)?;
            s_i32_3 = ops::i32_load(vm, 0, l445, 0u32)?;
            s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l447 = s_i32_4;
            ops::i32_store(vm, 0, l447, 0u32, ops::i32_add(l447, 16i32))?;
            ops::i32_store(vm, 0, l447, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l447, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l447, 12u32, 1i32)?;
            s_i32_5 = dispatch.call_p_unit_ret_i32(vm, c_map, 9usize, host)?;
            s_i32_6 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l448 = s_i32_6;
            ops::i32_store(vm, 0, l448, 0u32, ops::i32_add(l448, 16i32))?;
            ops::i32_store(vm, 0, l448, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l448, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l448, 12u32, 1i32)?;
            s_i32_7 = ops::i32_load(vm, 0, l444, 0u32)?;
            l449 = s_i32_7;
            s_i32_7 = ops::i32_load(vm, 0, l446, 0u32)?;
            l450 = s_i32_7;
            s_i32_7 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 24i32, host)?;
            l451 = s_i32_7;
            ops::i32_store(vm, 0, l451, 0u32, ops::i32_add(l451, 16i32))?;
            ops::i32_store(vm, 0, l451, 4u32, 2i32)?;
            ops::i32_store(vm, 0, l451, 8u32, 2i32)?;
            ops::i32_store(vm, 0, l451, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l451, 16u32, l449)?;
            ops::i32_store(vm, 0, l451, 20u32, l450)?;
            s_i32_8 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l452 = s_i32_8;
            ops::i32_store(vm, 0, l452, 0u32, ops::i32_add(l452, 16i32))?;
            ops::i32_store(vm, 0, l452, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l452, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l452, 12u32, 1i32)?;
            vm.deduct_1(host)?;
            s_i32_9 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l453 = s_i32_9;
            ops::i32_store(vm, 0, l453, 0u32, ops::i32_add(l453, 16i32))?;
            ops::i32_store(vm, 0, l453, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l453, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l453, 12u32, 1i32)?;
            s_i32_10 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l454 = s_i32_10;
            ops::i32_store(vm, 0, l454, 0u32, ops::i32_add(l454, 16i32))?;
            ops::i32_store(vm, 0, l454, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l454, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l454, 12u32, 1i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 10usize, 31i32, 0i32, s_i32_2, s_i32_3, l447, s_i32_5, l448, l451, l452, l453, l454, host)?;
            l455 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l446, 8u32)?;
            l456 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l457 = s_i32_0;
            ops::i32_store(vm, 0, l457, 0u32, l455)?;
            ops::i64_store(vm, 0, l457, 8u32, l456)?;
            l458 = l457;
            return Ok(l458);
        } else {
        }
    }
    'blk_86: {
        if ops::i32_eq(l4, 2233i32) != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 24usize, l0, l5, host)?;
            l459 = s_i32_0;
            s_i64_1 = ops::i64_load(vm, 0, l459, 8u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 13usize, l0, s_i64_1, host)?;
            l460 = s_i32_0;
            s_i64_1 = ops::i64_load(vm, 0, l460, 8u32)?;
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, s_i64_1, host)?;
            l461 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l463 = s_i32_0;
            ops::i32_store(vm, 0, l463, 0u32, ops::i32_add(l463, 16i32))?;
            ops::i32_store(vm, 0, l463, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l463, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l463, 12u32, 1i32)?;
            l462 = l463;
            s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
            'blk_87: {
                if ops::i64_lt_u(l461, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l461, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                    s_i32_0 = ops::i32_eq(s_i32_0, 316i32);
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_88: {
                if s_i32_0 != 0 {
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l461, 1i64, host)?;
                    l461 = s_i64_0;
                } else {
                    vm.enter_call()?;
                    let __call_res = Self::f_ae92d5ac78e1(vm, dispatch, g_map, c_map, l0, l461, host);
                    vm.exit_call();
                    s_i32_0 = __call_res?;
                    l464 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l464, 0u32)?;
                    l465 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 20i32, host)?;
                    l466 = s_i32_0;
                    ops::i32_store(vm, 0, l466, 0u32, ops::i32_add(l466, 16i32))?;
                    ops::i32_store(vm, 0, l466, 4u32, 1i32)?;
                    ops::i32_store(vm, 0, l466, 8u32, 1i32)?;
                    ops::i32_store(vm, 0, l466, 12u32, 1i32)?;
                    ops::i32_store(vm, 0, l466, 16u32, l465)?;
                    l462 = l466;
                    s_i64_0 = ops::i64_load(vm, 0, l464, 8u32)?;
                    l461 = s_i64_0;
                }
            }
            s_i32_2 = dispatch.call_p_unit_ret_i32(vm, c_map, 8usize, host)?;
            s_i32_3 = ops::i32_load(vm, 0, l460, 0u32)?;
            s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l467 = s_i32_4;
            ops::i32_store(vm, 0, l467, 0u32, ops::i32_add(l467, 16i32))?;
            ops::i32_store(vm, 0, l467, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l467, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l467, 12u32, 1i32)?;
            vm.deduct_1(host)?;
            s_i32_5 = ops::i32_load(vm, 0, l459, 0u32)?;
            s_i32_6 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l468 = s_i32_6;
            ops::i32_store(vm, 0, l468, 0u32, ops::i32_add(l468, 16i32))?;
            ops::i32_store(vm, 0, l468, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l468, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l468, 12u32, 1i32)?;
            s_i32_8 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l469 = s_i32_8;
            ops::i32_store(vm, 0, l469, 0u32, ops::i32_add(l469, 16i32))?;
            ops::i32_store(vm, 0, l469, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l469, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l469, 12u32, 1i32)?;
            s_i32_9 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l470 = s_i32_9;
            ops::i32_store(vm, 0, l470, 0u32, ops::i32_add(l470, 16i32))?;
            ops::i32_store(vm, 0, l470, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l470, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l470, 12u32, 1i32)?;
            s_i32_10 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l471 = s_i32_10;
            ops::i32_store(vm, 0, l471, 0u32, ops::i32_add(l471, 16i32))?;
            ops::i32_store(vm, 0, l471, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l471, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l471, 12u32, 1i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 10usize, 32i32, 0i32, s_i32_2, s_i32_3, l467, s_i32_5, l468, l462, l469, l470, l471, host)?;
            l472 = s_i32_0;
            l473 = l461;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l474 = s_i32_0;
            ops::i32_store(vm, 0, l474, 0u32, l472)?;
            ops::i64_store(vm, 0, l474, 8u32, l473)?;
            l475 = l474;
            return Ok(l475);
        } else {
        }
    }
    'blk_89: {
        if ops::i32_eq(l4, 2234i32) != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 15usize, l0, l5, host)?;
            l476 = s_i32_0;
            s_i32_2 = dispatch.call_p_unit_ret_i32(vm, c_map, 8usize, host)?;
            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l477 = s_i32_3;
            ops::i32_store(vm, 0, l477, 0u32, ops::i32_add(l477, 16i32))?;
            ops::i32_store(vm, 0, l477, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l477, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l477, 12u32, 1i32)?;
            s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l478 = s_i32_4;
            ops::i32_store(vm, 0, l478, 0u32, ops::i32_add(l478, 16i32))?;
            ops::i32_store(vm, 0, l478, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l478, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l478, 12u32, 1i32)?;
            s_i32_5 = dispatch.call_p_unit_ret_i32(vm, c_map, 9usize, host)?;
            s_i32_6 = ops::i32_load(vm, 0, l476, 0u32)?;
            l479 = s_i32_6;
            s_i32_6 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 20i32, host)?;
            l480 = s_i32_6;
            ops::i32_store(vm, 0, l480, 0u32, ops::i32_add(l480, 16i32))?;
            ops::i32_store(vm, 0, l480, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l480, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l480, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l480, 16u32, l479)?;
            s_i32_7 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l481 = s_i32_7;
            ops::i32_store(vm, 0, l481, 0u32, ops::i32_add(l481, 16i32))?;
            ops::i32_store(vm, 0, l481, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l481, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l481, 12u32, 1i32)?;
            s_i32_8 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l482 = s_i32_8;
            ops::i32_store(vm, 0, l482, 0u32, ops::i32_add(l482, 16i32))?;
            ops::i32_store(vm, 0, l482, 4u32, 0i32)?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l482, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l482, 12u32, 1i32)?;
            s_i32_9 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l483 = s_i32_9;
            ops::i32_store(vm, 0, l483, 0u32, ops::i32_add(l483, 16i32))?;
            ops::i32_store(vm, 0, l483, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l483, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l483, 12u32, 1i32)?;
            s_i32_10 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l484 = s_i32_10;
            ops::i32_store(vm, 0, l484, 0u32, ops::i32_add(l484, 16i32))?;
            ops::i32_store(vm, 0, l484, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l484, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l484, 12u32, 1i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 10usize, 33i32, 0i32, s_i32_2, l477, l478, s_i32_5, l480, l481, l482, l483, l484, host)?;
            l485 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l476, 8u32)?;
            l486 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l487 = s_i32_0;
            ops::i32_store(vm, 0, l487, 0u32, l485)?;
            ops::i64_store(vm, 0, l487, 8u32, l486)?;
            l488 = l487;
            return Ok(l488);
        } else {
        }
    }
    'blk_90: {
        if ops::i32_eq(l4, 2235i32) != 0 {
            s_i32_0 = 1i32;
        } else {
            'blk_91: {
                if ops::i32_eq(l4, 2236i32) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    'blk_92: {
                        if ops::i32_eq(l4, 2237i32) != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_0 = ops::i32_eq(l4, 2551i32);
                        }
                    }
                }
            }
        }
    }
    'blk_93: {
        if s_i32_0 != 0 {
            l489 = l5;
            'blk_94: {
                if ops::i32_eq(l4, 2551i32) != 0 {
                    vm.enter_call()?;
                    let __call_res = Self::f_ae92d5ac78e1(vm, dispatch, g_map, c_map, l0, l489, host);
                    vm.exit_call();
                    s_i32_0 = __call_res?;
                    l494 = s_i32_0;
                    s_i64_1 = ops::i64_load(vm, 0, l494, 8u32)?;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 15usize, l0, s_i64_1, host)?;
                    l495 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l494, 0u32)?;
                    l492 = s_i32_0;
                    l493 = 1i32;
                    s_i32_0 = ops::i32_load(vm, 0, l495, 0u32)?;
                    l490 = s_i32_0;
                    l491 = 1i32;
                    s_i64_0 = ops::i64_load(vm, 0, l495, 8u32)?;
                    l489 = s_i64_0;
                } else {
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 15usize, l0, l489, host)?;
                    l496 = s_i32_0;
                    s_i64_1 = ops::i64_load(vm, 0, l496, 8u32)?;
                    vm.enter_call()?;
                    let __call_res = Self::f_ae92d5ac78e1(vm, dispatch, g_map, c_map, l0, s_i64_1, host);
                    vm.exit_call();
                    s_i32_0 = __call_res?;
                    l497 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l496, 0u32)?;
                    l490 = s_i32_0;
                    l491 = 1i32;
                    s_i32_0 = ops::i32_load(vm, 0, l497, 0u32)?;
                    l492 = s_i32_0;
                    l493 = 1i32;
                    s_i64_0 = ops::i64_load(vm, 0, l497, 8u32)?;
                    l489 = s_i64_0;
                }
            }
            'blk_95: {
                if ops::i32_eq(l4, 2235i32) != 0 {
                    s_i32_0 = 34i32;
                } else {
                    'blk_96: {
                        if ops::i32_eq(l4, 2236i32) != 0 {
                            s_i32_0 = 35i32;
                        } else {
                            'blk_97: {
                                if ops::i32_eq(l4, 2237i32) != 0 {
                                    s_i32_0 = 36i32;
                                } else {
                                    s_i32_0 = 37i32;
                                }
                            }
                        }
                    }
                }
            }
            l498 = s_i32_0;
            s_i32_2 = dispatch.call_p_unit_ret_i32(vm, c_map, 8usize, host)?;
            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l499 = s_i32_3;
            ops::i32_store(vm, 0, l499, 0u32, ops::i32_add(l499, 16i32))?;
            ops::i32_store(vm, 0, l499, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l499, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l499, 12u32, 1i32)?;
            s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l500 = s_i32_4;
            ops::i32_store(vm, 0, l500, 0u32, ops::i32_add(l500, 16i32))?;
            ops::i32_store(vm, 0, l500, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l500, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l500, 12u32, 1i32)?;
            vm.deduct_1(host)?;
            s_i32_5 = dispatch.call_p_unit_ret_i32(vm, c_map, 9usize, host)?;
            s_i32_0 = l498;
            s_i32_1 = 0i32;
            s_i32_3 = l499;
            s_i32_4 = l500;
            'blk_98: {
                if ops::i32_eqz(l491) != 0 {
                    return Err(WasmTrap::Unreachable);
                }
            }
            l501 = l490;
            s_i32_6 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 20i32, host)?;
            l502 = s_i32_6;
            ops::i32_store(vm, 0, l502, 0u32, ops::i32_add(l502, 16i32))?;
            ops::i32_store(vm, 0, l502, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l502, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l502, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l502, 16u32, l501)?;
            s_i32_6 = l502;
            'blk_99: {
                if ops::i32_eqz(l493) != 0 {
                    return Err(WasmTrap::Unreachable);
                }
            }
            l503 = l492;
            s_i32_7 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 20i32, host)?;
            l504 = s_i32_7;
            ops::i32_store(vm, 0, l504, 0u32, ops::i32_add(l504, 16i32))?;
            ops::i32_store(vm, 0, l504, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l504, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l504, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l504, 16u32, l503)?;
            s_i32_8 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l505 = s_i32_8;
            ops::i32_store(vm, 0, l505, 0u32, ops::i32_add(l505, 16i32))?;
            ops::i32_store(vm, 0, l505, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l505, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l505, 12u32, 1i32)?;
            s_i32_9 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l506 = s_i32_9;
            ops::i32_store(vm, 0, l506, 0u32, ops::i32_add(l506, 16i32))?;
            ops::i32_store(vm, 0, l506, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l506, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l506, 12u32, 1i32)?;
            s_i32_10 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l507 = s_i32_10;
            ops::i32_store(vm, 0, l507, 0u32, ops::i32_add(l507, 16i32))?;
            ops::i32_store(vm, 0, l507, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l507, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l507, 12u32, 1i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 10usize, s_i32_0, s_i32_1, s_i32_2, s_i32_3, s_i32_4, s_i32_5, s_i32_6, l504, l505, l506, l507, host)?;
            l508 = s_i32_0;
            l509 = l489;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l510 = s_i32_0;
            ops::i32_store(vm, 0, l510, 0u32, l508)?;
            ops::i64_store(vm, 0, l510, 8u32, l509)?;
            l511 = l510;
            return Ok(l511);
        } else {
        }
    }
    'blk_100: {
        if ops::i32_eq(l4, 2552i32) != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = ops::i32_eq(l4, 2459i32);
        }
    }
    'blk_101: {
        if s_i32_0 != 0 {
            vm.enter_call()?;
            let __call_res = Self::f_ae92d5ac78e1(vm, dispatch, g_map, c_map, l0, l5, host);
            vm.exit_call();
            s_i32_0 = __call_res?;
            l512 = s_i32_0;
            'blk_102: {
                if ops::i32_eq(l4, 2552i32) != 0 {
                    s_i32_0 = 38i32;
                } else {
                    s_i32_0 = 40i32;
                }
            }
            l513 = s_i32_0;
            s_i32_2 = ops::i32_load(vm, 0, l512, 0u32)?;
            l514 = s_i32_2;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 20i32, host)?;
            l515 = s_i32_2;
            ops::i32_store(vm, 0, l515, 0u32, ops::i32_add(l515, 16i32))?;
            ops::i32_store(vm, 0, l515, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l515, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l515, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l515, 16u32, l514)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 6usize, l513, 0i32, l515, host)?;
            l516 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l512, 8u32)?;
            l517 = s_i64_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l518 = s_i32_0;
            ops::i32_store(vm, 0, l518, 0u32, l516)?;
            ops::i64_store(vm, 0, l518, 8u32, l517)?;
            l519 = l518;
            return Ok(l519);
        } else {
        }
    }
    'blk_103: {
        if ops::i32_eq(l4, 2456i32) != 0 {
            vm.enter_call()?;
            let __call_res = Self::f_ae92d5ac78e1(vm, dispatch, g_map, c_map, l0, l5, host);
            vm.exit_call();
            s_i32_0 = __call_res?;
            l520 = s_i32_0;
            s_i64_0 = ops::i64_load(vm, 0, l520, 8u32)?;
            l521 = s_i64_0;
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 16usize, 4i64, host)?;
            l522 = s_i32_0;
            l523 = 0i32;
            'blk_104: {
                'blk_105: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_eqz(ops::i32_eqz(l523)) != 0 {
                        break 'blk_104;
                    }
                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, l521, host)?;
                    l521 = s_i64_0;
                    s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
                    'blk_106: {
                        if ops::i64_ge_u(l521, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                            return Err(WasmTrap::Unreachable);
                        } else {
                        }
                    }
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l521, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                    'blk_107: {
                        if ops::i32_ne(s_i32_0, 2458i32) != 0 {
                            l523 = 1i32;
                        } else {
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l521, 1i64, host)?;
                            l521 = s_i64_0;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 13usize, l0, l521, host)?;
                            l524 = s_i32_0;
                            s_i64_1 = ops::i64_load(vm, 0, l524, 8u32)?;
                            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, s_i64_1, host)?;
                            l521 = s_i64_0;
                            l525 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 34usize, 0i32, host)?;
                            l526 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                            l528 = s_i32_0;
                            ops::i32_store(vm, 0, l528, 0u32, ops::i32_add(l528, 16i32))?;
                            ops::i32_store(vm, 0, l528, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l528, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l528, 12u32, 1i32)?;
                            l527 = l528;
                            s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
                            'blk_108: {
                                if ops::i64_lt_u(l521, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l521, host)?;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                                    s_i32_0 = ops::i32_eq(s_i32_0, 316i32);
                                } else {
                                    s_i32_0 = 0i32;
                                }
                            }
                            'blk_109: {
                                if s_i32_0 != 0 {
                                    s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l521, 1i64, host)?;
                                    s_i64_0 = dispatch.call_p_i32_i64_i32_ret_i64(vm, c_map, 22usize, l0, s_i64_1, 316i32, host)?;
                                    l521 = s_i64_0;
                                } else {
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 15usize, l0, l521, host)?;
                                    l529 = s_i32_0;
                                    s_i64_1 = ops::i64_load(vm, 0, l529, 8u32)?;
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 13usize, l0, s_i64_1, host)?;
                                    l530 = s_i32_0;
                                    l525 = 1i32;
                                    s_i32_0 = ops::i32_load(vm, 0, l529, 0u32)?;
                                    l526 = s_i32_0;
                                    s_i32_0 = ops::i32_load(vm, 0, l530, 0u32)?;
                                    l527 = s_i32_0;
                                    s_i64_0 = ops::i64_load(vm, 0, l530, 8u32)?;
                                    l521 = s_i64_0;
                                }
                            }
                            vm.enter_call()?;
                            let __call_res = Self::f_ae92d5ac78e1(vm, dispatch, g_map, c_map, l0, l521, host);
                            vm.exit_call();
                            s_i32_0 = __call_res?;
                            l531 = s_i32_0;
                            s_i32_1 = ops::i32_load(vm, 0, l524, 0u32)?;
                            l532 = s_i32_1;
                            l533 = l525;
                            l534 = l526;
                            l535 = l527;
                            s_i32_1 = ops::i32_load(vm, 0, l531, 0u32)?;
                            l536 = s_i32_1;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 20i32, host)?;
                            l537 = s_i32_1;
                            ops::i32_store(vm, 0, l537, 0u32, l532)?;
                            ops::i32_store8(vm, 0, l537, 4u32, l533)?;
                            ops::i32_store(vm, 0, l537, 8u32, l534)?;
                            ops::i32_store(vm, 0, l537, 12u32, l535)?;
                            ops::i32_store(vm, 0, l537, 16u32, l536)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 17usize, l522, l537, host)?;
                            s_i64_0 = ops::i64_load(vm, 0, l531, 8u32)?;
                            l521 = s_i64_0;
                        }
                    }
                    continue 'blk_105;
                    break 'blk_105;
                }
            }
            vm.deduct_1(host)?;
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, l521, host)?;
            l521 = s_i64_0;
            l538 = 0i32;
            s_i32_0 = ops::i32_load(vm, 0, l520, 0u32)?;
            l540 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 20i32, host)?;
            l541 = s_i32_0;
            ops::i32_store(vm, 0, l541, 0u32, ops::i32_add(l541, 16i32))?;
            ops::i32_store(vm, 0, l541, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l541, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l541, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l541, 16u32, l540)?;
            l539 = l541;
            s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
            'blk_110: {
                if ops::i64_lt_u(l521, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l521, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                    s_i32_0 = ops::i32_eq(s_i32_0, 316i32);
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_111: {
                if s_i32_0 != 0 {
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l521, 1i64, host)?;
                    l521 = s_i64_0;
                } else {
                    vm.enter_call()?;
                    let __call_res = Self::f_ae92d5ac78e1(vm, dispatch, g_map, c_map, l0, l521, host);
                    vm.exit_call();
                    s_i32_0 = __call_res?;
                    l542 = s_i32_0;
                    l538 = 1i32;
                    s_i32_0 = ops::i32_load(vm, 0, l520, 0u32)?;
                    l543 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l542, 0u32)?;
                    l544 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 24i32, host)?;
                    l545 = s_i32_0;
                    ops::i32_store(vm, 0, l545, 0u32, ops::i32_add(l545, 16i32))?;
                    ops::i32_store(vm, 0, l545, 4u32, 2i32)?;
                    ops::i32_store(vm, 0, l545, 8u32, 2i32)?;
                    ops::i32_store(vm, 0, l545, 12u32, 1i32)?;
                    ops::i32_store(vm, 0, l545, 16u32, l543)?;
                    ops::i32_store(vm, 0, l545, 20u32, l544)?;
                    l539 = l545;
                    s_i64_0 = ops::i64_load(vm, 0, l542, 8u32)?;
                    l521 = s_i64_0;
                }
            }
            s_i64_0 = dispatch.call_p_i32_i64_i32_ret_i64(vm, c_map, 22usize, l0, l521, 2457i32, host)?;
            l521 = s_i64_0;
            s_i32_2 = dispatch.call_p_unit_ret_i32(vm, c_map, 8usize, host)?;
            s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l546 = s_i32_3;
            ops::i32_store(vm, 0, l546, 0u32, ops::i32_add(l546, 16i32))?;
            ops::i32_store(vm, 0, l546, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l546, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l546, 12u32, 1i32)?;
            s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l547 = s_i32_4;
            ops::i32_store(vm, 0, l547, 0u32, ops::i32_add(l547, 16i32))?;
            ops::i32_store(vm, 0, l547, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l547, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l547, 12u32, 1i32)?;
            s_i32_5 = dispatch.call_p_unit_ret_i32(vm, c_map, 9usize, host)?;
            s_i32_6 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l548 = s_i32_6;
            ops::i32_store(vm, 0, l548, 0u32, ops::i32_add(l548, 16i32))?;
            ops::i32_store(vm, 0, l548, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l548, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l548, 12u32, 1i32)?;
            s_i32_8 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l549 = s_i32_8;
            ops::i32_store(vm, 0, l549, 0u32, ops::i32_add(l549, 16i32))?;
            ops::i32_store(vm, 0, l549, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l549, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l549, 12u32, 1i32)?;
            s_i32_9 = dispatch.call_p_i32_ret_i32(vm, c_map, 18usize, l522, host)?;
            s_i32_10 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l550 = s_i32_10;
            ops::i32_store(vm, 0, l550, 0u32, ops::i32_add(l550, 16i32))?;
            ops::i32_store(vm, 0, l550, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l550, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l550, 12u32, 1i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 10usize, 39i32, l538, s_i32_2, l546, l547, s_i32_5, l548, l539, l549, s_i32_9, l550, host)?;
            l551 = s_i32_0;
            l552 = l521;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
            l553 = s_i32_0;
            ops::i32_store(vm, 0, l553, 0u32, l551)?;
            ops::i64_store(vm, 0, l553, 8u32, l552)?;
            l554 = l553;
            return Ok(l554);
        } else {
        }
    }
    return Err(WasmTrap::Unreachable);
    }

    #[inline(never)]
    pub fn f_b14e405c1700(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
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
    let mut l52: i64 = 0i64;
    let mut l53: i32 = 0i32;
    let mut l54: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = dispatch.call_p_i32_i64_i32_ret_i64(vm, c_map, 1usize, l0, l1, 2203i32, host)?;
    l2 = s_i64_0;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l2, host)?;
    l3 = s_i32_0;
    s_i64_1 = ops::i64_load(vm, 0, l3, 8u32)?;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, s_i64_1, host)?;
    l4 = s_i32_0;
    s_i64_1 = ops::i64_load(vm, 0, l4, 8u32)?;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l0, s_i64_1, host)?;
    l5 = s_i32_0;
    s_i64_1 = ops::i64_load(vm, 0, l5, 8u32)?;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l0, s_i64_1, host)?;
    l6 = s_i32_0;
    s_i64_0 = ops::i64_load(vm, 0, l6, 8u32)?;
    l2 = s_i64_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 6usize, 4i64, host)?;
    l7 = s_i32_0;
    l8 = 0i32;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i32_eqz(l8)) != 0 {
                break 'blk_1;
            }
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 7usize, l0, l2, host)?;
            l2 = s_i64_0;
            s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
            'blk_3: {
                if ops::i64_lt_u(l2, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 8usize, l0, l2, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_0, host)?;
                    s_i32_0 = ops::i32_eq(s_i32_0, 2205i32);
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_4: {
                if s_i32_0 != 0 {
                    s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 10usize, l2, 1i64, host)?;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l0, s_i64_1, host)?;
                    l9 = s_i32_0;
                    s_i64_1 = ops::i64_load(vm, 0, l9, 8u32)?;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l0, s_i64_1, host)?;
                    l10 = s_i32_0;
                    s_i32_1 = ops::i32_load(vm, 0, l9, 0u32)?;
                    l11 = s_i32_1;
                    s_i32_1 = ops::i32_load(vm, 0, l10, 0u32)?;
                    l12 = s_i32_1;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, 8i32, host)?;
                    l13 = s_i32_1;
                    ops::i32_store(vm, 0, l13, 0u32, l11)?;
                    ops::i32_store(vm, 0, l13, 4u32, l12)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 12usize, l7, l13, host)?;
                    s_i64_0 = ops::i64_load(vm, 0, l10, 8u32)?;
                    l2 = s_i64_0;
                } else {
                    l8 = 1i32;
                }
            }
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l4, 0u32)?;
    l14 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l14, 0u32)?;
    'blk_5: {
        if s_i32_0 != 0 {
            l15 = 1i32;
            s_i32_0 = ops::i32_load(vm, 0, l14, 4u32)?;
            l16 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, 16i32, host)?;
            l17 = s_i32_0;
            ops::i32_store(vm, 0, l17, 0u32, ops::i32_add(l17, 16i32))?;
            ops::i32_store(vm, 0, l17, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l17, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l17, 12u32, 1i32)?;
            l18 = l17;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, 12i32, host)?;
            l19 = s_i32_0;
            ops::i32_store8(vm, 0, l19, 0u32, l15)?;
            ops::i32_store(vm, 0, l19, 4u32, l16)?;
            ops::i32_store(vm, 0, l19, 8u32, l18)?;
            s_i32_0 = l19;
        } else {
            l20 = 0i32;
            s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 13usize, host)?;
            l21 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l6, 0u32)?;
            l22 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, 12i32, host)?;
            l23 = s_i32_0;
            ops::i32_store8(vm, 0, l23, 0u32, l20)?;
            ops::i32_store(vm, 0, l23, 4u32, l21)?;
            ops::i32_store(vm, 0, l23, 8u32, l22)?;
            s_i32_0 = l23;
        }
    }
    l24 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 6usize, 4i64, host)?;
    l25 = s_i32_0;
    l26 = 0i32;
    'blk_6: {
        'blk_7: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i32_eqz(l26)) != 0 {
                break 'blk_6;
            }
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 7usize, l0, l2, host)?;
            l2 = s_i64_0;
            s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
            'blk_8: {
                if ops::i64_lt_u(l2, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 8usize, l0, l2, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_0, host)?;
                    s_i32_0 = ops::i32_eq(s_i32_0, 2206i32);
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_9: {
                if s_i32_0 != 0 {
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 10usize, l2, 1i64, host)?;
                    l2 = s_i64_0;
                    l27 = 0i32;
                    'blk_10: {
                        'blk_11: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_eqz(ops::i32_eqz(l27)) != 0 {
                                break 'blk_10;
                            }
                            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 7usize, l0, l2, host)?;
                            l2 = s_i64_0;
                            s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
                            'blk_12: {
                                if ops::i64_ge_u(l2, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                    return Err(WasmTrap::Unreachable);
                                } else {
                                }
                            }
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 8usize, l0, l2, host)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_0, host)?;
                            l28 = s_i32_0;
                            'blk_13: {
                                if ops::i32_eq(l28, 2207i32) != 0 {
                                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 10usize, l2, 1i64, host)?;
                                    l2 = s_i64_0;
                                    l27 = 1i32;
                                } else {
                                    'blk_14: {
                                        if ops::i32_ne(l28, 2208i32) != 0 {
                                            return Err(WasmTrap::Unreachable);
                                        } else {
                                        }
                                    }
                                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 10usize, l2, 1i64, host)?;
                                    l2 = s_i64_0;
                                    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 6usize, 4i64, host)?;
                                    l29 = s_i32_0;
                                    l30 = 0i32;
                                    'blk_15: {
                                        'blk_16: loop {
                                            vm.deduct_1(host)?;
                                            if ops::i32_eqz(ops::i32_eqz(l30)) != 0 {
                                                break 'blk_15;
                                            }
                                            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 7usize, l0, l2, host)?;
                                            l2 = s_i64_0;
                                            s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
                                            'blk_17: {
                                                if ops::i64_ge_u(l2, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                    return Err(WasmTrap::Unreachable);
                                                } else {
                                                }
                                            }
                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 8usize, l0, l2, host)?;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_0, host)?;
                                            'blk_18: {
                                                if ops::i32_eq(s_i32_0, 2209i32) != 0 {
                                                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 10usize, l2, 1i64, host)?;
                                                    l2 = s_i64_0;
                                                    l30 = 1i32;
                                                } else {
                                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 14usize, l0, l2, host)?;
                                                    l31 = s_i32_0;
                                                    s_i32_1 = ops::i32_load(vm, 0, l31, 0u32)?;
                                                    s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 15usize, s_i32_1, l24, host)?;
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 12usize, l29, s_i32_1, host)?;
                                                    s_i64_0 = ops::i64_load(vm, 0, l31, 8u32)?;
                                                    l2 = s_i64_0;
                                                }
                                            }
                                            continue 'blk_16;
                                            break 'blk_16;
                                        }
                                    }
                                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 7usize, l0, l2, host)?;
                                    l2 = s_i64_0;
                                    s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
                                    'blk_19: {
                                        if ops::i64_ge_u(l2, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                            return Err(WasmTrap::Unreachable);
                                        } else {
                                        }
                                    }
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 8usize, l0, l2, host)?;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_0, host)?;
                                    l32 = s_i32_0;
                                    'blk_20: {
                                        if ops::i32_eq(l32, 316i32) != 0 {
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 16usize, l29, host)?;
                                            l33 = s_i32_1;
                                            l34 = 0i32;
                                            s_i32_1 = dispatch.call_p_unit_ret_i32(vm, c_map, 17usize, host)?;
                                            l35 = s_i32_1;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, 12i32, host)?;
                                            l36 = s_i32_1;
                                            ops::i32_store(vm, 0, l36, 0u32, l33)?;
                                            ops::i32_store8(vm, 0, l36, 4u32, l34)?;
                                            ops::i32_store(vm, 0, l36, 8u32, l35)?;
                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 12usize, l25, l36, host)?;
                                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 10usize, l2, 1i64, host)?;
                                            l2 = s_i64_0;
                                        } else {
                                            'blk_21: {
                                                if ops::i32_eq(l32, 2454i32) != 0 {
                                                    return Err(WasmTrap::Unreachable);
                                                } else {
                                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 14usize, l0, l2, host)?;
                                                    l37 = s_i32_0;
                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 16usize, l29, host)?;
                                                    l38 = s_i32_1;
                                                    l39 = 2i32;
                                                    s_i32_1 = ops::i32_load(vm, 0, l37, 0u32)?;
                                                    s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 15usize, s_i32_1, l24, host)?;
                                                    l40 = s_i32_1;
                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, 12i32, host)?;
                                                    l41 = s_i32_1;
                                                    ops::i32_store(vm, 0, l41, 0u32, l38)?;
                                                    ops::i32_store8(vm, 0, l41, 4u32, l39)?;
                                                    ops::i32_store(vm, 0, l41, 8u32, l40)?;
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 12usize, l25, l41, host)?;
                                                    s_i64_0 = ops::i64_load(vm, 0, l37, 8u32)?;
                                                    l2 = s_i64_0;
                                                }
                                            }
                                        }
                                    }
                                    s_i64_0 = dispatch.call_p_i32_i64_i32_ret_i64(vm, c_map, 1usize, l0, l2, 2210i32, host)?;
                                    l2 = s_i64_0;
                                }
                            }
                            continue 'blk_11;
                            break 'blk_11;
                        }
                    }
                } else {
                    l26 = 1i32;
                }
            }
            continue 'blk_7;
            break 'blk_7;
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 14usize, l0, l2, host)?;
    l42 = s_i32_0;
    s_i64_1 = ops::i64_load(vm, 0, l42, 8u32)?;
    s_i64_0 = dispatch.call_p_i32_i64_i32_ret_i64(vm, c_map, 1usize, l0, s_i64_1, 2204i32, host)?;
    l2 = s_i64_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l3, 0u32)?;
    l43 = s_i32_0;
    l44 = l14;
    s_i32_0 = ops::i32_load(vm, 0, l5, 0u32)?;
    l45 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l6, 0u32)?;
    l46 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 16usize, l7, host)?;
    l47 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 16usize, l25, host)?;
    l48 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l42, 0u32)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 15usize, s_i32_0, l24, host)?;
    l49 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, 28i32, host)?;
    l50 = s_i32_0;
    ops::i32_store8(vm, 0, l50, 0u32, l43)?;
    ops::i32_store(vm, 0, l50, 4u32, l44)?;
    ops::i32_store(vm, 0, l50, 8u32, l45)?;
    ops::i32_store(vm, 0, l50, 12u32, l46)?;
    ops::i32_store(vm, 0, l50, 16u32, l47)?;
    ops::i32_store(vm, 0, l50, 20u32, l48)?;
    ops::i32_store(vm, 0, l50, 24u32, l49)?;
    l51 = l50;
    l52 = l2;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, 16i32, host)?;
    l53 = s_i32_0;
    ops::i32_store(vm, 0, l53, 0u32, l51)?;
    ops::i64_store(vm, 0, l53, 8u32, l52)?;
    l54 = l53;
    return Ok(l54);
    }

    #[inline(never)]
    pub fn f_92993bc7b2bc_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i64, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i64_2: i64 = 0i64;
    'self_tail: loop {
        vm.deduct_1(host)?;
        let mut l2: i64 = 0i64;
        let mut l3: i32 = 0i32;
        let mut l4: i64 = 0i64;
        let mut l5: i64 = 0i64;
        let mut l6: i32 = 0i32;
        let mut l7: i64 = 0i64;
        let mut l8: i32 = 0i32;
        let mut l9: i64 = 0i64;
        let mut l10: i32 = 0i32;
        let mut l11: i64 = 0i64;
        let mut l12: i64 = 0i64;
        let mut l13: i64 = 0i64;
        let mut l14: i32 = 0i32;
        let mut l15: i64 = 0i64;
        let mut l16: i64 = 0i64;
        let mut l17: i64 = 0i64;
        let mut l18: i64 = 0i64;
        let mut l19: i32 = 0i32;
        let mut l20: i64 = 0i64;
        let mut l21: i64 = 0i64;
        let mut l22: i64 = 0i64;
        let mut l23: i64 = 0i64;
        let mut l24: i32 = 0i32;
        let mut l25: i64 = 0i64;
        let mut l26: i64 = 0i64;
        let mut l27: i32 = 0i32;
        let mut l28: i32 = 0i32;
        let mut l29: i64 = 0i64;
        let mut l30: i32 = 0i32;
        let mut l31: i32 = 0i32;
        let mut l32: i64 = 0i64;
        let mut l33: i32 = 0i32;
        let mut l34: i32 = 0i32;
        let mut l35: i64 = 0i64;
        let mut l36: i64 = 0i64;
        let mut l37: i32 = 0i32;
        let mut l38: i32 = 0i32;
        let mut l39: i32 = 0i32;
        let mut l40: i64 = 0i64;
        let mut l41: i32 = 0i32;
        let mut l42: i32 = 0i32;
        let mut l43: i64 = 0i64;
        let mut l44: i64 = 0i64;
        let mut l45: i32 = 0i32;
        let mut l46: i64 = 0i64;
        let mut l47: i64 = 0i64;
        let mut l48: i64 = 0i64;
        let mut l49: i64 = 0i64;
        let mut l50: i64 = 0i64;
        let mut l51: i32 = 0i32;
        let mut l52: i32 = 0i32;
        let mut l53: i64 = 0i64;
        let mut l54: i64 = 0i64;
        let mut l55: i64 = 0i64;
        let mut l56: i32 = 0i32;
        let mut l57: i64 = 0i64;
        dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
        s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, l1, host)?;
        l2 = s_i64_0;
        s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
        'blk_1: {
            if ops::i64_ge_u(l2, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                return Err(WasmTrap::Unreachable);
            } else {
            }
        }
        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l2, host)?;
        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
        l3 = s_i32_0;
        s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l2, 1i64, host)?;
        l4 = s_i64_0;
        'blk_2: {
            if ops::i32_eq(l3, 517i32) != 0 {
                s_i32_0 = 1i32;
            } else {
                'blk_3: {
                    if ops::i32_eq(l3, 518i32) != 0 {
                        s_i32_0 = 1i32;
                    } else {
                        'blk_4: {
                            if ops::i32_eq(l3, 2451i32) != 0 {
                                s_i32_0 = 1i32;
                            } else {
                                'blk_5: {
                                    if ops::i32_eq(l3, 2452i32) != 0 {
                                        s_i32_0 = 1i32;
                                    } else {
                                        'blk_6: {
                                            if ops::i32_eq(l3, 2454i32) != 0 {
                                                s_i32_0 = 1i32;
                                            } else {
                                                s_i32_0 = ops::i32_eq(l3, 2455i32);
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
                l5 = l4;
                return Ok(ctb_wasm_substitutes_dispatch::TailStep_i64::Done(l5));
            } else {
            }
        }
        'blk_8: {
            if ops::i32_eq(l3, 6i32) != 0 {
                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l0, l2, host)?;
                l6 = s_i32_0;
                s_i32_0 = ops::i32_load8_u(vm, 0, l6, 0u32)?;
                'blk_9: {
                    if ops::i32_eqz(s_i32_0) != 0 {
                        return Err(WasmTrap::Unreachable);
                    } else {
                    }
                }
                s_i64_0 = ops::i64_load(vm, 0, l6, 16u32)?;
                l7 = s_i64_0;
                return Ok(ctb_wasm_substitutes_dispatch::TailStep_i64::Done(l7));
            } else {
            }
        }
        'blk_10: {
            if ops::i32_eq(l3, 203i32) != 0 {
                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l0, l2, host)?;
                l8 = s_i32_0;
                s_i32_0 = ops::i32_load8_u(vm, 0, l8, 0u32)?;
                'blk_11: {
                    if ops::i32_eqz(s_i32_0) != 0 {
                        return Err(WasmTrap::Unreachable);
                    } else {
                    }
                }
                s_i64_0 = ops::i64_load(vm, 0, l8, 8u32)?;
                l9 = s_i64_0;
                return Ok(ctb_wasm_substitutes_dispatch::TailStep_i64::Done(l9));
            } else {
            }
        }
        'blk_12: {
            if ops::i32_eq(l3, 2578i32) != 0 {
                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l0, l4, host)?;
                l10 = s_i32_0;
                s_i64_0 = ops::i64_load(vm, 0, l10, 8u32)?;
                l11 = s_i64_0;
                'blk_13: {
                    'blk_14: loop {
                        vm.deduct_1(host)?;
                        if ops::i32_eqz(1i32) != 0 {
                            break 'blk_13;
                        }
                        s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, l11, host)?;
                        l11 = s_i64_0;
                        s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
                        'blk_15: {
                            if ops::i64_ge_u(l11, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                return Err(WasmTrap::Unreachable);
                            } else {
                            }
                        }
                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l11, host)?;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                        'blk_16: {
                            if ops::i32_eq(s_i32_0, 2579i32) != 0 {
                                s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l11, 1i64, host)?;
                                l12 = s_i64_0;
                                return Ok(ctb_wasm_substitutes_dispatch::TailStep_i64::Done(l12));
                            } else {
                                vm.enter_call()?;
                                let __call_res = Self::f_92993bc7b2bc(vm, dispatch, g_map, c_map, l0, l11, host);
                                vm.exit_call();
                                s_i64_0 = __call_res?;
                                l11 = s_i64_0;
                            }
                        }
                        continue 'blk_14;
                        break 'blk_14;
                    }
                }
                l13 = l11;
                return Ok(ctb_wasm_substitutes_dispatch::TailStep_i64::Done(l13));
            } else {
            }
        }
        'blk_17: {
            if ops::i32_eq(l3, 2215i32) != 0 {
                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 8usize, l0, l4, host)?;
                l14 = s_i32_0;
                s_i64_0 = ops::i64_load(vm, 0, l14, 0u32)?;
                l15 = s_i64_0;
                s_i64_0 = ops::i64_load(vm, 0, l14, 8u32)?;
                l16 = s_i64_0;
                l17 = 0i64;
                'blk_18: {
                    'blk_19: loop {
                        vm.deduct_1(host)?;
                        'blk_20: {
                            if ops::i64_lt_u(l17, l15) != 0 {
                                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l0, l16, host)?;
                            } else {
                                s_i32_0 = 0i32;
                            }
                        }
                        if ops::i32_eqz(s_i32_0) != 0 {
                            break 'blk_18;
                        }
                        s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 10usize, l0, l16, host)?;
                        l16 = s_i64_0;
                        s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l17, 1i64, host)?;
                        l17 = s_i64_0;
                        continue 'blk_19;
                        break 'blk_19;
                    }
                }
                l18 = 0i64;
                'blk_21: {
                    'blk_22: loop {
                        vm.deduct_1(host)?;
                        if ops::i32_eqz(ops::i64_lt_u(l18, l15)) != 0 {
                            break 'blk_21;
                        }
                        'blk_23: {
                            if ops::i64_gt_u(l18, 0i64) != 0 {
                                s_i64_0 = dispatch.call_p_i32_i64_i32_ret_i64(vm, c_map, 11usize, l0, l16, 312i32, host)?;
                                l16 = s_i64_0;
                            } else {
                            }
                        }
                        vm.enter_call()?;
                        let __call_res = Self::f_92993bc7b2bc(vm, dispatch, g_map, c_map, l0, l16, host);
                        vm.exit_call();
                        s_i64_0 = __call_res?;
                        l16 = s_i64_0;
                        s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l18, 1i64, host)?;
                        l18 = s_i64_0;
                        continue 'blk_22;
                        break 'blk_22;
                    }
                }
                let __t0 = l0;
                let __t1 = l16;
                let __t2 = 2216i32;
                return dispatch.tail_step_p_i32_i64_i32_ret_i64(c_map, 11usize, __t0, __t1, __t2);
            } else {
            }
        }
        'blk_24: {
            if ops::i32_eq(l3, 2219i32) != 0 {
                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 12usize, l0, l4, host)?;
                l19 = s_i32_0;
                s_i64_0 = ops::i64_load(vm, 0, l19, 8u32)?;
                l20 = s_i64_0;
                'blk_25: {
                    'blk_26: loop {
                        vm.deduct_1(host)?;
                        if ops::i32_eqz(1i32) != 0 {
                            break 'blk_25;
                        }
                        s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, l20, host)?;
                        l20 = s_i64_0;
                        s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
                        'blk_27: {
                            if ops::i64_ge_u(l20, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                return Err(WasmTrap::Unreachable);
                            } else {
                            }
                        }
                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l20, host)?;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                        'blk_28: {
                            if ops::i32_eq(s_i32_0, 2220i32) != 0 {
                                s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l20, 1i64, host)?;
                                l21 = s_i64_0;
                                return Ok(ctb_wasm_substitutes_dispatch::TailStep_i64::Done(l21));
                            } else {
                                vm.enter_call()?;
                                let __call_res = Self::f_92993bc7b2bc(vm, dispatch, g_map, c_map, l0, l20, host);
                                vm.exit_call();
                                s_i64_0 = __call_res?;
                                l20 = s_i64_0;
                            }
                        }
                        continue 'blk_26;
                        break 'blk_26;
                    }
                }
                l22 = l20;
                return Ok(ctb_wasm_substitutes_dispatch::TailStep_i64::Done(l22));
            } else {
            }
        }
        'blk_29: {
            if ops::i32_eq(l3, 2547i32) != 0 {
                vm.enter_call()?;
                let __call_res = Self::f_92993bc7b2bc(vm, dispatch, g_map, c_map, l0, l4, host);
                vm.exit_call();
                s_i64_0 = __call_res?;
                l23 = s_i64_0;
                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 8usize, l0, l23, host)?;
                l24 = s_i32_0;
                s_i64_0 = ops::i64_load(vm, 0, l24, 8u32)?;
                l25 = s_i64_0;
                return Ok(ctb_wasm_substitutes_dispatch::TailStep_i64::Done(l25));
            } else {
            }
        }
        'blk_30: {
            if ops::i32_eq(l3, 2548i32) != 0 {
                vm.enter_call()?;
                let __call_res = Self::f_92993bc7b2bc(vm, dispatch, g_map, c_map, l0, l4, host);
                vm.exit_call();
                s_i64_0 = __call_res?;
                l26 = s_i64_0;
                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 8usize, l0, l26, host)?;
                l27 = s_i32_0;
                s_i64_1 = ops::i64_load(vm, 0, l27, 8u32)?;
                let __t3 = l0;
                let __t4 = s_i64_1;
                l0 = __t3;
                l1 = __t4;
                continue 'self_tail;
            } else {
            }
        }
        'blk_31: {
            if ops::i32_eq(l3, 2580i32) != 0 {
                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l0, l4, host)?;
                l28 = s_i32_0;
                s_i64_1 = ops::i64_load(vm, 0, l28, 8u32)?;
                let __t5 = l0;
                let __t6 = s_i64_1;
                l0 = __t5;
                l1 = __t6;
                continue 'self_tail;
            } else {
            }
        }
        'blk_32: {
            if ops::i32_eq(l3, 2202i32) != 0 {
                s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, l4, host)?;
                l29 = s_i64_0;
                s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
                'blk_33: {
                    if ops::i64_lt_u(l29, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l29, host)?;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                        s_i32_0 = ops::i32_eq(s_i32_0, 316i32);
                    } else {
                        s_i32_0 = 0i32;
                    }
                }
                'blk_34: {
                    if s_i32_0 != 0 {
                        s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l29, 1i64, host)?;
                        l29 = s_i64_0;
                    } else {
                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l0, l29, host)?;
                        l30 = s_i32_0;
                        s_i64_0 = ops::i64_load(vm, 0, l30, 8u32)?;
                        l29 = s_i64_0;
                    }
                }
                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 12usize, l0, l29, host)?;
                l31 = s_i32_0;
                s_i64_0 = ops::i64_load(vm, 0, l31, 8u32)?;
                l32 = s_i64_0;
                return Ok(ctb_wasm_substitutes_dispatch::TailStep_i64::Done(l32));
            } else {
            }
        }
        'blk_35: {
            if ops::i32_eq(l3, 2198i32) != 0 {
                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l0, l4, host)?;
                l33 = s_i32_0;
                s_i64_1 = ops::i64_load(vm, 0, l33, 8u32)?;
                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 13usize, l0, s_i64_1, host)?;
                l34 = s_i32_0;
                s_i64_1 = ops::i64_load(vm, 0, l34, 8u32)?;
                s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, s_i64_1, host)?;
                l35 = s_i64_0;
                s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
                'blk_36: {
                    if ops::i64_lt_u(l35, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l35, host)?;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                        s_i32_0 = ops::i32_eq(s_i32_0, 316i32);
                    } else {
                        s_i32_0 = 0i32;
                    }
                }
                'blk_37: {
                    if s_i32_0 != 0 {
                        vm.deduct_1(host)?;
                        s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l35, 1i64, host)?;
                        l36 = s_i64_0;
                        return Ok(ctb_wasm_substitutes_dispatch::TailStep_i64::Done(l36));
                    } else {
                        vm.deduct_1(host)?;
                        let __t7 = l0;
                        let __t8 = l35;
                        l0 = __t7;
                        l1 = __t8;
                        continue 'self_tail;
                    }
                }
                return Err(WasmTrap::Unreachable);
            } else {
            }
        }
        'blk_38: {
            if ops::i32_eq(l3, 2199i32) != 0 {
                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 14usize, l0, l4, host)?;
                l37 = s_i32_0;
                s_i64_1 = ops::i64_load(vm, 0, l37, 8u32)?;
                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l0, s_i64_1, host)?;
                l38 = s_i32_0;
                s_i64_1 = ops::i64_load(vm, 0, l38, 8u32)?;
                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 13usize, l0, s_i64_1, host)?;
                l39 = s_i32_0;
                s_i64_1 = ops::i64_load(vm, 0, l39, 8u32)?;
                let __t9 = l0;
                let __t10 = s_i64_1;
                l0 = __t9;
                l1 = __t10;
                continue 'self_tail;
            } else {
            }
        }
        'blk_39: {
            if ops::i32_eq(l3, 2201i32) != 0 {
                s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, l4, host)?;
                vm.deduct_1(host)?;
                l40 = s_i64_0;
                s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
                'blk_40: {
                    if ops::i64_lt_u(l40, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l40, host)?;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                        s_i32_0 = ops::i32_eq(s_i32_0, 316i32);
                    } else {
                        s_i32_0 = 0i32;
                    }
                }
                'blk_41: {
                    if s_i32_0 != 0 {
                        s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l40, 1i64, host)?;
                        l40 = s_i64_0;
                    } else {
                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l0, l40, host)?;
                        l41 = s_i32_0;
                        s_i64_0 = ops::i64_load(vm, 0, l41, 8u32)?;
                        l40 = s_i64_0;
                    }
                }
                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 13usize, l0, l40, host)?;
                l42 = s_i32_0;
                s_i64_1 = ops::i64_load(vm, 0, l42, 8u32)?;
                let __t11 = l0;
                let __t12 = s_i64_1;
                l0 = __t11;
                l1 = __t12;
                continue 'self_tail;
            } else {
            }
        }
        vm.deduct_1(host)?;
        'blk_42: {
            if ops::i32_eq(l3, 2203i32) != 0 {
                let __t13 = l0;
                let __t14 = l2;
                return dispatch.tail_step_p_i32_i64_ret_i64(c_map, 15usize, __t13, __t14);
            } else {
            }
        }
        'blk_43: {
            if ops::i32_eq(l3, 2240i32) != 0 {
                let __t15 = l0;
                let __t16 = l2;
                return dispatch.tail_step_p_i32_i64_ret_i64(c_map, 16usize, __t15, __t16);
            } else {
            }
        }
        'blk_44: {
            if ops::i32_eq(l3, 2211i32) != 0 {
                s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, l4, host)?;
                l43 = s_i64_0;
                l44 = l43;
                s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
                'blk_45: {
                    if ops::i64_lt_u(l43, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l43, host)?;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                        s_i32_0 = ops::i32_eq(s_i32_0, 2240i32);
                    } else {
                        s_i32_0 = 0i32;
                    }
                }
                'blk_46: {
                    if s_i32_0 != 0 {
                        s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 16usize, l0, l43, host)?;
                        l44 = s_i64_0;
                    } else {
                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 12usize, l0, l4, host)?;
                        l45 = s_i32_0;
                        s_i64_0 = ops::i64_load(vm, 0, l45, 8u32)?;
                        l44 = s_i64_0;
                    }
                }
                'blk_47: {
                    'blk_48: loop {
                        vm.deduct_1(host)?;
                        if ops::i32_eqz(1i32) != 0 {
                            break 'blk_47;
                        }
                        s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, l44, host)?;
                        l44 = s_i64_0;
                        s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
                        'blk_49: {
                            if ops::i64_ge_u(l44, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                return Err(WasmTrap::Unreachable);
                            } else {
                            }
                        }
                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l44, host)?;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                        'blk_50: {
                            if ops::i32_eq(s_i32_0, 2212i32) != 0 {
                                s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l44, 1i64, host)?;
                                l46 = s_i64_0;
                                return Ok(ctb_wasm_substitutes_dispatch::TailStep_i64::Done(l46));
                            } else {
                                vm.enter_call()?;
                                let __call_res = Self::f_92993bc7b2bc(vm, dispatch, g_map, c_map, l0, l44, host);
                                vm.exit_call();
                                s_i64_0 = __call_res?;
                                l44 = s_i64_0;
                            }
                        }
                        continue 'blk_48;
                        break 'blk_48;
                    }
                }
                l47 = l44;
                return Ok(ctb_wasm_substitutes_dispatch::TailStep_i64::Done(l47));
            } else {
            }
        }
        'blk_51: {
            if ops::i32_eq(l3, 2213i32) != 0 {
                l48 = l4;
                'blk_52: {
                    'blk_53: loop {
                        vm.deduct_1(host)?;
                        if ops::i32_eqz(1i32) != 0 {
                            break 'blk_52;
                        }
                        s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, l48, host)?;
                        l48 = s_i64_0;
                        s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
                        'blk_54: {
                            if ops::i64_ge_u(l48, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                return Err(WasmTrap::Unreachable);
                            } else {
                            }
                        }
                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l48, host)?;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                        'blk_55: {
                            if ops::i32_eq(s_i32_0, 2214i32) != 0 {
                                s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l48, 1i64, host)?;
                                l49 = s_i64_0;
                                return Ok(ctb_wasm_substitutes_dispatch::TailStep_i64::Done(l49));
                            } else {
                                vm.enter_call()?;
                                let __call_res = Self::f_92993bc7b2bc(vm, dispatch, g_map, c_map, l0, l48, host);
                                vm.exit_call();
                                s_i64_0 = __call_res?;
                                l48 = s_i64_0;
                            }
                        }
                        continue 'blk_53;
                        break 'blk_53;
                    }
                }
                l50 = l48;
                return Ok(ctb_wasm_substitutes_dispatch::TailStep_i64::Done(l50));
            } else {
            }
        }
        'blk_56: {
            if ops::i32_eq(l3, 2448i32) != 0 {
                vm.enter_call()?;
                let __call_res = Self::f_92993bc7b2bc(vm, dispatch, g_map, c_map, l0, l4, host);
                vm.exit_call();
                s_i64_2 = __call_res?;
                vm.enter_call()?;
                let __call_res = Self::f_92993bc7b2bc(vm, dispatch, g_map, c_map, l0, s_i64_2, host);
                vm.exit_call();
                s_i64_1 = __call_res?;
                let __t17 = l0;
                let __t18 = s_i64_1;
                l0 = __t17;
                l1 = __t18;
                continue 'self_tail;
            } else {
            }
        }
        'blk_57: {
            if ops::i32_eq(l3, 2449i32) != 0 {
                vm.enter_call()?;
                let __call_res = Self::f_92993bc7b2bc(vm, dispatch, g_map, c_map, l0, l4, host);
                vm.exit_call();
                s_i64_1 = __call_res?;
                let __t19 = l0;
                let __t20 = s_i64_1;
                l0 = __t19;
                l1 = __t20;
                continue 'self_tail;
            } else {
            }
        }
        'blk_58: {
            if ops::i32_eq(l3, 2450i32) != 0 {
                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l0, l4, host)?;
                l51 = s_i32_0;
                s_i64_1 = ops::i64_load(vm, 0, l51, 8u32)?;
                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 13usize, l0, s_i64_1, host)?;
                l52 = s_i32_0;
                s_i64_2 = ops::i64_load(vm, 0, l52, 8u32)?;
                vm.enter_call()?;
                let __call_res = Self::f_92993bc7b2bc(vm, dispatch, g_map, c_map, l0, s_i64_2, host);
                vm.exit_call();
                s_i64_1 = __call_res?;
                let __t21 = l0;
                let __t22 = s_i64_1;
                l0 = __t21;
                l1 = __t22;
                continue 'self_tail;
            } else {
            }
        }
        'blk_59: {
            if ops::i32_eq(l3, 2453i32) != 0 {
                s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, l4, host)?;
                l53 = s_i64_0;
                s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
                'blk_60: {
                    if ops::i64_lt_u(l53, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l53, host)?;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                        s_i32_0 = ops::i32_eq(s_i32_0, 316i32);
                    } else {
                        s_i32_0 = 0i32;
                    }
                }
                'blk_61: {
                    if s_i32_0 != 0 {
                        s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l53, 1i64, host)?;
                        l54 = s_i64_0;
                        return Ok(ctb_wasm_substitutes_dispatch::TailStep_i64::Done(l54));
                    } else {
                        let __t23 = l0;
                        let __t24 = l53;
                        l0 = __t23;
                        l1 = __t24;
                        continue 'self_tail;
                    }
                }
                return Err(WasmTrap::Unreachable);
            } else {
            }
        }
        'blk_62: {
            if ops::i32_eq(l3, 2541i32) != 0 {
                s_i32_0 = 1i32;
            } else {
                s_i32_0 = ops::i32_eq(l3, 2542i32);
            }
        }
        'blk_63: {
            if s_i32_0 != 0 {
                vm.enter_call()?;
                let __call_res = Self::f_92993bc7b2bc(vm, dispatch, g_map, c_map, l0, l4, host);
                vm.exit_call();
                s_i64_0 = __call_res?;
                l55 = s_i64_0;
                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l0, l55, host)?;
                l56 = s_i32_0;
                s_i64_0 = ops::i64_load(vm, 0, l56, 8u32)?;
                l57 = s_i64_0;
                return Ok(ctb_wasm_substitutes_dispatch::TailStep_i64::Done(l57));
            } else {
            }
        }
        'blk_64: {
            if ops::i32_eq(l3, 2517i32) != 0 {
                s_i32_0 = 1i32;
            } else {
                'blk_65: {
                    if ops::i32_eq(l3, 2524i32) != 0 {
                        s_i32_0 = 1i32;
                    } else {
                        'blk_66: {
                            if ops::i32_ge_u(l3, 2529i32) != 0 {
                                s_i32_0 = ops::i32_le_u(l3, 2532i32);
                            } else {
                                s_i32_0 = 0i32;
                            }
                        }
                        'blk_67: {
                            if s_i32_0 != 0 {
                                s_i32_0 = 1i32;
                            } else {
                                'blk_68: {
                                    if ops::i32_eq(l3, 2543i32) != 0 {
                                        s_i32_0 = 1i32;
                                    } else {
                                        s_i32_0 = ops::i32_eq(l3, 2585i32);
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
        'blk_69: {
            if s_i32_0 != 0 {
                let __t25 = l0;
                let __t26 = l4;
                l0 = __t25;
                l1 = __t26;
                continue 'self_tail;
            } else {
            }
        }
        'blk_70: {
            if ops::i32_ge_u(l3, 2512i32) != 0 {
                s_i32_0 = ops::i32_le_u(l3, 2516i32);
            } else {
                s_i32_0 = 0i32;
            }
        }
        'blk_71: {
            if s_i32_0 != 0 {
                s_i32_0 = 1i32;
            } else {
                'blk_72: {
                    if ops::i32_ge_u(l3, 2518i32) != 0 {
                        s_i32_0 = ops::i32_le_u(l3, 2523i32);
                    } else {
                        s_i32_0 = 0i32;
                    }
                }
                'blk_73: {
                    if s_i32_0 != 0 {
                        s_i32_0 = 1i32;
                    } else {
                        'blk_74: {
                            if ops::i32_ge_u(l3, 2525i32) != 0 {
                                s_i32_0 = ops::i32_le_u(l3, 2528i32);
                            } else {
                                s_i32_0 = 0i32;
                            }
                        }
                        'blk_75: {
                            if s_i32_0 != 0 {
                                s_i32_0 = 1i32;
                            } else {
                                'blk_76: {
                                    if ops::i32_ge_u(l3, 2533i32) != 0 {
                                        s_i32_0 = ops::i32_le_u(l3, 2540i32);
                                    } else {
                                        s_i32_0 = 0i32;
                                    }
                                }
                                'blk_77: {
                                    if s_i32_0 != 0 {
                                        s_i32_0 = 1i32;
                                    } else {
                                        'blk_78: {
                                            if ops::i32_eq(l3, 2544i32) != 0 {
                                                s_i32_0 = 1i32;
                                            } else {
                                                'blk_79: {
                                                    if ops::i32_eq(l3, 2546i32) != 0 {
                                                        s_i32_0 = 1i32;
                                                    } else {
                                                        'blk_80: {
                                                            if ops::i32_ge_u(l3, 2581i32) != 0 {
                                                                s_i32_0 = ops::i32_le_u(l3, 2583i32);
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
        'blk_81: {
            if s_i32_0 != 0 {
                vm.enter_call()?;
                let __call_res = Self::f_92993bc7b2bc(vm, dispatch, g_map, c_map, l0, l4, host);
                vm.exit_call();
                s_i64_1 = __call_res?;
                let __t27 = l0;
                let __t28 = s_i64_1;
                l0 = __t27;
                l1 = __t28;
                continue 'self_tail;
            } else {
            }
        }
        'blk_82: {
            if ops::i32_eq(l3, 2545i32) != 0 {
                s_i32_0 = 1i32;
            } else {
                s_i32_0 = ops::i32_eq(l3, 2584i32);
            }
        }
        'blk_83: {
            if s_i32_0 != 0 {
                vm.enter_call()?;
                let __call_res = Self::f_92993bc7b2bc(vm, dispatch, g_map, c_map, l0, l4, host);
                vm.exit_call();
                s_i64_2 = __call_res?;
                vm.enter_call()?;
                let __call_res = Self::f_92993bc7b2bc(vm, dispatch, g_map, c_map, l0, s_i64_2, host);
                vm.exit_call();
                s_i64_1 = __call_res?;
                let __t29 = l0;
                let __t30 = s_i64_1;
                l0 = __t29;
                l1 = __t30;
                continue 'self_tail;
            } else {
            }
        }
        return Err(WasmTrap::Unreachable);
        return Err(WasmTrap::Unreachable);
    }
    }

    #[inline(never)]
    pub fn f_92993bc7b2bc(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap> {
        let step = Self::f_92993bc7b2bc_step(vm, dispatch, g_map, c_map, p0, p1, host)?;
        dispatch.trampoline_i64(vm, step, host)
    }

    #[inline(never)]
    pub fn f_0c56c058efb8(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = 0i64;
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
    let mut l81: i32 = 0i32;
    let mut l82: i32 = 0i32;
    let mut l83: i32 = 0i32;
    let mut l84: i32 = 0i32;
    let mut l85: i32 = 0i32;
    let mut l86: i64 = 0i64;
    let mut l87: i32 = 0i32;
    let mut l88: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = dispatch.call_p_i32_i64_i32_ret_i64(vm, c_map, 1usize, l0, l1, 2192i32, host)?;
    l2 = s_i64_0;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l2, host)?;
    l3 = s_i32_0;
    s_i64_0 = ops::i64_load(vm, 0, l3, 16u32)?;
    l4 = s_i64_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, 4i64, host)?;
    l5 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, 4i64, host)?;
    l6 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, 8i64, host)?;
    l7 = s_i32_0;
    l8 = 0i32;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i32_eqz(l8)) != 0 {
                break 'blk_1;
            }
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 4usize, l0, l4, host)?;
            l4 = s_i64_0;
            s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
            'blk_3: {
                if ops::i64_ge_u(l4, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    return Err(WasmTrap::Unreachable);
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l0, l4, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, s_i32_0, host)?;
            l9 = s_i32_0;
            'blk_4: {
                if ops::i32_eq(l9, 2193i32) != 0 {
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 7usize, l4, 1i64, host)?;
                    l4 = s_i64_0;
                    l8 = 1i32;
                } else {
                    'blk_5: {
                        if ops::i32_eq(l9, 2217i32) != 0 {
                            s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 7usize, l4, 1i64, host)?;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 8usize, l0, s_i64_1, host)?;
                            l10 = s_i32_0;
                            s_i64_1 = ops::i64_load(vm, 0, l10, 8u32)?;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l0, s_i64_1, host)?;
                            l11 = s_i32_0;
                            s_i64_1 = ops::i64_load(vm, 0, l11, 8u32)?;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 10usize, l0, s_i64_1, host)?;
                            l12 = s_i32_0;
                            s_i64_0 = ops::i64_load(vm, 0, l12, 8u32)?;
                            l4 = s_i64_0;
                            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, 4i64, host)?;
                            l13 = s_i32_0;
                            l14 = 0i32;
                            'blk_6: {
                                'blk_7: loop {
                                    vm.deduct_1(host)?;
                                    if ops::i32_eqz(ops::i32_eqz(l14)) != 0 {
                                        break 'blk_6;
                                    }
                                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 4usize, l0, l4, host)?;
                                    l4 = s_i64_0;
                                    s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
                                    'blk_8: {
                                        if ops::i64_ge_u(l4, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                            return Err(WasmTrap::Unreachable);
                                        } else {
                                        }
                                    }
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l0, l4, host)?;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, s_i32_0, host)?;
                                    'blk_9: {
                                        if ops::i32_eq(s_i32_0, 2218i32) != 0 {
                                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 7usize, l4, 1i64, host)?;
                                            l4 = s_i64_0;
                                            l14 = 1i32;
                                        } else {
                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 11usize, l0, l4, host)?;
                                            l15 = s_i32_0;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, 16i32, host)?;
                                            l16 = s_i32_1;
                                            ops::i32_store(vm, 0, l16, 0u32, ops::i32_add(l16, 16i32))?;
                                            ops::i32_store(vm, 0, l16, 4u32, 0i32)?;
                                            ops::i32_store(vm, 0, l16, 8u32, 0i32)?;
                                            ops::i32_store(vm, 0, l16, 12u32, 1i32)?;
                                            l17 = l16;
                                            s_i32_1 = ops::i32_load(vm, 0, l15, 0u32)?;
                                            l18 = s_i32_1;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, 8i32, host)?;
                                            l19 = s_i32_1;
                                            ops::i32_store(vm, 0, l19, 0u32, l17)?;
                                            ops::i32_store(vm, 0, l19, 4u32, l18)?;
                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 13usize, l13, l19, host)?;
                                            s_i64_0 = ops::i64_load(vm, 0, l15, 8u32)?;
                                            l4 = s_i64_0;
                                        }
                                    }
                                    continue 'blk_7;
                                    break 'blk_7;
                                }
                            }
                            s_i32_1 = ops::i32_load8_u(vm, 0, l10, 0u32)?;
                            l20 = s_i32_1;
                            s_i32_1 = ops::i32_load(vm, 0, l11, 0u32)?;
                            l21 = s_i32_1;
                            s_i32_1 = ops::i32_load(vm, 0, l12, 0u32)?;
                            l22 = s_i32_1;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, l13, host)?;
                            l23 = s_i32_1;
                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, 16i32, host)?;
                            l24 = s_i32_1;
                            ops::i32_store8(vm, 0, l24, 0u32, l20)?;
                            ops::i32_store(vm, 0, l24, 4u32, l21)?;
                            ops::i32_store(vm, 0, l24, 8u32, l22)?;
                            ops::i32_store(vm, 0, l24, 12u32, l23)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 13usize, l5, l24, host)?;
                        } else {
                            'blk_10: {
                                if ops::i32_eq(l9, 2199i32) != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    s_i32_0 = ops::i32_eq(l9, 2200i32);
                                }
                            }
                            'blk_11: {
                                if s_i32_0 != 0 {
                                    l25 = ops::i32_eq(l9, 2200i32);
                                    s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 7usize, l4, 1i64, host)?;
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l0, s_i64_1, host)?;
                                    l26 = s_i32_0;
                                    s_i64_1 = ops::i64_load(vm, 0, l26, 8u32)?;
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 11usize, l0, s_i64_1, host)?;
                                    l27 = s_i32_0;
                                    s_i64_1 = ops::i64_load(vm, 0, l27, 8u32)?;
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 10usize, l0, s_i64_1, host)?;
                                    l28 = s_i32_0;
                                    s_i64_1 = ops::i64_load(vm, 0, l28, 8u32)?;
                                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 15usize, l0, s_i64_1, host)?;
                                    l4 = s_i64_0;
                                    l29 = l25;
                                    s_i32_1 = ops::i32_load(vm, 0, l26, 0u32)?;
                                    l30 = s_i32_1;
                                    s_i32_1 = ops::i32_load(vm, 0, l27, 0u32)?;
                                    l31 = s_i32_1;
                                    s_i32_1 = ops::i32_load(vm, 0, l28, 0u32)?;
                                    l32 = s_i32_1;
                                    s_i32_1 = dispatch.call_p_unit_ret_i32(vm, c_map, 16usize, host)?;
                                    l33 = s_i32_1;
                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, 20i32, host)?;
                                    l34 = s_i32_1;
                                    ops::i32_store8(vm, 0, l34, 0u32, l29)?;
                                    ops::i32_store(vm, 0, l34, 4u32, l30)?;
                                    ops::i32_store(vm, 0, l34, 8u32, l31)?;
                                    ops::i32_store(vm, 0, l34, 12u32, l32)?;
                                    ops::i32_store(vm, 0, l34, 16u32, l33)?;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 13usize, l6, l34, host)?;
                                } else {
                                    'blk_12: {
                                        if ops::i32_eq(l9, 2203i32) != 0 {
                                            s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 7usize, l4, 1i64, host)?;
                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 8usize, l0, s_i64_1, host)?;
                                            l35 = s_i32_0;
                                            s_i64_1 = ops::i64_load(vm, 0, l35, 8u32)?;
                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l0, s_i64_1, host)?;
                                            l36 = s_i32_0;
                                            s_i64_1 = ops::i64_load(vm, 0, l36, 8u32)?;
                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 11usize, l0, s_i64_1, host)?;
                                            l37 = s_i32_0;
                                            s_i64_1 = ops::i64_load(vm, 0, l37, 8u32)?;
                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 10usize, l0, s_i64_1, host)?;
                                            l38 = s_i32_0;
                                            s_i64_0 = ops::i64_load(vm, 0, l38, 8u32)?;
                                            l39 = s_i64_0;
                                            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, 4i64, host)?;
                                            l40 = s_i32_0;
                                            l41 = 0i32;
                                            'blk_13: {
                                                'blk_14: loop {
                                                    vm.deduct_1(host)?;
                                                    if ops::i32_eqz(ops::i32_eqz(l41)) != 0 {
                                                        break 'blk_13;
                                                    }
                                                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 4usize, l0, l39, host)?;
                                                    l39 = s_i64_0;
                                                    s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
                                                    'blk_15: {
                                                        if ops::i64_lt_u(l39, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l0, l39, host)?;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, s_i32_0, host)?;
                                                            s_i32_0 = ops::i32_eq(s_i32_0, 2205i32);
                                                        } else {
                                                            s_i32_0 = 0i32;
                                                        }
                                                    }
                                                    'blk_16: {
                                                        if s_i32_0 != 0 {
                                                            s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 7usize, l39, 1i64, host)?;
                                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 11usize, l0, s_i64_1, host)?;
                                                            l42 = s_i32_0;
                                                            s_i64_1 = ops::i64_load(vm, 0, l42, 8u32)?;
                                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 10usize, l0, s_i64_1, host)?;
                                                            l43 = s_i32_0;
                                                            s_i32_1 = ops::i32_load(vm, 0, l42, 0u32)?;
                                                            l44 = s_i32_1;
                                                            s_i32_1 = ops::i32_load(vm, 0, l43, 0u32)?;
                                                            l45 = s_i32_1;
                                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, 8i32, host)?;
                                                            l46 = s_i32_1;
                                                            ops::i32_store(vm, 0, l46, 0u32, l44)?;
                                                            ops::i32_store(vm, 0, l46, 4u32, l45)?;
                                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 13usize, l40, l46, host)?;
                                                            s_i64_0 = ops::i64_load(vm, 0, l43, 8u32)?;
                                                            l39 = s_i64_0;
                                                        } else {
                                                            l41 = 1i32;
                                                        }
                                                    }
                                                    continue 'blk_14;
                                                    break 'blk_14;
                                                }
                                            }
                                            s_i32_0 = ops::i32_load(vm, 0, l36, 0u32)?;
                                            l47 = s_i32_0;
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l47, 0u32)?;
                                            'blk_17: {
                                                if s_i32_0 != 0 {
                                                    l48 = 1i32;
                                                    s_i32_0 = ops::i32_load(vm, 0, l47, 4u32)?;
                                                    l49 = s_i32_0;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, 16i32, host)?;
                                                    l50 = s_i32_0;
                                                    ops::i32_store(vm, 0, l50, 0u32, ops::i32_add(l50, 16i32))?;
                                                    ops::i32_store(vm, 0, l50, 4u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l50, 8u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l50, 12u32, 1i32)?;
                                                    l51 = l50;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, 12i32, host)?;
                                                    l52 = s_i32_0;
                                                    ops::i32_store8(vm, 0, l52, 0u32, l48)?;
                                                    ops::i32_store(vm, 0, l52, 4u32, l49)?;
                                                    ops::i32_store(vm, 0, l52, 8u32, l51)?;
                                                    s_i32_0 = l52;
                                                } else {
                                                    l53 = 0i32;
                                                    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 17usize, host)?;
                                                    l54 = s_i32_0;
                                                    s_i32_0 = ops::i32_load(vm, 0, l38, 0u32)?;
                                                    l55 = s_i32_0;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, 12i32, host)?;
                                                    l56 = s_i32_0;
                                                    ops::i32_store8(vm, 0, l56, 0u32, l53)?;
                                                    ops::i32_store(vm, 0, l56, 4u32, l54)?;
                                                    ops::i32_store(vm, 0, l56, 8u32, l55)?;
                                                    s_i32_0 = l56;
                                                }
                                            }
                                            l57 = s_i32_0;
                                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 18usize, l0, l39, l57, host)?;
                                            l58 = s_i32_0;
                                            s_i64_0 = ops::i64_load(vm, 0, l58, 8u32)?;
                                            l4 = s_i64_0;
                                            s_i32_1 = ops::i32_load8_u(vm, 0, l35, 0u32)?;
                                            l59 = s_i32_1;
                                            l60 = l47;
                                            s_i32_1 = ops::i32_load(vm, 0, l37, 0u32)?;
                                            l61 = s_i32_1;
                                            s_i32_1 = ops::i32_load(vm, 0, l38, 0u32)?;
                                            l62 = s_i32_1;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, l40, host)?;
                                            l63 = s_i32_1;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, 16i32, host)?;
                                            l64 = s_i32_1;
                                            ops::i32_store(vm, 0, l64, 0u32, ops::i32_add(l64, 16i32))?;
                                            ops::i32_store(vm, 0, l64, 4u32, 0i32)?;
                                            ops::i32_store(vm, 0, l64, 8u32, 0i32)?;
                                            ops::i32_store(vm, 0, l64, 12u32, 1i32)?;
                                            l65 = l64;
                                            s_i32_1 = ops::i32_load(vm, 0, l58, 0u32)?;
                                            l66 = s_i32_1;
                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, 28i32, host)?;
                                            l67 = s_i32_1;
                                            ops::i32_store8(vm, 0, l67, 0u32, l59)?;
                                            ops::i32_store(vm, 0, l67, 4u32, l60)?;
                                            ops::i32_store(vm, 0, l67, 8u32, l61)?;
                                            ops::i32_store(vm, 0, l67, 12u32, l62)?;
                                            ops::i32_store(vm, 0, l67, 16u32, l63)?;
                                            ops::i32_store(vm, 0, l67, 20u32, l65)?;
                                            ops::i32_store(vm, 0, l67, 24u32, l66)?;
                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 13usize, l7, l67, host)?;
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
    l68 = 0i32;
    l69 = l1;
    l70 = l4;
    s_i32_0 = ops::i32_load8_u(vm, 0, l3, 0u32)?;
    l71 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l3, 4u32)?;
    l72 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l3, 8u32)?;
    l73 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l3, 12u32)?;
    l74 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, l5, host)?;
    l75 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, 16i32, host)?;
    l76 = s_i32_0;
    ops::i32_store(vm, 0, l76, 0u32, ops::i32_add(l76, 16i32))?;
    ops::i32_store(vm, 0, l76, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l76, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l76, 12u32, 1i32)?;
    l77 = l76;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, 16i32, host)?;
    l78 = s_i32_0;
    ops::i32_store(vm, 0, l78, 0u32, ops::i32_add(l78, 16i32))?;
    ops::i32_store(vm, 0, l78, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l78, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l78, 12u32, 1i32)?;
    l79 = l78;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, 16i32, host)?;
    l80 = s_i32_0;
    ops::i32_store(vm, 0, l80, 0u32, ops::i32_add(l80, 16i32))?;
    ops::i32_store(vm, 0, l80, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l80, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l80, 12u32, 1i32)?;
    l81 = l80;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, l6, host)?;
    l82 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, l7, host)?;
    l83 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, 64i32, host)?;
    l84 = s_i32_0;
    ops::i32_store8(vm, 0, l84, 0u32, l68)?;
    ops::i64_store(vm, 0, l84, 8u32, l69)?;
    ops::i64_store(vm, 0, l84, 16u32, l70)?;
    ops::i32_store8(vm, 0, l84, 24u32, l71)?;
    ops::i32_store(vm, 0, l84, 28u32, l72)?;
    ops::i32_store(vm, 0, l84, 32u32, l73)?;
    ops::i32_store(vm, 0, l84, 36u32, l74)?;
    ops::i32_store(vm, 0, l84, 40u32, l75)?;
    ops::i32_store(vm, 0, l84, 44u32, l77)?;
    ops::i32_store(vm, 0, l84, 48u32, l79)?;
    ops::i32_store(vm, 0, l84, 52u32, l81)?;
    ops::i32_store(vm, 0, l84, 56u32, l82)?;
    ops::i32_store(vm, 0, l84, 60u32, l83)?;
    l85 = l84;
    l86 = l4;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, 16i32, host)?;
    l87 = s_i32_0;
    ops::i32_store(vm, 0, l87, 0u32, l85)?;
    ops::i64_store(vm, 0, l87, 8u32, l86)?;
    l88 = l87;
    return Ok(l88);
    }

    #[inline(never)]
    pub fn f_75c632ca44b4(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = p2;
    let mut l3: i64 = 0i64;
    let mut l4: i64 = 0i64;
    let mut l5: i64 = 0i64;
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
    let mut l33: i64 = 0i64;
    let mut l34: i32 = 0i32;
    let mut l35: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    let mut s_i32_4: i32 = 0i32;
    let mut s_i32_5: i32 = 0i32;
    let mut s_i32_6: i32 = 0i32;
    let mut s_i32_7: i32 = 0i32;
    let mut s_i32_8: i32 = 0i32;
    let mut s_i32_9: i32 = 0i32;
    let mut s_i32_10: i32 = 0i32;
    let mut s_i32_11: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    l3 = l1;
    l4 = 1i64;
    l5 = 0i64;
    l6 = 0i32;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, 8i64, host)?;
    l7 = s_i32_0;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_gt_u(l4, 0i64)) != 0 {
                break 'blk_1;
            }
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 2usize, l0, l3, host)?;
            l3 = s_i64_0;
            s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
            'blk_3: {
                if ops::i64_ge_u(l3, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    return Err(WasmTrap::Unreachable);
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, l3, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
            l8 = s_i32_0;
            'blk_4: {
                if ops::i32_eq(l8, 255i32) != 0 {
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l3, 2i64, host)?;
                    l3 = s_i64_0;
                } else {
                    'blk_5: {
                        if ops::i32_eq(l8, 270i32) != 0 {
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l0, l3, host)?;
                            l9 = s_i32_0;
                            s_i64_0 = ops::i64_load(vm, 0, l9, 8u32)?;
                            l3 = s_i64_0;
                        } else {
                            'blk_6: {
                                if ops::i32_eq(l8, 260i32) != 0 {
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l0, l3, host)?;
                                    l10 = s_i32_0;
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l10, 0u32)?;
                                    'blk_7: {
                                        if ops::i32_eqz(s_i32_0) != 0 {
                                            return Err(WasmTrap::Unreachable);
                                        } else {
                                        }
                                    }
                                    s_i64_0 = ops::i64_load(vm, 0, l10, 16u32)?;
                                    l3 = s_i64_0;
                                } else {
                                    'blk_8: {
                                        if ops::i32_eq(l8, 203i32) != 0 {
                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 8usize, l0, l3, host)?;
                                            l11 = s_i32_0;
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l11, 0u32)?;
                                            'blk_9: {
                                                if ops::i32_eqz(s_i32_0) != 0 {
                                                    return Err(WasmTrap::Unreachable);
                                                } else {
                                                }
                                            }
                                            s_i64_0 = ops::i64_load(vm, 0, l11, 8u32)?;
                                            l3 = s_i64_0;
                                        } else {
                                            'blk_10: {
                                                if ops::i32_eq(l8, 6i32) != 0 {
                                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l0, l3, host)?;
                                                    l12 = s_i32_0;
                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l12, 0u32)?;
                                                    'blk_11: {
                                                        if ops::i32_eqz(s_i32_0) != 0 {
                                                            return Err(WasmTrap::Unreachable);
                                                        } else {
                                                        }
                                                    }
                                                    s_i64_0 = ops::i64_load(vm, 0, l12, 16u32)?;
                                                    l3 = s_i64_0;
                                                } else {
                                                    'blk_12: {
                                                        if ops::i32_eq(l8, 2206i32) != 0 {
                                                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l5, 1i64, host)?;
                                                            l5 = s_i64_0;
                                                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l3, 1i64, host)?;
                                                            l3 = s_i64_0;
                                                        } else {
                                                            'blk_13: {
                                                                if ops::i32_eq(l8, 2207i32) != 0 {
                                                                    'blk_14: {
                                                                        if ops::i64_eq(l5, 0i64) != 0 {
                                                                            return Err(WasmTrap::Unreachable);
                                                                        } else {
                                                                        }
                                                                    }
                                                                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 10usize, l5, 1i64, host)?;
                                                                    l5 = s_i64_0;
                                                                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l3, 1i64, host)?;
                                                                    l3 = s_i64_0;
                                                                } else {
                                                                    'blk_15: {
                                                                        if ops::i32_eq(l8, 2203i32) != 0 {
                                                                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l4, 1i64, host)?;
                                                                            l4 = s_i64_0;
                                                                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l3, 1i64, host)?;
                                                                            l3 = s_i64_0;
                                                                        } else {
                                                                            'blk_16: {
                                                                                if ops::i32_eq(l8, 2204i32) != 0 {
                                                                                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 10usize, l4, 1i64, host)?;
                                                                                    l4 = s_i64_0;
                                                                                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l3, 1i64, host)?;
                                                                                    l3 = s_i64_0;
                                                                                } else {
                                                                                    'blk_17: {
                                                                                        if ops::i64_eq(l5, 0i64) != 0 {
                                                                                            'blk_18: {
                                                                                                if ops::i32_eq(l8, 2454i32) != 0 {
                                                                                                    l6 = 1i32;
                                                                                                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l3, 1i64, host)?;
                                                                                                    l3 = s_i64_0;
                                                                                                } else {
                                                                                                    'blk_19: {
                                                                                                        if ops::i32_eq(l8, 2211i32) != 0 {
                                                                                                            s_i64_1 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l3, 1i64, host)?;
                                                                                                            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 2usize, l0, s_i64_1, host)?;
                                                                                                            l13 = s_i64_0;
                                                                                                            s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
                                                                                                            'blk_20: {
                                                                                                                if ops::i64_lt_u(l13, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                                                                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, l13, host)?;
                                                                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
                                                                                                                    s_i32_0 = ops::i32_eq(s_i32_0, 2240i32);
                                                                                                                } else {
                                                                                                                    s_i32_0 = 0i32;
                                                                                                                }
                                                                                                            }
                                                                                                            'blk_21: {
                                                                                                                if s_i32_0 != 0 {
                                                                                                                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l13, 1i64, host)?;
                                                                                                                    l3 = s_i64_0;
                                                                                                                } else {
                                                                                                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 11usize, l0, l13, host)?;
                                                                                                                    l14 = s_i32_0;
                                                                                                                    s_i32_0 = ops::i32_load(vm, 0, l14, 0u32)?;
                                                                                                                    l15 = s_i32_0;
                                                                                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l15, 0u32)?;
                                                                                                                    'blk_22: {
                                                                                                                        if s_i32_0 != 0 {
                                                                                                                            s_i32_0 = ops::i32_load(vm, 0, l15, 4u32)?;
                                                                                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
                                                                                                                            s_i32_0 = ops::i32_eq(s_i32_0, 599i32);
                                                                                                                        } else {
                                                                                                                            s_i32_0 = 0i32;
                                                                                                                        }
                                                                                                                    }
                                                                                                                    'blk_23: {
                                                                                                                        if s_i32_0 != 0 {
                                                                                                                            s_i32_0 = l2;
                                                                                                                        } else {
                                                                                                                            s_i32_0 = l15;
                                                                                                                        }
                                                                                                                    }
                                                                                                                    l16 = s_i32_0;
                                                                                                                    s_i32_3 = dispatch.call_p_unit_ret_i32(vm, c_map, 12usize, host)?;
                                                                                                                    s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, 16i32, host)?;
                                                                                                                    l17 = s_i32_4;
                                                                                                                    ops::i32_store(vm, 0, l17, 0u32, ops::i32_add(l17, 16i32))?;
                                                                                                                    ops::i32_store(vm, 0, l17, 4u32, 0i32)?;
                                                                                                                    ops::i32_store(vm, 0, l17, 8u32, 0i32)?;
                                                                                                                    ops::i32_store(vm, 0, l17, 12u32, 1i32)?;
                                                                                                                    s_i32_5 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, 16i32, host)?;
                                                                                                                    l18 = s_i32_5;
                                                                                                                    ops::i32_store(vm, 0, l18, 0u32, ops::i32_add(l18, 16i32))?;
                                                                                                                    ops::i32_store(vm, 0, l18, 4u32, 0i32)?;
                                                                                                                    ops::i32_store(vm, 0, l18, 8u32, 0i32)?;
                                                                                                                    ops::i32_store(vm, 0, l18, 12u32, 1i32)?;
                                                                                                                    s_i32_7 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, 16i32, host)?;
                                                                                                                    l19 = s_i32_7;
                                                                                                                    ops::i32_store(vm, 0, l19, 0u32, ops::i32_add(l19, 16i32))?;
                                                                                                                    ops::i32_store(vm, 0, l19, 4u32, 0i32)?;
                                                                                                                    ops::i32_store(vm, 0, l19, 8u32, 0i32)?;
                                                                                                                    ops::i32_store(vm, 0, l19, 12u32, 1i32)?;
                                                                                                                    s_i32_8 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, 16i32, host)?;
                                                                                                                    l20 = s_i32_8;
                                                                                                                    ops::i32_store(vm, 0, l20, 0u32, ops::i32_add(l20, 16i32))?;
                                                                                                                    ops::i32_store(vm, 0, l20, 4u32, 0i32)?;
                                                                                                                    ops::i32_store(vm, 0, l20, 8u32, 0i32)?;
                                                                                                                    ops::i32_store(vm, 0, l20, 12u32, 1i32)?;
                                                                                                                    s_i32_9 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, 16i32, host)?;
                                                                                                                    l21 = s_i32_9;
                                                                                                                    ops::i32_store(vm, 0, l21, 0u32, ops::i32_add(l21, 16i32))?;
                                                                                                                    ops::i32_store(vm, 0, l21, 4u32, 0i32)?;
                                                                                                                    ops::i32_store(vm, 0, l21, 8u32, 0i32)?;
                                                                                                                    ops::i32_store(vm, 0, l21, 12u32, 1i32)?;
                                                                                                                    s_i32_10 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, 16i32, host)?;
                                                                                                                    l22 = s_i32_10;
                                                                                                                    ops::i32_store(vm, 0, l22, 0u32, ops::i32_add(l22, 16i32))?;
                                                                                                                    ops::i32_store(vm, 0, l22, 4u32, 0i32)?;
                                                                                                                    ops::i32_store(vm, 0, l22, 8u32, 0i32)?;
                                                                                                                    ops::i32_store(vm, 0, l22, 12u32, 1i32)?;
                                                                                                                    s_i32_11 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, 16i32, host)?;
                                                                                                                    l23 = s_i32_11;
                                                                                                                    ops::i32_store(vm, 0, l23, 0u32, ops::i32_add(l23, 16i32))?;
                                                                                                                    ops::i32_store(vm, 0, l23, 4u32, 0i32)?;
                                                                                                                    ops::i32_store(vm, 0, l23, 8u32, 0i32)?;
                                                                                                                    ops::i32_store(vm, 0, l23, 12u32, 1i32)?;
                                                                                                                    s_i32_1 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 14usize, 16i32, 0i32, s_i32_3, l17, l18, l16, l19, l20, l21, l22, l23, host)?;
                                                                                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 15usize, l7, s_i32_1, host)?;
                                                                                                                    s_i64_0 = ops::i64_load(vm, 0, l14, 8u32)?;
                                                                                                                    l3 = s_i64_0;
                                                                                                                }
                                                                                                            }
                                                                                                        } else {
                                                                                                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l3, 1i64, host)?;
                                                                                                            l3 = s_i64_0;
                                                                                                        }
                                                                                                    }
                                                                                                }
                                                                                            }
                                                                                        } else {
                                                                                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l3, 1i64, host)?;
                                                                                            l3 = s_i64_0;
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
            continue 'blk_2;
            break 'blk_2;
        }
    }
    'blk_24: {
        if l6 != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = 0i32;
        }
    }
    l24 = s_i32_0;
    s_i32_2 = dispatch.call_p_unit_ret_i32(vm, c_map, 12usize, host)?;
    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, 16i32, host)?;
    l25 = s_i32_3;
    ops::i32_store(vm, 0, l25, 0u32, ops::i32_add(l25, 16i32))?;
    ops::i32_store(vm, 0, l25, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l25, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l25, 12u32, 1i32)?;
    s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, 16i32, host)?;
    l26 = s_i32_4;
    ops::i32_store(vm, 0, l26, 0u32, ops::i32_add(l26, 16i32))?;
    ops::i32_store(vm, 0, l26, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l26, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l26, 12u32, 1i32)?;
    s_i32_5 = dispatch.call_p_unit_ret_i32(vm, c_map, 16usize, host)?;
    s_i32_6 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, 16i32, host)?;
    l27 = s_i32_6;
    ops::i32_store(vm, 0, l27, 0u32, ops::i32_add(l27, 16i32))?;
    ops::i32_store(vm, 0, l27, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l27, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l27, 12u32, 1i32)?;
    s_i32_7 = dispatch.call_p_i32_ret_i32(vm, c_map, 17usize, l7, host)?;
    s_i32_8 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, 16i32, host)?;
    l28 = s_i32_8;
    ops::i32_store(vm, 0, l28, 0u32, ops::i32_add(l28, 16i32))?;
    ops::i32_store(vm, 0, l28, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l28, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l28, 12u32, 1i32)?;
    s_i32_9 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, 16i32, host)?;
    l29 = s_i32_9;
    ops::i32_store(vm, 0, l29, 0u32, ops::i32_add(l29, 16i32))?;
    ops::i32_store(vm, 0, l29, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l29, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l29, 12u32, 1i32)?;
    s_i32_10 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, 16i32, host)?;
    l30 = s_i32_10;
    ops::i32_store(vm, 0, l30, 0u32, ops::i32_add(l30, 16i32))?;
    ops::i32_store(vm, 0, l30, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l30, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l30, 12u32, 1i32)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 14usize, 0i32, l24, s_i32_2, l25, l26, s_i32_5, l27, s_i32_7, l28, l29, l30, host)?;
    l31 = s_i32_0;
    l32 = l31;
    l33 = l3;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 13usize, 16i32, host)?;
    l34 = s_i32_0;
    ops::i32_store(vm, 0, l34, 0u32, l32)?;
    ops::i64_store(vm, 0, l34, 8u32, l33)?;
    l35 = l34;
    return Ok(l35);
    }

    #[inline(never)]
    pub fn f_08fed1f8a5e5_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    let mut s_i32_4: i32 = 0i32;
    let mut s_i32_6: i32 = 0i32;
    let mut s_i32_10: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load8_u(vm, 0, l0, 0u32)?;
    l2 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l2, 15i32, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l3 = l0;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l3));
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l0, 28u32)?;
    l4 = s_i32_0;
    l5 = l4;
    s_i32_0 = ops::i32_load(vm, 0, l4, 4u32)?;
    'blk_2: {
        if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l4, 4u32)?;
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, ops::i64_extend_i32_u(s_i32_0), host)?;
            l6 = s_i32_0;
            l7 = l4;
            s_i32_0 = ops::i32_load(vm, 0, l7, 0u32)?;
            l8 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l7, 4u32)?;
            l9 = s_i32_0;
            l10 = 0i32;
            'blk_3: {
                'blk_4: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l10, l9) != 0 {
                        break 'blk_3;
                    }
                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l8, ops::i32_mul(l10, 4i32)), 0u32)?;
                    l11 = s_i32_0;
                    'blk_5: {
                        vm.enter_call()?;
                        let __call_res = Self::f_08fed1f8a5e5(vm, dispatch, g_map, c_map, l11, l1, host);
                        vm.exit_call();
                        s_i32_1 = __call_res?;
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l6, s_i32_1, host)?;
                    }
                    l10 = ops::i32_add(l10, 1i32);
                    continue 'blk_4;
                    break 'blk_4;
                }
            }
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l6, host)?;
            l5 = s_i32_0;
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l0, 32u32)?;
    l12 = s_i32_0;
    l13 = l12;
    s_i32_0 = ops::i32_load(vm, 0, l12, 4u32)?;
    'blk_6: {
        if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l12, 4u32)?;
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, ops::i64_extend_i32_u(s_i32_0), host)?;
            l14 = s_i32_0;
            l15 = l12;
            s_i32_0 = ops::i32_load(vm, 0, l15, 0u32)?;
            l16 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l15, 4u32)?;
            l17 = s_i32_0;
            l18 = 0i32;
            'blk_7: {
                'blk_8: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l18, l17) != 0 {
                        break 'blk_7;
                    }
                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l16, ops::i32_mul(l18, 4i32)), 0u32)?;
                    l19 = s_i32_0;
                    'blk_9: {
                        s_i32_1 = ops::i32_load(vm, 0, l19, 0u32)?;
                        l20 = s_i32_1;
                        s_i32_1 = ops::i32_load(vm, 0, l19, 4u32)?;
                        vm.enter_call()?;
                        let __call_res = Self::f_08fed1f8a5e5(vm, dispatch, g_map, c_map, s_i32_1, l1, host);
                        vm.exit_call();
                        s_i32_1 = __call_res?;
                        l21 = s_i32_1;
                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 8i32, host)?;
                        l22 = s_i32_1;
                        ops::i32_store(vm, 0, l22, 0u32, l20)?;
                        ops::i32_store(vm, 0, l22, 4u32, l21)?;
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l14, l22, host)?;
                    }
                    l18 = ops::i32_add(l18, 1i32);
                    continue 'blk_8;
                    break 'blk_8;
                }
            }
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l14, host)?;
            l13 = s_i32_0;
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l0, 36u32)?;
    l23 = s_i32_0;
    l24 = l23;
    s_i32_0 = ops::i32_load(vm, 0, l23, 4u32)?;
    'blk_10: {
        if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l23, 4u32)?;
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 2usize, ops::i64_extend_i32_u(s_i32_0), host)?;
            l25 = s_i32_0;
            l26 = l23;
            s_i32_0 = ops::i32_load(vm, 0, l26, 0u32)?;
            l27 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l26, 4u32)?;
            l28 = s_i32_0;
            l29 = 0i32;
            'blk_11: {
                'blk_12: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l29, l28) != 0 {
                        break 'blk_11;
                    }
                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l27, ops::i32_mul(l29, 4i32)), 0u32)?;
                    l30 = s_i32_0;
                    'blk_13: {
                        s_i32_1 = ops::i32_load(vm, 0, l30, 0u32)?;
                        l31 = s_i32_1;
                        s_i32_1 = ops::i32_load8_u(vm, 0, l30, 4u32)?;
                        l32 = s_i32_1;
                        s_i32_1 = ops::i32_load(vm, 0, l30, 8u32)?;
                        l33 = s_i32_1;
                        s_i32_1 = ops::i32_load(vm, 0, l30, 12u32)?;
                        l34 = s_i32_1;
                        s_i32_1 = ops::i32_load(vm, 0, l30, 16u32)?;
                        vm.enter_call()?;
                        let __call_res = Self::f_08fed1f8a5e5(vm, dispatch, g_map, c_map, s_i32_1, l1, host);
                        vm.exit_call();
                        s_i32_1 = __call_res?;
                        l35 = s_i32_1;
                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 20i32, host)?;
                        l36 = s_i32_1;
                        ops::i32_store(vm, 0, l36, 0u32, l31)?;
                        ops::i32_store8(vm, 0, l36, 4u32, l32)?;
                        ops::i32_store(vm, 0, l36, 8u32, l33)?;
                        ops::i32_store(vm, 0, l36, 12u32, l34)?;
                        ops::i32_store(vm, 0, l36, 16u32, l35)?;
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 3usize, l25, l36, host)?;
                    }
                    l29 = ops::i32_add(l29, 1i32);
                    continue 'blk_12;
                    break 'blk_12;
                }
            }
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l25, host)?;
            l24 = s_i32_0;
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l0, 20u32)?;
    l37 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l2, 16i32, host)?;
    'blk_14: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load8_u(vm, 0, l37, 0u32)?;
            'blk_15: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l37, 4u32)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, s_i32_0, host)?;
                    s_i32_0 = ops::i32_eq(s_i32_0, 599i32);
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
            l37 = l1;
        } else {
        }
    }
    s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
    s_i32_2 = ops::i32_load(vm, 0, l0, 8u32)?;
    s_i32_3 = ops::i32_load(vm, 0, l0, 12u32)?;
    s_i32_4 = ops::i32_load(vm, 0, l0, 16u32)?;
    s_i32_6 = ops::i32_load(vm, 0, l0, 24u32)?;
    s_i32_10 = ops::i32_load(vm, 0, l0, 40u32)?;
    let __t0 = l2;
    let __t1 = s_i32_1;
    let __t2 = s_i32_2;
    let __t3 = s_i32_3;
    let __t4 = s_i32_4;
    let __t5 = l37;
    let __t6 = s_i32_6;
    let __t7 = l5;
    let __t8 = l13;
    let __t9 = l24;
    let __t10 = s_i32_10;
    return dispatch.tail_step_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_i32(c_map, 7usize, __t0, __t1, __t2, __t3, __t4, __t5, __t6, __t7, __t8, __t9, __t10);
    }

    #[inline(never)]
    pub fn f_08fed1f8a5e5(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_08fed1f8a5e5_step(vm, dispatch, g_map, c_map, p0, p1, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_0208243df46a(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = 0i64;
    let mut l3: i64 = 0i64;
    let mut l4: i32 = 0i32;
    let mut l5: i64 = 0i64;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i64_0 = dispatch.call_p_i32_i64_i32_ret_i64(vm, c_map, 1usize, l0, l1, 2240i32, host)?;
    l2 = s_i64_0;
    l3 = 1i64;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_gt_u(l3, 0i64)) != 0 {
                break 'blk_1;
            }
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 2usize, l0, l2, host)?;
            l2 = s_i64_0;
            s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
            'blk_3: {
                if ops::i64_ge_u(l2, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    return Err(WasmTrap::Unreachable);
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 3usize, l0, l2, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_0, host)?;
            l4 = s_i32_0;
            'blk_4: {
                if ops::i32_eq(l4, 255i32) != 0 {
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l2, 2i64, host)?;
                    l2 = s_i64_0;
                } else {
                    'blk_5: {
                        if ops::i32_eq(l4, 2240i32) != 0 {
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l3, 1i64, host)?;
                            l3 = s_i64_0;
                        } else {
                            'blk_6: {
                                if ops::i32_eq(l4, 2241i32) != 0 {
                                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 6usize, l3, 1i64, host)?;
                                    l3 = s_i64_0;
                                } else {
                                }
                            }
                        }
                    }
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 5usize, l2, 1i64, host)?;
                    l2 = s_i64_0;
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
    pub fn f_40495c54ce5b_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i64, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i64_2: i64 = 0i64;
    'self_tail: loop {
        vm.deduct_1(host)?;
        let mut l2: i64 = 0i64;
        let mut l3: i32 = 0i32;
        let mut l4: i64 = 0i64;
        let mut l5: i64 = 0i64;
        let mut l6: i32 = 0i32;
        let mut l7: i64 = 0i64;
        let mut l8: i32 = 0i32;
        let mut l9: i64 = 0i64;
        let mut l10: i32 = 0i32;
        let mut l11: i64 = 0i64;
        let mut l12: i64 = 0i64;
        let mut l13: i64 = 0i64;
        let mut l14: i32 = 0i32;
        let mut l15: i64 = 0i64;
        let mut l16: i64 = 0i64;
        let mut l17: i64 = 0i64;
        let mut l18: i64 = 0i64;
        let mut l19: i32 = 0i32;
        let mut l20: i64 = 0i64;
        let mut l21: i64 = 0i64;
        let mut l22: i64 = 0i64;
        let mut l23: i64 = 0i64;
        let mut l24: i32 = 0i32;
        let mut l25: i64 = 0i64;
        let mut l26: i64 = 0i64;
        let mut l27: i32 = 0i32;
        let mut l28: i32 = 0i32;
        let mut l29: i64 = 0i64;
        let mut l30: i32 = 0i32;
        let mut l31: i32 = 0i32;
        let mut l32: i64 = 0i64;
        let mut l33: i32 = 0i32;
        let mut l34: i32 = 0i32;
        let mut l35: i64 = 0i64;
        let mut l36: i64 = 0i64;
        let mut l37: i32 = 0i32;
        let mut l38: i32 = 0i32;
        let mut l39: i32 = 0i32;
        let mut l40: i64 = 0i64;
        let mut l41: i32 = 0i32;
        let mut l42: i32 = 0i32;
        let mut l43: i64 = 0i64;
        let mut l44: i64 = 0i64;
        let mut l45: i64 = 0i64;
        let mut l46: i64 = 0i64;
        let mut l47: i64 = 0i64;
        let mut l48: i64 = 0i64;
        let mut l49: i64 = 0i64;
        let mut l50: i32 = 0i32;
        let mut l51: i32 = 0i32;
        let mut l52: i64 = 0i64;
        let mut l53: i64 = 0i64;
        let mut l54: i64 = 0i64;
        let mut l55: i32 = 0i32;
        let mut l56: i64 = 0i64;
        dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
        s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, l1, host)?;
        l2 = s_i64_0;
        s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
        'blk_1: {
            if ops::i64_ge_u(l2, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                return Err(WasmTrap::Unreachable);
            } else {
            }
        }
        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l2, host)?;
        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
        l3 = s_i32_0;
        s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l2, 1i64, host)?;
        l4 = s_i64_0;
        'blk_2: {
            if ops::i32_eq(l3, 517i32) != 0 {
                s_i32_0 = 1i32;
            } else {
                'blk_3: {
                    if ops::i32_eq(l3, 518i32) != 0 {
                        s_i32_0 = 1i32;
                    } else {
                        'blk_4: {
                            if ops::i32_eq(l3, 2451i32) != 0 {
                                s_i32_0 = 1i32;
                            } else {
                                'blk_5: {
                                    if ops::i32_eq(l3, 2452i32) != 0 {
                                        s_i32_0 = 1i32;
                                    } else {
                                        'blk_6: {
                                            if ops::i32_eq(l3, 2454i32) != 0 {
                                                s_i32_0 = 1i32;
                                            } else {
                                                s_i32_0 = ops::i32_eq(l3, 2455i32);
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
                l5 = l4;
                return Ok(ctb_wasm_substitutes_dispatch::TailStep_i64::Done(l5));
            } else {
            }
        }
        'blk_8: {
            if ops::i32_eq(l3, 6i32) != 0 {
                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 5usize, l0, l2, host)?;
                l6 = s_i32_0;
                s_i32_0 = ops::i32_load8_u(vm, 0, l6, 0u32)?;
                'blk_9: {
                    if ops::i32_eqz(s_i32_0) != 0 {
                        return Err(WasmTrap::Unreachable);
                    } else {
                    }
                }
                s_i64_0 = ops::i64_load(vm, 0, l6, 16u32)?;
                l7 = s_i64_0;
                return Ok(ctb_wasm_substitutes_dispatch::TailStep_i64::Done(l7));
            } else {
            }
        }
        'blk_10: {
            if ops::i32_eq(l3, 203i32) != 0 {
                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l0, l2, host)?;
                l8 = s_i32_0;
                s_i32_0 = ops::i32_load8_u(vm, 0, l8, 0u32)?;
                'blk_11: {
                    if ops::i32_eqz(s_i32_0) != 0 {
                        return Err(WasmTrap::Unreachable);
                    } else {
                    }
                }
                s_i64_0 = ops::i64_load(vm, 0, l8, 8u32)?;
                l9 = s_i64_0;
                return Ok(ctb_wasm_substitutes_dispatch::TailStep_i64::Done(l9));
            } else {
            }
        }
        'blk_12: {
            if ops::i32_eq(l3, 2578i32) != 0 {
                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l0, l4, host)?;
                l10 = s_i32_0;
                s_i64_0 = ops::i64_load(vm, 0, l10, 8u32)?;
                l11 = s_i64_0;
                'blk_13: {
                    'blk_14: loop {
                        vm.deduct_1(host)?;
                        if ops::i32_eqz(1i32) != 0 {
                            break 'blk_13;
                        }
                        s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, l11, host)?;
                        l11 = s_i64_0;
                        s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
                        'blk_15: {
                            if ops::i64_ge_u(l11, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                return Err(WasmTrap::Unreachable);
                            } else {
                            }
                        }
                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l11, host)?;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                        'blk_16: {
                            if ops::i32_eq(s_i32_0, 2579i32) != 0 {
                                s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l11, 1i64, host)?;
                                l12 = s_i64_0;
                                return Ok(ctb_wasm_substitutes_dispatch::TailStep_i64::Done(l12));
                            } else {
                                vm.enter_call()?;
                                let __call_res = Self::f_40495c54ce5b(vm, dispatch, g_map, c_map, l0, l11, host);
                                vm.exit_call();
                                s_i64_0 = __call_res?;
                                l11 = s_i64_0;
                            }
                        }
                        continue 'blk_14;
                        break 'blk_14;
                    }
                }
                l13 = l11;
                return Ok(ctb_wasm_substitutes_dispatch::TailStep_i64::Done(l13));
            } else {
            }
        }
        'blk_17: {
            if ops::i32_eq(l3, 2215i32) != 0 {
                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 8usize, l0, l4, host)?;
                l14 = s_i32_0;
                s_i64_0 = ops::i64_load(vm, 0, l14, 0u32)?;
                l15 = s_i64_0;
                s_i64_0 = ops::i64_load(vm, 0, l14, 8u32)?;
                l16 = s_i64_0;
                l17 = 0i64;
                'blk_18: {
                    'blk_19: loop {
                        vm.deduct_1(host)?;
                        'blk_20: {
                            if ops::i64_lt_u(l17, l15) != 0 {
                                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l0, l16, host)?;
                            } else {
                                s_i32_0 = 0i32;
                            }
                        }
                        if ops::i32_eqz(s_i32_0) != 0 {
                            break 'blk_18;
                        }
                        s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 10usize, l0, l16, host)?;
                        l16 = s_i64_0;
                        s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l17, 1i64, host)?;
                        l17 = s_i64_0;
                        continue 'blk_19;
                        break 'blk_19;
                    }
                }
                l18 = 0i64;
                'blk_21: {
                    'blk_22: loop {
                        vm.deduct_1(host)?;
                        if ops::i32_eqz(ops::i64_lt_u(l18, l15)) != 0 {
                            break 'blk_21;
                        }
                        'blk_23: {
                            if ops::i64_gt_u(l18, 0i64) != 0 {
                                s_i64_0 = dispatch.call_p_i32_i64_i32_ret_i64(vm, c_map, 11usize, l0, l16, 312i32, host)?;
                                l16 = s_i64_0;
                            } else {
                            }
                        }
                        vm.enter_call()?;
                        let __call_res = Self::f_40495c54ce5b(vm, dispatch, g_map, c_map, l0, l16, host);
                        vm.exit_call();
                        s_i64_0 = __call_res?;
                        l16 = s_i64_0;
                        s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l18, 1i64, host)?;
                        l18 = s_i64_0;
                        continue 'blk_22;
                        break 'blk_22;
                    }
                }
                let __t0 = l0;
                let __t1 = l16;
                let __t2 = 2216i32;
                return dispatch.tail_step_p_i32_i64_i32_ret_i64(c_map, 11usize, __t0, __t1, __t2);
            } else {
            }
        }
        'blk_24: {
            if ops::i32_eq(l3, 2219i32) != 0 {
                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 12usize, l0, l4, host)?;
                l19 = s_i32_0;
                s_i64_0 = ops::i64_load(vm, 0, l19, 8u32)?;
                l20 = s_i64_0;
                'blk_25: {
                    'blk_26: loop {
                        vm.deduct_1(host)?;
                        if ops::i32_eqz(1i32) != 0 {
                            break 'blk_25;
                        }
                        s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, l20, host)?;
                        l20 = s_i64_0;
                        s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
                        'blk_27: {
                            if ops::i64_ge_u(l20, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                return Err(WasmTrap::Unreachable);
                            } else {
                            }
                        }
                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l20, host)?;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                        'blk_28: {
                            if ops::i32_eq(s_i32_0, 2220i32) != 0 {
                                s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l20, 1i64, host)?;
                                l21 = s_i64_0;
                                return Ok(ctb_wasm_substitutes_dispatch::TailStep_i64::Done(l21));
                            } else {
                                vm.enter_call()?;
                                let __call_res = Self::f_40495c54ce5b(vm, dispatch, g_map, c_map, l0, l20, host);
                                vm.exit_call();
                                s_i64_0 = __call_res?;
                                l20 = s_i64_0;
                            }
                        }
                        continue 'blk_26;
                        break 'blk_26;
                    }
                }
                l22 = l20;
                return Ok(ctb_wasm_substitutes_dispatch::TailStep_i64::Done(l22));
            } else {
            }
        }
        'blk_29: {
            if ops::i32_eq(l3, 2547i32) != 0 {
                vm.enter_call()?;
                let __call_res = Self::f_40495c54ce5b(vm, dispatch, g_map, c_map, l0, l4, host);
                vm.exit_call();
                s_i64_0 = __call_res?;
                l23 = s_i64_0;
                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 8usize, l0, l23, host)?;
                l24 = s_i32_0;
                s_i64_0 = ops::i64_load(vm, 0, l24, 8u32)?;
                l25 = s_i64_0;
                return Ok(ctb_wasm_substitutes_dispatch::TailStep_i64::Done(l25));
            } else {
            }
        }
        'blk_30: {
            if ops::i32_eq(l3, 2548i32) != 0 {
                vm.enter_call()?;
                let __call_res = Self::f_40495c54ce5b(vm, dispatch, g_map, c_map, l0, l4, host);
                vm.exit_call();
                s_i64_0 = __call_res?;
                l26 = s_i64_0;
                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 8usize, l0, l26, host)?;
                l27 = s_i32_0;
                s_i64_1 = ops::i64_load(vm, 0, l27, 8u32)?;
                let __t3 = l0;
                let __t4 = s_i64_1;
                l0 = __t3;
                l1 = __t4;
                continue 'self_tail;
            } else {
            }
        }
        'blk_31: {
            if ops::i32_eq(l3, 2580i32) != 0 {
                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l0, l4, host)?;
                l28 = s_i32_0;
                s_i64_1 = ops::i64_load(vm, 0, l28, 8u32)?;
                let __t5 = l0;
                let __t6 = s_i64_1;
                l0 = __t5;
                l1 = __t6;
                continue 'self_tail;
            } else {
            }
        }
        'blk_32: {
            if ops::i32_eq(l3, 2202i32) != 0 {
                s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, l4, host)?;
                l29 = s_i64_0;
                s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
                'blk_33: {
                    if ops::i64_lt_u(l29, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l29, host)?;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                        s_i32_0 = ops::i32_eq(s_i32_0, 316i32);
                    } else {
                        s_i32_0 = 0i32;
                    }
                }
                'blk_34: {
                    if s_i32_0 != 0 {
                        s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l29, 1i64, host)?;
                        l29 = s_i64_0;
                    } else {
                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l0, l29, host)?;
                        l30 = s_i32_0;
                        s_i64_0 = ops::i64_load(vm, 0, l30, 8u32)?;
                        l29 = s_i64_0;
                    }
                }
                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 12usize, l0, l29, host)?;
                l31 = s_i32_0;
                s_i64_0 = ops::i64_load(vm, 0, l31, 8u32)?;
                l32 = s_i64_0;
                return Ok(ctb_wasm_substitutes_dispatch::TailStep_i64::Done(l32));
            } else {
            }
        }
        'blk_35: {
            if ops::i32_eq(l3, 2198i32) != 0 {
                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l0, l4, host)?;
                l33 = s_i32_0;
                s_i64_1 = ops::i64_load(vm, 0, l33, 8u32)?;
                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 13usize, l0, s_i64_1, host)?;
                l34 = s_i32_0;
                s_i64_1 = ops::i64_load(vm, 0, l34, 8u32)?;
                s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, s_i64_1, host)?;
                l35 = s_i64_0;
                s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
                'blk_36: {
                    if ops::i64_lt_u(l35, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l35, host)?;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                        s_i32_0 = ops::i32_eq(s_i32_0, 316i32);
                    } else {
                        s_i32_0 = 0i32;
                    }
                }
                'blk_37: {
                    if s_i32_0 != 0 {
                        vm.deduct_1(host)?;
                        s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l35, 1i64, host)?;
                        l36 = s_i64_0;
                        return Ok(ctb_wasm_substitutes_dispatch::TailStep_i64::Done(l36));
                    } else {
                        vm.deduct_1(host)?;
                        let __t7 = l0;
                        let __t8 = l35;
                        l0 = __t7;
                        l1 = __t8;
                        continue 'self_tail;
                    }
                }
                return Err(WasmTrap::Unreachable);
            } else {
            }
        }
        'blk_38: {
            if ops::i32_eq(l3, 2199i32) != 0 {
                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 14usize, l0, l4, host)?;
                l37 = s_i32_0;
                s_i64_1 = ops::i64_load(vm, 0, l37, 8u32)?;
                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l0, s_i64_1, host)?;
                l38 = s_i32_0;
                s_i64_1 = ops::i64_load(vm, 0, l38, 8u32)?;
                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 13usize, l0, s_i64_1, host)?;
                l39 = s_i32_0;
                s_i64_1 = ops::i64_load(vm, 0, l39, 8u32)?;
                let __t9 = l0;
                let __t10 = s_i64_1;
                l0 = __t9;
                l1 = __t10;
                continue 'self_tail;
            } else {
            }
        }
        'blk_39: {
            if ops::i32_eq(l3, 2201i32) != 0 {
                s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, l4, host)?;
                vm.deduct_1(host)?;
                l40 = s_i64_0;
                s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
                'blk_40: {
                    if ops::i64_lt_u(l40, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l40, host)?;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                        s_i32_0 = ops::i32_eq(s_i32_0, 316i32);
                    } else {
                        s_i32_0 = 0i32;
                    }
                }
                'blk_41: {
                    if s_i32_0 != 0 {
                        s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l40, 1i64, host)?;
                        l40 = s_i64_0;
                    } else {
                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l0, l40, host)?;
                        l41 = s_i32_0;
                        s_i64_0 = ops::i64_load(vm, 0, l41, 8u32)?;
                        l40 = s_i64_0;
                    }
                }
                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 13usize, l0, l40, host)?;
                l42 = s_i32_0;
                s_i64_1 = ops::i64_load(vm, 0, l42, 8u32)?;
                let __t11 = l0;
                let __t12 = s_i64_1;
                l0 = __t11;
                l1 = __t12;
                continue 'self_tail;
            } else {
            }
        }
        vm.deduct_1(host)?;
        'blk_42: {
            if ops::i32_eq(l3, 2203i32) != 0 {
                let __t13 = l0;
                let __t14 = l2;
                return dispatch.tail_step_p_i32_i64_ret_i64(c_map, 15usize, __t13, __t14);
            } else {
            }
        }
        'blk_43: {
            if ops::i32_eq(l3, 2240i32) != 0 {
                let __t15 = l0;
                let __t16 = l2;
                return dispatch.tail_step_p_i32_i64_ret_i64(c_map, 16usize, __t15, __t16);
            } else {
            }
        }
        'blk_44: {
            if ops::i32_eq(l3, 2211i32) != 0 {
                s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, l4, host)?;
                l43 = s_i64_0;
                s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
                'blk_45: {
                    if ops::i64_lt_u(l43, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l43, host)?;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                        s_i32_0 = ops::i32_eq(s_i32_0, 2240i32);
                    } else {
                        s_i32_0 = 0i32;
                    }
                }
                'blk_46: {
                    if s_i32_0 != 0 {
                        s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 16usize, l0, l43, host)?;
                    } else {
                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 12usize, l0, l4, host)?;
                        s_i64_0 = ops::i64_load(vm, 0, s_i32_0, 8u32)?;
                    }
                }
                l44 = s_i64_0;
                'blk_47: {
                    'blk_48: loop {
                        vm.deduct_1(host)?;
                        if ops::i32_eqz(1i32) != 0 {
                            break 'blk_47;
                        }
                        s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, l44, host)?;
                        l44 = s_i64_0;
                        s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
                        'blk_49: {
                            if ops::i64_ge_u(l44, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                return Err(WasmTrap::Unreachable);
                            } else {
                            }
                        }
                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l44, host)?;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                        'blk_50: {
                            if ops::i32_eq(s_i32_0, 2212i32) != 0 {
                                s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l44, 1i64, host)?;
                                l45 = s_i64_0;
                                return Ok(ctb_wasm_substitutes_dispatch::TailStep_i64::Done(l45));
                            } else {
                                vm.enter_call()?;
                                let __call_res = Self::f_40495c54ce5b(vm, dispatch, g_map, c_map, l0, l44, host);
                                vm.exit_call();
                                s_i64_0 = __call_res?;
                                l44 = s_i64_0;
                            }
                        }
                        continue 'blk_48;
                        break 'blk_48;
                    }
                }
                l46 = l44;
                return Ok(ctb_wasm_substitutes_dispatch::TailStep_i64::Done(l46));
            } else {
            }
        }
        'blk_51: {
            if ops::i32_eq(l3, 2213i32) != 0 {
                l47 = l4;
                'blk_52: {
                    'blk_53: loop {
                        vm.deduct_1(host)?;
                        if ops::i32_eqz(1i32) != 0 {
                            break 'blk_52;
                        }
                        s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, l47, host)?;
                        l47 = s_i64_0;
                        s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
                        'blk_54: {
                            if ops::i64_ge_u(l47, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                return Err(WasmTrap::Unreachable);
                            } else {
                            }
                        }
                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l47, host)?;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                        'blk_55: {
                            if ops::i32_eq(s_i32_0, 2214i32) != 0 {
                                s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l47, 1i64, host)?;
                                l48 = s_i64_0;
                                return Ok(ctb_wasm_substitutes_dispatch::TailStep_i64::Done(l48));
                            } else {
                                vm.enter_call()?;
                                let __call_res = Self::f_40495c54ce5b(vm, dispatch, g_map, c_map, l0, l47, host);
                                vm.exit_call();
                                s_i64_0 = __call_res?;
                                l47 = s_i64_0;
                            }
                        }
                        continue 'blk_53;
                        break 'blk_53;
                    }
                }
                l49 = l47;
                return Ok(ctb_wasm_substitutes_dispatch::TailStep_i64::Done(l49));
            } else {
            }
        }
        'blk_56: {
            if ops::i32_eq(l3, 2448i32) != 0 {
                vm.enter_call()?;
                let __call_res = Self::f_40495c54ce5b(vm, dispatch, g_map, c_map, l0, l4, host);
                vm.exit_call();
                s_i64_2 = __call_res?;
                vm.enter_call()?;
                let __call_res = Self::f_40495c54ce5b(vm, dispatch, g_map, c_map, l0, s_i64_2, host);
                vm.exit_call();
                s_i64_1 = __call_res?;
                let __t17 = l0;
                let __t18 = s_i64_1;
                l0 = __t17;
                l1 = __t18;
                continue 'self_tail;
            } else {
            }
        }
        'blk_57: {
            if ops::i32_eq(l3, 2449i32) != 0 {
                vm.enter_call()?;
                let __call_res = Self::f_40495c54ce5b(vm, dispatch, g_map, c_map, l0, l4, host);
                vm.exit_call();
                s_i64_1 = __call_res?;
                let __t19 = l0;
                let __t20 = s_i64_1;
                l0 = __t19;
                l1 = __t20;
                continue 'self_tail;
            } else {
            }
        }
        'blk_58: {
            if ops::i32_eq(l3, 2450i32) != 0 {
                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l0, l4, host)?;
                l50 = s_i32_0;
                s_i64_1 = ops::i64_load(vm, 0, l50, 8u32)?;
                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 13usize, l0, s_i64_1, host)?;
                l51 = s_i32_0;
                s_i64_2 = ops::i64_load(vm, 0, l51, 8u32)?;
                vm.enter_call()?;
                let __call_res = Self::f_40495c54ce5b(vm, dispatch, g_map, c_map, l0, s_i64_2, host);
                vm.exit_call();
                s_i64_1 = __call_res?;
                let __t21 = l0;
                let __t22 = s_i64_1;
                l0 = __t21;
                l1 = __t22;
                continue 'self_tail;
            } else {
            }
        }
        'blk_59: {
            if ops::i32_eq(l3, 2453i32) != 0 {
                s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 1usize, l0, l4, host)?;
                l52 = s_i64_0;
                s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
                'blk_60: {
                    if ops::i64_lt_u(l52, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 2usize, l0, l52, host)?;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                        s_i32_0 = ops::i32_eq(s_i32_0, 316i32);
                    } else {
                        s_i32_0 = 0i32;
                    }
                }
                'blk_61: {
                    if s_i32_0 != 0 {
                        s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 4usize, l52, 1i64, host)?;
                        l53 = s_i64_0;
                        return Ok(ctb_wasm_substitutes_dispatch::TailStep_i64::Done(l53));
                    } else {
                        let __t23 = l0;
                        let __t24 = l52;
                        l0 = __t23;
                        l1 = __t24;
                        continue 'self_tail;
                    }
                }
                return Err(WasmTrap::Unreachable);
            } else {
            }
        }
        'blk_62: {
            if ops::i32_eq(l3, 2541i32) != 0 {
                s_i32_0 = 1i32;
            } else {
                s_i32_0 = ops::i32_eq(l3, 2542i32);
            }
        }
        'blk_63: {
            if s_i32_0 != 0 {
                vm.enter_call()?;
                let __call_res = Self::f_40495c54ce5b(vm, dispatch, g_map, c_map, l0, l4, host);
                vm.exit_call();
                s_i64_0 = __call_res?;
                l54 = s_i64_0;
                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l0, l54, host)?;
                l55 = s_i32_0;
                s_i64_0 = ops::i64_load(vm, 0, l55, 8u32)?;
                l56 = s_i64_0;
                return Ok(ctb_wasm_substitutes_dispatch::TailStep_i64::Done(l56));
            } else {
            }
        }
        'blk_64: {
            if ops::i32_eq(l3, 2517i32) != 0 {
                s_i32_0 = 1i32;
            } else {
                'blk_65: {
                    if ops::i32_eq(l3, 2524i32) != 0 {
                        s_i32_0 = 1i32;
                    } else {
                        'blk_66: {
                            if ops::i32_ge_u(l3, 2529i32) != 0 {
                                s_i32_0 = ops::i32_le_u(l3, 2532i32);
                            } else {
                                s_i32_0 = 0i32;
                            }
                        }
                        'blk_67: {
                            if s_i32_0 != 0 {
                                s_i32_0 = 1i32;
                            } else {
                                'blk_68: {
                                    if ops::i32_eq(l3, 2543i32) != 0 {
                                        s_i32_0 = 1i32;
                                    } else {
                                        s_i32_0 = ops::i32_eq(l3, 2585i32);
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
        'blk_69: {
            if s_i32_0 != 0 {
                let __t25 = l0;
                let __t26 = l4;
                l0 = __t25;
                l1 = __t26;
                continue 'self_tail;
            } else {
            }
        }
        'blk_70: {
            if ops::i32_ge_u(l3, 2512i32) != 0 {
                s_i32_0 = ops::i32_le_u(l3, 2516i32);
            } else {
                s_i32_0 = 0i32;
            }
        }
        'blk_71: {
            if s_i32_0 != 0 {
                s_i32_0 = 1i32;
            } else {
                'blk_72: {
                    if ops::i32_ge_u(l3, 2518i32) != 0 {
                        s_i32_0 = ops::i32_le_u(l3, 2523i32);
                    } else {
                        s_i32_0 = 0i32;
                    }
                }
                'blk_73: {
                    if s_i32_0 != 0 {
                        s_i32_0 = 1i32;
                    } else {
                        'blk_74: {
                            if ops::i32_ge_u(l3, 2525i32) != 0 {
                                s_i32_0 = ops::i32_le_u(l3, 2528i32);
                            } else {
                                s_i32_0 = 0i32;
                            }
                        }
                        'blk_75: {
                            if s_i32_0 != 0 {
                                s_i32_0 = 1i32;
                            } else {
                                'blk_76: {
                                    if ops::i32_ge_u(l3, 2533i32) != 0 {
                                        s_i32_0 = ops::i32_le_u(l3, 2540i32);
                                    } else {
                                        s_i32_0 = 0i32;
                                    }
                                }
                                'blk_77: {
                                    if s_i32_0 != 0 {
                                        s_i32_0 = 1i32;
                                    } else {
                                        'blk_78: {
                                            if ops::i32_eq(l3, 2544i32) != 0 {
                                                s_i32_0 = 1i32;
                                            } else {
                                                'blk_79: {
                                                    if ops::i32_eq(l3, 2546i32) != 0 {
                                                        s_i32_0 = 1i32;
                                                    } else {
                                                        'blk_80: {
                                                            if ops::i32_ge_u(l3, 2581i32) != 0 {
                                                                s_i32_0 = ops::i32_le_u(l3, 2583i32);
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
        'blk_81: {
            if s_i32_0 != 0 {
                vm.enter_call()?;
                let __call_res = Self::f_40495c54ce5b(vm, dispatch, g_map, c_map, l0, l4, host);
                vm.exit_call();
                s_i64_1 = __call_res?;
                let __t27 = l0;
                let __t28 = s_i64_1;
                l0 = __t27;
                l1 = __t28;
                continue 'self_tail;
            } else {
            }
        }
        'blk_82: {
            if ops::i32_eq(l3, 2545i32) != 0 {
                s_i32_0 = 1i32;
            } else {
                s_i32_0 = ops::i32_eq(l3, 2584i32);
            }
        }
        'blk_83: {
            if s_i32_0 != 0 {
                vm.enter_call()?;
                let __call_res = Self::f_40495c54ce5b(vm, dispatch, g_map, c_map, l0, l4, host);
                vm.exit_call();
                s_i64_2 = __call_res?;
                vm.enter_call()?;
                let __call_res = Self::f_40495c54ce5b(vm, dispatch, g_map, c_map, l0, s_i64_2, host);
                vm.exit_call();
                s_i64_1 = __call_res?;
                let __t29 = l0;
                let __t30 = s_i64_1;
                l0 = __t29;
                l1 = __t30;
                continue 'self_tail;
            } else {
            }
        }
        return Err(WasmTrap::Unreachable);
        return Err(WasmTrap::Unreachable);
    }
    }

    #[inline(never)]
    pub fn f_40495c54ce5b(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i64, WasmTrap> {
        let step = Self::f_40495c54ce5b_step(vm, dispatch, g_map, c_map, p0, p1, host)?;
        dispatch.trampoline_i64(vm, step, host)
    }

    #[inline(never)]
    pub fn f_e8da4f73cede(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, p4: i32, p5: i32, p6: i32, p7: i32, p8: i32, p9: i32, p10: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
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
    let mut l116: i64 = 0i64;
    let mut l117: i64 = 0i64;
    let mut l118: i64 = 0i64;
    let mut l119: i32 = 0i32;
    let mut l120: i32 = 0i32;
    let mut l121: i64 = 0i64;
    let mut l122: i32 = 0i32;
    let mut l123: i32 = 0i32;
    let mut l124: i64 = 0i64;
    let mut l125: i64 = 0i64;
    let mut l126: i32 = 0i32;
    let mut l127: i64 = 0i64;
    let mut l128: i32 = 0i32;
    let mut l129: i64 = 0i64;
    let mut l130: i32 = 0i32;
    let mut l131: i64 = 0i64;
    let mut l132: i32 = 0i32;
    let mut l133: i32 = 0i32;
    let mut l134: i32 = 0i32;
    let mut l135: i32 = 0i32;
    let mut l136: i64 = 0i64;
    let mut l137: i32 = 0i32;
    let mut l138: i32 = 0i32;
    let mut l139: i32 = 0i32;
    let mut l140: i64 = 0i64;
    let mut l141: i32 = 0i32;
    let mut l142: i32 = 0i32;
    let mut l143: i32 = 0i32;
    let mut l144: i64 = 0i64;
    let mut l145: i32 = 0i32;
    let mut l146: i32 = 0i32;
    let mut l147: i32 = 0i32;
    let mut l148: i64 = 0i64;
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
    let mut l168: i32 = 0i32;
    let mut l169: i32 = 0i32;
    let mut l170: i32 = 0i32;
    let mut l171: i32 = 0i32;
    let mut l172: i32 = 0i32;
    let mut l173: i32 = 0i32;
    let mut l174: i32 = 0i32;
    let mut l175: i64 = 0i64;
    let mut l176: i64 = 0i64;
    let mut l177: i64 = 0i64;
    let mut l178: i32 = 0i32;
    let mut l179: i32 = 0i32;
    let mut l180: i64 = 0i64;
    let mut l181: i64 = 0i64;
    let mut l182: i64 = 0i64;
    let mut l183: i64 = 0i64;
    let mut l184: i64 = 0i64;
    let mut l185: i64 = 0i64;
    let mut l186: i32 = 0i32;
    let mut l187: i32 = 0i32;
    let mut l188: i32 = 0i32;
    let mut l189: i32 = 0i32;
    let mut l190: i32 = 0i32;
    let mut l191: i32 = 0i32;
    let mut l192: i32 = 0i32;
    let mut l193: i64 = 0i64;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i64_2: i64 = 0i64;
    let mut s_i32_3: i32 = 0i32;
    let mut s_i32_4: i32 = 0i32;
    let mut s_i32_5: i32 = 0i32;
    let mut s_i32_7: i32 = 0i32;
    let mut s_i32_8: i32 = 0i32;
    let mut s_i32_10: i32 = 0i32;
    let mut s_i32_11: i32 = 0i32;
    let mut s_i64_11: i64 = 0i64;
    let mut s_i32_12: i32 = 0i32;
    let mut s_i32_13: i32 = 0i32;
    let mut s_i32_14: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load8_u(vm, 0, l10, 0u32)?;
    l11 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l10, 4u32)?;
    l12 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l10, 20u32)?;
    l13 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l10, 24u32)?;
    l14 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l10, 28u32)?;
    l15 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l11, 0i32, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l0, ops::i32_ne(l12, 0i32), host)?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l11, 1i32, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            s_i32_5 = ops::i32_load(vm, 0, l10, 12u32)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 3usize, l0, l4, l5, l6, l12, s_i32_5, host)?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l11, 2i32, host)?;
    'blk_3: {
        if s_i32_0 != 0 {
            s_i32_1 = ops::i32_load(vm, 0, l10, 12u32)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, s_i32_1, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l0, s_i32_1, host)?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l11, 3i32, host)?;
    'blk_4: {
        if s_i32_0 != 0 {
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2578i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2673i32, host)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i64_ret_void(vm, c_map, 7usize, l0, l6, l4, l5, 0i32, 8589980641i64, host)?;
            s_i32_0 = ops::i32_load(vm, 0, l10, 16u32)?;
            l16 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l16, 0u32)?;
            l17 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l16, 4u32)?;
            l18 = s_i32_0;
            l19 = 0i32;
            'blk_5: {
                'blk_6: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l19, l18) != 0 {
                        break 'blk_5;
                    }
                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l17, ops::i32_mul(l19, 4i32)), 0u32)?;
                    l20 = s_i32_0;
                    'blk_7: {
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2219i32, host)?;
                        dispatch.call_p_i32_i32_i32_i32_i32_i64_ret_void(vm, c_map, 7usize, l0, l6, l4, l5, 0i32, 8589980641i64, host)?;
                        s_i64_2 = ops::i64_load(vm, 0, l20, 0u32)?;
                        dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 8usize, l0, 209i32, s_i64_2, host)?;
                        s_i64_2 = ops::i64_load(vm, 0, l20, 8u32)?;
                        dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 8usize, l0, 209i32, s_i64_2, host)?;
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2220i32, host)?;
                    }
                    l19 = ops::i32_add(l19, 1i32);
                    continue 'blk_6;
                    break 'blk_6;
                }
            }
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2579i32, host)?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l11, 4i32, host)?;
    'blk_8: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l10, 8u32)?;
            l21 = s_i32_0;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2219i32, host)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i64_ret_void(vm, c_map, 7usize, l0, l6, l4, l5, 0i32, 8589980641i64, host)?;
            s_i64_2 = ops::i64_load(vm, 0, l21, 0u32)?;
            dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 8usize, l0, 209i32, s_i64_2, host)?;
            s_i64_2 = ops::i64_load(vm, 0, l21, 8u32)?;
            dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 8usize, l0, 209i32, s_i64_2, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2220i32, host)?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l11, 5i32, host)?;
    'blk_9: {
        if s_i32_0 != 0 {
            dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 8usize, l0, 203i32, ops::i64_extend_i32_u(l12), host)?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l11, 6i32, host)?;
    'blk_10: {
        if s_i32_0 != 0 {
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2578i32, host)?;
            s_i32_11 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l14, 0i64, host)?;
            s_i32_8 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 10usize, l1, l2, 1i32, s_i32_11, host)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 11usize, l0, l1, l2, l4, l5, l6, l7, l8, s_i32_8, host)?;
            l22 = l15;
            s_i32_0 = ops::i32_load(vm, 0, l22, 0u32)?;
            l23 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l22, 4u32)?;
            l24 = s_i32_0;
            l25 = 0i32;
            'blk_11: {
                'blk_12: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l25, l24) != 0 {
                        break 'blk_11;
                    }
                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l23, ops::i32_mul(l25, 4i32)), 0u32)?;
                    l26 = s_i32_0;
                    'blk_13: {
                        vm.enter_call()?;
                        let __call_res = Self::f_e8da4f73cede(vm, dispatch, g_map, c_map, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l26, host);
                        vm.exit_call();
                        __call_res?;
                    }
                    l25 = ops::i32_add(l25, 1i32);
                    continue 'blk_12;
                    break 'blk_12;
                }
            }
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2579i32, host)?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l11, 7i32, host)?;
    'blk_14: {
        if s_i32_0 != 0 {
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2215i32, host)?;
            s_i32_1 = ops::i32_load(vm, 0, l15, 4u32)?;
            dispatch.call_p_i32_i64_ret_void(vm, c_map, 12usize, l0, ops::i64_extend_i32_u(s_i32_1), host)?;
            l27 = 0i64;
            'blk_15: {
                'blk_16: loop {
                    vm.deduct_1(host)?;
                    s_i32_1 = ops::i32_load(vm, 0, l15, 4u32)?;
                    if ops::i32_eqz(ops::i64_lt_u(l27, ops::i64_extend_i32_u(s_i32_1))) != 0 {
                        break 'blk_15;
                    }
                    'blk_17: {
                        if ops::i64_gt_u(l27, 0i64) != 0 {
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 312i32, host)?;
                        } else {
                        }
                    }
                    s_i32_10 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l15, l27, host)?;
                    vm.enter_call()?;
                    let __call_res = Self::f_e8da4f73cede(vm, dispatch, g_map, c_map, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, s_i32_10, host);
                    vm.exit_call();
                    __call_res?;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 13usize, l27, 1i64, host)?;
                    l27 = s_i64_0;
                    continue 'blk_16;
                    break 'blk_16;
                }
            }
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2216i32, host)?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l11, 8i32, host)?;
    'blk_18: {
        if s_i32_0 != 0 {
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2547i32, host)?;
            s_i32_10 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l15, 0i64, host)?;
            vm.enter_call()?;
            let __call_res = Self::f_e8da4f73cede(vm, dispatch, g_map, c_map, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, s_i32_10, host);
            vm.exit_call();
            __call_res?;
            dispatch.call_p_i32_i64_ret_void(vm, c_map, 12usize, l0, ops::i64_extend_i32_u(l12), host)?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l11, 9i32, host)?;
    'blk_19: {
        if s_i32_0 != 0 {
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2548i32, host)?;
            s_i32_10 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l15, 0i64, host)?;
            vm.enter_call()?;
            let __call_res = Self::f_e8da4f73cede(vm, dispatch, g_map, c_map, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, s_i32_10, host);
            vm.exit_call();
            __call_res?;
            dispatch.call_p_i32_i64_ret_void(vm, c_map, 12usize, l0, ops::i64_extend_i32_u(l12), host)?;
            s_i32_10 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l15, 1i64, host)?;
            vm.enter_call()?;
            let __call_res = Self::f_e8da4f73cede(vm, dispatch, g_map, c_map, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, s_i32_10, host);
            vm.exit_call();
            __call_res?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l11, 10i32, host)?;
    'blk_20: {
        if s_i32_0 != 0 {
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2580i32, host)?;
            vm.deduct_1(host)?;
            s_i32_11 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l14, 0i64, host)?;
            s_i32_8 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 10usize, l1, l2, 1i32, s_i32_11, host)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 11usize, l0, l1, l2, l4, l5, l6, l7, l8, s_i32_8, host)?;
            s_i32_10 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l15, 0i64, host)?;
            vm.enter_call()?;
            let __call_res = Self::f_e8da4f73cede(vm, dispatch, g_map, c_map, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, s_i32_10, host);
            vm.exit_call();
            __call_res?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l11, 11i32, host)?;
    'blk_21: {
        if s_i32_0 != 0 {
            vm.deduct_1(host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2202i32, host)?;
            s_i32_0 = ops::i32_load(vm, 0, l14, 4u32)?;
            'blk_22: {
                if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 316i32, host)?;
                } else {
                    s_i32_11 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l14, 0i64, host)?;
                    s_i32_8 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 10usize, l1, l2, 1i32, s_i32_11, host)?;
                    dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 11usize, l0, l1, l2, l4, l5, l6, l7, l8, s_i32_8, host)?;
                }
            }
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 14usize, l0, l13, host)?;
            return Ok(());
        } else {
        }
    }
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l11, 12i32, host)?;
    'blk_23: {
        if s_i32_0 != 0 {
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2198i32, host)?;
            s_i32_11 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l14, 0i64, host)?;
            s_i32_8 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 10usize, l1, l2, 1i32, s_i32_11, host)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 11usize, l0, l1, l2, l4, l5, l6, l7, l8, s_i32_8, host)?;
            s_i32_1 = ops::i32_load(vm, 0, l10, 12u32)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 15usize, l0, s_i32_1, host)?;
            s_i32_0 = ops::i32_load(vm, 0, l15, 4u32)?;
            'blk_24: {
                if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 316i32, host)?;
                } else {
                    s_i32_10 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l15, 0i64, host)?;
                    vm.enter_call()?;
                    let __call_res = Self::f_e8da4f73cede(vm, dispatch, g_map, c_map, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, s_i32_10, host);
                    vm.exit_call();
                    __call_res?;
                }
            }
            return Ok(());
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l11, 13i32, host)?;
    'blk_25: {
        if s_i32_0 != 0 {
            s_i32_3 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l14, 0i64, host)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 10usize, l1, l2, 1i32, s_i32_3, host)?;
            l28 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l28, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, 17i32, host)?;
            'blk_26: {
                if s_i32_0 != 0 {
                    return Err(WasmTrap::Unreachable);
                } else {
                }
            }
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2199i32, host)?;
            l29 = ops::i32_ne(l12, 0i32);
            s_i32_1 = ops::i32_load(vm, 0, l10, 8u32)?;
            l30 = s_i32_1;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 16usize, 8i32, host)?;
            l31 = s_i32_1;
            ops::i32_store8(vm, 0, l31, 0u32, l29)?;
            ops::i32_store(vm, 0, l31, 4u32, l30)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 17usize, l0, l31, host)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 11usize, l0, l1, l2, l4, l5, l6, l7, l8, l28, host)?;
            s_i32_1 = ops::i32_load(vm, 0, l10, 12u32)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 15usize, l0, s_i32_1, host)?;
            s_i32_10 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l15, 0i64, host)?;
            vm.enter_call()?;
            let __call_res = Self::f_e8da4f73cede(vm, dispatch, g_map, c_map, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, s_i32_10, host);
            vm.exit_call();
            __call_res?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l11, 14i32, host)?;
    'blk_27: {
        if s_i32_0 != 0 {
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2201i32, host)?;
            s_i32_0 = ops::i32_load(vm, 0, l14, 4u32)?;
            'blk_28: {
                if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 316i32, host)?;
                } else {
                    s_i32_11 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l14, 0i64, host)?;
                    s_i32_8 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 10usize, l1, l2, 1i32, s_i32_11, host)?;
                    dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 11usize, l0, l1, l2, l4, l5, l6, l7, l8, s_i32_8, host)?;
                }
            }
            s_i32_1 = ops::i32_load(vm, 0, l10, 12u32)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 15usize, l0, s_i32_1, host)?;
            s_i32_10 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l15, 0i64, host)?;
            vm.enter_call()?;
            let __call_res = Self::f_e8da4f73cede(vm, dispatch, g_map, c_map, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, s_i32_10, host);
            vm.exit_call();
            __call_res?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l11, 15i32, host)?;
    'blk_29: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l10, 40u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, s_i32_0, 0i64, host)?;
            l32 = s_i32_0;
            s_i32_3 = ops::i32_load(vm, 0, l3, 4u32)?;
            s_i32_4 = ops::i32_load(vm, 0, l3, 8u32)?;
            s_i32_12 = ops::i32_load(vm, 0, l32, 12u32)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 18usize, l0, l1, l2, s_i32_3, s_i32_4, l4, l5, l6, l7, l8, l9, l32, s_i32_12, host)?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l11, 16i32, host)?;
    'blk_30: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l15, 4u32)?;
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 19usize, ops::i64_extend_i32_u(s_i32_0), host)?;
            l33 = s_i32_0;
            l34 = l15;
            s_i32_0 = ops::i32_load(vm, 0, l34, 0u32)?;
            l35 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l34, 4u32)?;
            l36 = s_i32_0;
            l37 = 0i32;
            'blk_31: {
                'blk_32: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l37, l36) != 0 {
                        break 'blk_31;
                    }
                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l35, ops::i32_mul(l37, 4i32)), 0u32)?;
                    l38 = s_i32_0;
                    'blk_33: {
                        s_i32_1 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 20usize, l1, l2, l3, l38, host)?;
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 21usize, l33, s_i32_1, host)?;
                    }
                    l37 = ops::i32_add(l37, 1i32);
                    continue 'blk_32;
                    break 'blk_32;
                }
            }
            s_i32_4 = dispatch.call_p_i32_ret_i32(vm, c_map, 22usize, l33, host)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 23usize, l1, l2, l3, l13, s_i32_4, host)?;
            l39 = s_i32_0;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2211i32, host)?;
            s_i32_0 = ops::i32_load8_u(vm, 0, l39, 0u32)?;
            'blk_34: {
                if s_i32_0 != 0 {
                    s_i32_1 = ops::i32_load(vm, 0, l13, 8u32)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 15usize, l0, s_i32_1, host)?;
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l39, 4u32)?;
                    l40 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l1, 32u32)?;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, s_i32_0, ops::i64_extend_i32_u(l40), host)?;
                    l41 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l41, 0u32)?;
                    l42 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l41, 8u32)?;
                    l43 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l41, 12u32)?;
                    l44 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l41, 16u32)?;
                    l45 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l13, 0u32)?;
                    'blk_35: {
                        if s_i32_0 != 0 {
                            s_i32_1 = ops::i32_load(vm, 0, l2, 0u32)?;
                            'blk_36: {
                                if ops::i32_ne(l42, s_i32_1) != 0 {
                                    vm.deduct_1(host)?;
                                    s_i32_2 = ops::i32_load(vm, 0, l1, 4u32)?;
                                    s_i32_2 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, s_i32_2, ops::i64_extend_i32_u(l42), host)?;
                                    s_i32_3 = ops::i32_load(vm, 0, l13, 4u32)?;
                                    dispatch.call_p_i32_i32_i32_i32_ret_void(vm, c_map, 24usize, l7, l5, s_i32_2, s_i32_3, host)?;
                                } else {
                                }
                            }
                            s_i32_1 = ops::i32_load(vm, 0, l13, 4u32)?;
                            vm.deduct_1(host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 25usize, l0, s_i32_1, host)?;
                        } else {
                            s_i32_1 = ops::i32_load(vm, 0, l2, 0u32)?;
                            'blk_37: {
                                if ops::i32_eq(l42, s_i32_1) != 0 {
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 15usize, l0, l45, host)?;
                                } else {
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l43, 0u32)?;
                                    'blk_38: {
                                        if s_i32_0 != 0 {
                                            vm.deduct_1(host)?;
                                            s_i32_2 = ops::i32_load(vm, 0, l1, 4u32)?;
                                            s_i32_2 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, s_i32_2, ops::i64_extend_i32_u(l42), host)?;
                                            s_i32_3 = ops::i32_load(vm, 0, l43, 4u32)?;
                                            dispatch.call_p_i32_i32_i32_i32_ret_void(vm, c_map, 24usize, l7, l5, s_i32_2, s_i32_3, host)?;
                                            s_i32_1 = ops::i32_load(vm, 0, l43, 4u32)?;
                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 25usize, l0, s_i32_1, host)?;
                                        } else {
                                            vm.deduct_1(host)?;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 26usize, l45, l44, host)?;
                                            'blk_39: {
                                                if s_i32_0 != 0 {
                                                    s_i32_1 = ops::i32_load(vm, 0, l13, 8u32)?;
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 15usize, l0, s_i32_1, host)?;
                                                } else {
                                                    s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
                                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, s_i32_0, ops::i64_extend_i32_u(l42), host)?;
                                                    l46 = s_i32_0;
                                                    s_i32_1 = dispatch.call_p_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 27usize, l8, 5i32, l40, l46, l45, host)?;
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 15usize, l0, s_i32_1, host)?;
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
            vm.deduct_1(host)?;
            l47 = l15;
            s_i32_0 = ops::i32_load(vm, 0, l47, 0u32)?;
            l48 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l47, 4u32)?;
            l49 = s_i32_0;
            l50 = 0i32;
            'blk_40: {
                'blk_41: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l50, l49) != 0 {
                        break 'blk_40;
                    }
                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l48, ops::i32_mul(l50, 4i32)), 0u32)?;
                    l51 = s_i32_0;
                    'blk_42: {
                        vm.enter_call()?;
                        let __call_res = Self::f_e8da4f73cede(vm, dispatch, g_map, c_map, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l51, host);
                        vm.exit_call();
                        __call_res?;
                    }
                    l50 = ops::i32_add(l50, 1i32);
                    continue 'blk_41;
                    break 'blk_41;
                }
            }
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2212i32, host)?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l11, 17i32, host)?;
    'blk_43: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l3, 4u32)?;
            l52 = s_i32_0;
            l53 = l52;
            s_i32_0 = ops::i32_load(vm, 0, l3, 8u32)?;
            l54 = s_i32_0;
            l55 = l15;
            s_i32_0 = ops::i32_load(vm, 0, l55, 0u32)?;
            l56 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l55, 4u32)?;
            l57 = s_i32_0;
            l58 = 0i32;
            'blk_44: {
                'blk_45: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l58, l57) != 0 {
                        break 'blk_44;
                    }
                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l56, ops::i32_mul(l58, 4i32)), 0u32)?;
                    l59 = s_i32_0;
                    'blk_46: {
                        s_i32_0 = ops::i32_load8_u(vm, 0, l59, 0u32)?;
                        l60 = s_i32_0;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l60, 12i32, host)?;
                        'blk_47: {
                            if s_i32_0 != 0 {
                                s_i32_0 = 1i32;
                            } else {
                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l60, 13i32, host)?;
                            }
                        }
                        'blk_48: {
                            if s_i32_0 != 0 {
                                s_i32_3 = ops::i32_load(vm, 0, l59, 24u32)?;
                                s_i32_3 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, s_i32_3, 0i64, host)?;
                                s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 10usize, l1, l2, 1i32, s_i32_3, host)?;
                                l61 = s_i32_0;
                                s_i32_1 = ops::i32_load(vm, 0, l59, 12u32)?;
                                l62 = s_i32_1;
                                l63 = l61;
                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 16usize, 8i32, host)?;
                                l64 = s_i32_1;
                                ops::i32_store(vm, 0, l64, 0u32, l62)?;
                                ops::i32_store(vm, 0, l64, 4u32, l63)?;
                                l65 = l64;
                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 16usize, 20i32, host)?;
                                l66 = s_i32_1;
                                ops::i32_store(vm, 0, l66, 0u32, ops::i32_add(l66, 16i32))?;
                                ops::i32_store(vm, 0, l66, 4u32, 1i32)?;
                                ops::i32_store(vm, 0, l66, 8u32, 1i32)?;
                                ops::i32_store(vm, 0, l66, 12u32, 1i32)?;
                                ops::i32_store(vm, 0, l66, 16u32, l65)?;
                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 28usize, l53, l66, host)?;
                                l53 = s_i32_0;
                            } else {
                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l60, 15i32, host)?;
                                'blk_49: {
                                    if s_i32_0 != 0 {
                                        s_i32_0 = ops::i32_load(vm, 0, l59, 40u32)?;
                                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, s_i32_0, 0i64, host)?;
                                        l67 = s_i32_0;
                                        s_i32_0 = ops::i32_load(vm, 0, l67, 16u32)?;
                                        s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
                                        s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 19usize, ops::i64_extend_i32_u(s_i32_0), host)?;
                                        l68 = s_i32_0;
                                        s_i32_0 = ops::i32_load(vm, 0, l67, 16u32)?;
                                        l69 = s_i32_0;
                                        s_i32_0 = ops::i32_load(vm, 0, l69, 0u32)?;
                                        l70 = s_i32_0;
                                        s_i32_0 = ops::i32_load(vm, 0, l69, 4u32)?;
                                        l71 = s_i32_0;
                                        l72 = 0i32;
                                        'blk_50: {
                                            'blk_51: loop {
                                                vm.deduct_1(host)?;
                                                if ops::i32_ge_u(l72, l71) != 0 {
                                                    break 'blk_50;
                                                }
                                                s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l70, ops::i32_mul(l72, 4i32)), 0u32)?;
                                                l73 = s_i32_0;
                                                'blk_52: {
                                                    s_i32_4 = ops::i32_load(vm, 0, l73, 0u32)?;
                                                    s_i32_1 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 10usize, l1, l2, 1i32, s_i32_4, host)?;
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 21usize, l68, s_i32_1, host)?;
                                                }
                                                l72 = ops::i32_add(l72, 1i32);
                                                continue 'blk_51;
                                                break 'blk_51;
                                            }
                                        }
                                        s_i32_1 = ops::i32_load(vm, 0, l67, 12u32)?;
                                        l74 = s_i32_1;
                                        s_i32_4 = ops::i32_load(vm, 0, l67, 8u32)?;
                                        s_i32_1 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 10usize, l1, l2, 1i32, s_i32_4, host)?;
                                        l75 = s_i32_1;
                                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 22usize, l68, host)?;
                                        l76 = s_i32_1;
                                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 16usize, 12i32, host)?;
                                        l77 = s_i32_1;
                                        ops::i32_store(vm, 0, l77, 0u32, l74)?;
                                        ops::i32_store(vm, 0, l77, 4u32, l75)?;
                                        ops::i32_store(vm, 0, l77, 8u32, l76)?;
                                        l78 = l77;
                                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 16usize, 20i32, host)?;
                                        l79 = s_i32_1;
                                        ops::i32_store(vm, 0, l79, 0u32, ops::i32_add(l79, 16i32))?;
                                        ops::i32_store(vm, 0, l79, 4u32, 1i32)?;
                                        ops::i32_store(vm, 0, l79, 8u32, 1i32)?;
                                        ops::i32_store(vm, 0, l79, 12u32, 1i32)?;
                                        ops::i32_store(vm, 0, l79, 16u32, l78)?;
                                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 28usize, l54, l79, host)?;
                                        l54 = s_i32_0;
                                    } else {
                                    }
                                }
                            }
                        }
                    }
                    l58 = ops::i32_add(l58, 1i32);
                    continue 'blk_45;
                    break 'blk_45;
                }
            }
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2213i32, host)?;
            l80 = l15;
            s_i32_0 = ops::i32_load(vm, 0, l80, 0u32)?;
            l81 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l80, 4u32)?;
            l82 = s_i32_0;
            l83 = 0i32;
            'blk_53: {
                'blk_54: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_ge_u(l83, l82) != 0 {
                        break 'blk_53;
                    }
                    s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l81, ops::i32_mul(l83, 4i32)), 0u32)?;
                    l84 = s_i32_0;
                    'blk_55: {
                        s_i32_0 = ops::i32_load8_u(vm, 0, l84, 0u32)?;
                        l85 = s_i32_0;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l85, 15i32, host)?;
                        'blk_56: {
                            if s_i32_0 != 0 {
                                s_i32_0 = l53;
                            } else {
                                s_i32_0 = l52;
                            }
                        }
                        l86 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l3, 0u32)?;
                        l87 = s_i32_0;
                        l88 = l86;
                        l89 = l54;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 16usize, 12i32, host)?;
                        l90 = s_i32_0;
                        ops::i32_store(vm, 0, l90, 0u32, l87)?;
                        ops::i32_store(vm, 0, l90, 4u32, l88)?;
                        ops::i32_store(vm, 0, l90, 8u32, l89)?;
                        l91 = l90;
                        vm.enter_call()?;
                        let __call_res = Self::f_e8da4f73cede(vm, dispatch, g_map, c_map, l0, l1, l2, l91, l4, l5, l6, l7, l8, l9, l84, host);
                        vm.exit_call();
                        __call_res?;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l85, 12i32, host)?;
                        'blk_57: {
                            if s_i32_0 != 0 {
                                s_i32_0 = 1i32;
                            } else {
                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l85, 13i32, host)?;
                            }
                        }
                        'blk_58: {
                            if s_i32_0 != 0 {
                                s_i32_3 = ops::i32_load(vm, 0, l84, 24u32)?;
                                s_i32_3 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, s_i32_3, 0i64, host)?;
                                s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 10usize, l1, l2, 1i32, s_i32_3, host)?;
                                l92 = s_i32_0;
                                s_i32_1 = ops::i32_load(vm, 0, l84, 12u32)?;
                                l93 = s_i32_1;
                                l94 = l92;
                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 16usize, 8i32, host)?;
                                l95 = s_i32_1;
                                ops::i32_store(vm, 0, l95, 0u32, l93)?;
                                ops::i32_store(vm, 0, l95, 4u32, l94)?;
                                l96 = l95;
                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 16usize, 20i32, host)?;
                                l97 = s_i32_1;
                                ops::i32_store(vm, 0, l97, 0u32, ops::i32_add(l97, 16i32))?;
                                ops::i32_store(vm, 0, l97, 4u32, 1i32)?;
                                ops::i32_store(vm, 0, l97, 8u32, 1i32)?;
                                ops::i32_store(vm, 0, l97, 12u32, 1i32)?;
                                ops::i32_store(vm, 0, l97, 16u32, l96)?;
                                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 28usize, l52, l97, host)?;
                                l52 = s_i32_0;
                            } else {
                            }
                        }
                    }
                    l83 = ops::i32_add(l83, 1i32);
                    continue 'blk_54;
                    break 'blk_54;
                }
            }
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2214i32, host)?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l11, 18i32, host)?;
    'blk_59: {
        if s_i32_0 != 0 {
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2448i32, host)?;
            s_i32_10 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l15, 0i64, host)?;
            vm.enter_call()?;
            let __call_res = Self::f_e8da4f73cede(vm, dispatch, g_map, c_map, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, s_i32_10, host);
            vm.exit_call();
            __call_res?;
            vm.deduct_1(host)?;
            s_i32_10 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l15, 1i64, host)?;
            vm.enter_call()?;
            let __call_res = Self::f_e8da4f73cede(vm, dispatch, g_map, c_map, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, s_i32_10, host);
            vm.exit_call();
            __call_res?;
            s_i32_10 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l15, 2i64, host)?;
            vm.enter_call()?;
            let __call_res = Self::f_e8da4f73cede(vm, dispatch, g_map, c_map, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, s_i32_10, host);
            vm.exit_call();
            __call_res?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l11, 19i32, host)?;
    'blk_60: {
        if s_i32_0 != 0 {
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2449i32, host)?;
            vm.deduct_1(host)?;
            s_i32_10 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l15, 0i64, host)?;
            vm.enter_call()?;
            let __call_res = Self::f_e8da4f73cede(vm, dispatch, g_map, c_map, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, s_i32_10, host);
            vm.exit_call();
            __call_res?;
            s_i32_10 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l15, 1i64, host)?;
            vm.enter_call()?;
            let __call_res = Self::f_e8da4f73cede(vm, dispatch, g_map, c_map, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, s_i32_10, host);
            vm.exit_call();
            __call_res?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l11, 20i32, host)?;
    'blk_61: {
        if s_i32_0 != 0 {
            s_i32_3 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l14, 0i64, host)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 10usize, l1, l2, 1i32, s_i32_3, host)?;
            l98 = s_i32_0;
            vm.deduct_1(host)?;
            s_i32_0 = ops::i32_load(vm, 0, l10, 12u32)?;
            l99 = s_i32_0;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2450i32, host)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 11usize, l0, l1, l2, l4, l5, l6, l7, l8, l98, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 15usize, l0, l99, host)?;
            s_i32_10 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l15, 0i64, host)?;
            vm.enter_call()?;
            let __call_res = Self::f_e8da4f73cede(vm, dispatch, g_map, c_map, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, s_i32_10, host);
            vm.exit_call();
            __call_res?;
            s_i32_0 = ops::i32_load(vm, 0, l3, 4u32)?;
            l100 = l99;
            l101 = l98;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 16usize, 8i32, host)?;
            l102 = s_i32_1;
            ops::i32_store(vm, 0, l102, 0u32, l100)?;
            ops::i32_store(vm, 0, l102, 4u32, l101)?;
            l103 = l102;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 16usize, 20i32, host)?;
            l104 = s_i32_1;
            ops::i32_store(vm, 0, l104, 0u32, ops::i32_add(l104, 16i32))?;
            ops::i32_store(vm, 0, l104, 4u32, 1i32)?;
            ops::i32_store(vm, 0, l104, 8u32, 1i32)?;
            ops::i32_store(vm, 0, l104, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l104, 16u32, l103)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 28usize, s_i32_0, l104, host)?;
            l105 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l3, 0u32)?;
            l106 = s_i32_0;
            l107 = l105;
            s_i32_0 = ops::i32_load(vm, 0, l3, 8u32)?;
            l108 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 16usize, 12i32, host)?;
            l109 = s_i32_0;
            ops::i32_store(vm, 0, l109, 0u32, l106)?;
            ops::i32_store(vm, 0, l109, 4u32, l107)?;
            ops::i32_store(vm, 0, l109, 8u32, l108)?;
            l110 = l109;
            s_i32_10 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l15, 1i64, host)?;
            vm.enter_call()?;
            let __call_res = Self::f_e8da4f73cede(vm, dispatch, g_map, c_map, l0, l1, l2, l110, l4, l5, l6, l7, l8, l9, s_i32_10, host);
            vm.exit_call();
            __call_res?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l11, 21i32, host)?;
    'blk_62: {
        if s_i32_0 != 0 {
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2451i32, host)?;
            return Ok(());
        } else {
        }
    }
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l11, 22i32, host)?;
    'blk_63: {
        if s_i32_0 != 0 {
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2452i32, host)?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l11, 23i32, host)?;
    'blk_64: {
        if s_i32_0 != 0 {
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2453i32, host)?;
            s_i32_0 = ops::i32_load(vm, 0, l15, 4u32)?;
            'blk_65: {
                if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 316i32, host)?;
                } else {
                    s_i32_10 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l15, 0i64, host)?;
                    vm.enter_call()?;
                    let __call_res = Self::f_e8da4f73cede(vm, dispatch, g_map, c_map, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, s_i32_10, host);
                    vm.exit_call();
                    __call_res?;
                }
            }
            return Ok(());
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l11, 24i32, host)?;
    'blk_66: {
        if s_i32_0 != 0 {
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2455i32, host)?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l11, 25i32, host)?;
    'blk_67: {
        if s_i32_0 != 0 {
            s_i32_11 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l15, 0i64, host)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 29usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l12, s_i32_11, host)?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l11, 26i32, host)?;
    'blk_68: {
        if s_i32_0 != 0 {
            s_i32_11 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l15, 0i64, host)?;
            s_i32_12 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l15, 1i64, host)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 30usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l12, s_i32_11, s_i32_12, host)?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l11, 27i32, host)?;
    'blk_69: {
        if s_i32_0 != 0 {
            s_i32_11 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l15, 0i64, host)?;
            s_i32_12 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l15, 1i64, host)?;
            s_i32_13 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l15, 2i64, host)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 31usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l12, s_i32_11, s_i32_12, s_i32_13, host)?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l11, 28i32, host)?;
    'blk_70: {
        if s_i32_0 != 0 {
            s_i32_10 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l15, 0i64, host)?;
            s_i32_14 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l14, 0i64, host)?;
            s_i32_11 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 10usize, l1, l2, 1i32, s_i32_14, host)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 32usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, s_i32_10, s_i32_11, host)?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l11, 29i32, host)?;
    'blk_71: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 33usize, l1, l2, 1i32, l13, host)?;
            l111 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l111, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 34usize, s_i32_0, 22i32, host)?;
            'blk_72: {
                if s_i32_0 != 0 {
                    return Err(WasmTrap::Unreachable);
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l111, 4u32)?;
            l112 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l1, 16u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, s_i32_0, ops::i64_extend_i32_u(l112), host)?;
            l113 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l113, 16u32)?;
            l114 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l10, 32u32)?;
            l115 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l114, 4u32)?;
            l116 = ops::i64_extend_i32_u(s_i32_0);
            s_i32_0 = ops::i32_load(vm, 0, l115, 4u32)?;
            'blk_73: {
                if ops::i64_ne(ops::i64_extend_i32_u(s_i32_0), l116) != 0 {
                    return Err(WasmTrap::Unreachable);
                } else {
                }
            }
            l117 = 0i64;
            'blk_74: {
                'blk_75: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_eqz(ops::i64_lt_u(l117, l116)) != 0 {
                        break 'blk_74;
                    }
                    l118 = 0i64;
                    'blk_76: {
                        'blk_77: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_eqz(ops::i64_lt_u(l118, l117)) != 0 {
                                break 'blk_76;
                            }
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l115, l118, host)?;
                            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 0u32)?;
                            s_i32_1 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l115, l117, host)?;
                            s_i32_1 = ops::i32_load(vm, 0, s_i32_1, 0u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 26usize, s_i32_0, s_i32_1, host)?;
                            'blk_78: {
                                if s_i32_0 != 0 {
                                    return Err(WasmTrap::Unreachable);
                                } else {
                                }
                            }
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 13usize, l118, 1i64, host)?;
                            l118 = s_i64_0;
                            continue 'blk_77;
                            break 'blk_77;
                        }
                    }
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 13usize, l117, 1i64, host)?;
                    l117 = s_i64_0;
                    continue 'blk_75;
                    break 'blk_75;
                }
            }
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 35usize, l116, host)?;
            l119 = s_i32_0;
            l120 = 1i32;
            l121 = 0i64;
            'blk_79: {
                'blk_80: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_eqz(ops::i64_lt_u(l121, l116)) != 0 {
                        break 'blk_79;
                    }
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l114, l121, host)?;
                    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 0u32)?;
                    l122 = s_i32_0;
                    l123 = 0i32;
                    l124 = 0i64;
                    l125 = 0i64;
                    'blk_81: {
                        'blk_82: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_eqz(ops::i64_lt_u(l125, l116)) != 0 {
                                break 'blk_81;
                            }
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l115, l125, host)?;
                            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 0u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 26usize, s_i32_0, l122, host)?;
                            'blk_83: {
                                if s_i32_0 != 0 {
                                    l123 = 1i32;
                                    l124 = l125;
                                } else {
                                }
                            }
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 13usize, l125, 1i64, host)?;
                            l125 = s_i64_0;
                            continue 'blk_82;
                            break 'blk_82;
                        }
                    }
                    'blk_84: {
                        if ops::i32_eqz(l123) != 0 {
                            return Err(WasmTrap::Unreachable);
                        } else {
                        }
                    }
                    'blk_85: {
                        if ops::i64_ne(l124, l121) != 0 {
                            l120 = 0i32;
                        } else {
                        }
                    }
                    dispatch.call_p_i32_i64_ret_void(vm, c_map, 36usize, l119, l124, host)?;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 13usize, l121, 1i64, host)?;
                    l121 = s_i64_0;
                    continue 'blk_80;
                    break 'blk_80;
                }
            }
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 22usize, l119, host)?;
            l126 = s_i32_0;
            'blk_86: {
                if l120 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 37usize, l10, host)?;
                }
            }
            'blk_87: {
                if s_i32_0 != 0 {
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2219i32, host)?;
                    dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 38usize, l0, l1, l2, l5, l7, l8, 1i32, l112, host)?;
                    l127 = 0i64;
                    'blk_88: {
                        'blk_89: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_eqz(ops::i64_lt_u(l127, l116)) != 0 {
                                break 'blk_88;
                            }
                            s_i64_11 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 39usize, l126, l127, host)?;
                            s_i32_10 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l115, s_i64_11, host)?;
                            s_i32_10 = ops::i32_load(vm, 0, s_i32_10, 4u32)?;
                            vm.enter_call()?;
                            let __call_res = Self::f_e8da4f73cede(vm, dispatch, g_map, c_map, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, s_i32_10, host);
                            vm.exit_call();
                            __call_res?;
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 13usize, l127, 1i64, host)?;
                            l127 = s_i64_0;
                            continue 'blk_89;
                            break 'blk_89;
                        }
                    }
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2220i32, host)?;
                    return Ok(());
                } else {
                    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 19usize, l116, host)?;
                    l128 = s_i32_0;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2213i32, host)?;
                    l129 = 0i64;
                    'blk_90: {
                        'blk_91: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_eqz(ops::i64_lt_u(l129, l116)) != 0 {
                                break 'blk_90;
                            }
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l115, l129, host)?;
                            l130 = s_i32_0;
                            s_i32_1 = ops::i32_load(vm, 0, l130, 0u32)?;
                            s_i64_0 = dispatch.call_p_i32_i32_ret_i64(vm, c_map, 40usize, l113, s_i32_1, host)?;
                            l131 = s_i64_0;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l114, l131, host)?;
                            s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
                            l132 = s_i32_0;
                            s_i32_3 = ops::i32_load(vm, 0, l130, 4u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 20usize, l1, l2, l3, s_i32_3, host)?;
                            l133 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l133, 0u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, 1i32, host)?;
                            'blk_92: {
                                if s_i32_0 != 0 {
                                    s_i32_10 = ops::i32_load(vm, 0, l130, 4u32)?;
                                    vm.enter_call()?;
                                    let __call_res = Self::f_e8da4f73cede(vm, dispatch, g_map, c_map, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, s_i32_10, host);
                                    vm.exit_call();
                                    __call_res?;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2214i32, host)?;
                                    return Ok(());
                                } else {
                                }
                            }
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 41usize, l9, host)?;
                            l134 = s_i32_0;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 21usize, l128, l134, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2199i32, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 316i32, host)?;
                            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 11usize, l0, l1, l2, l4, l5, l6, l7, l8, l132, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 15usize, l0, l134, host)?;
                            s_i32_10 = ops::i32_load(vm, 0, l130, 4u32)?;
                            vm.enter_call()?;
                            let __call_res = Self::f_e8da4f73cede(vm, dispatch, g_map, c_map, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, s_i32_10, host);
                            vm.exit_call();
                            __call_res?;
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 13usize, l129, 1i64, host)?;
                            l129 = s_i64_0;
                            continue 'blk_91;
                            break 'blk_91;
                        }
                    }
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 22usize, l128, host)?;
                    l135 = s_i32_0;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2219i32, host)?;
                    dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 38usize, l0, l1, l2, l5, l7, l8, 1i32, l112, host)?;
                    l136 = 0i64;
                    'blk_93: {
                        'blk_94: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_eqz(ops::i64_lt_u(l136, l116)) != 0 {
                                break 'blk_93;
                            }
                            s_i64_2 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 39usize, l126, l136, host)?;
                            s_i32_1 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l135, s_i64_2, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 42usize, l0, s_i32_1, host)?;
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 13usize, l136, 1i64, host)?;
                            l136 = s_i64_0;
                            continue 'blk_94;
                            break 'blk_94;
                        }
                    }
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2220i32, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2214i32, host)?;
                    return Ok(());
                }
            }
            return Err(WasmTrap::Unreachable);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l11, 30i32, host)?;
    'blk_95: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l15, 0i64, host)?;
            l137 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 20usize, l1, l2, l3, l137, host)?;
            l138 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l138, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, 1i32, host)?;
            'blk_96: {
                if s_i32_0 != 0 {
                    vm.deduct_1(host)?;
                    vm.enter_call()?;
                    let __call_res = Self::f_e8da4f73cede(vm, dispatch, g_map, c_map, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l137, host);
                    vm.exit_call();
                    __call_res?;
                    return Ok(());
                } else {
                }
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, l138, 0u32)?;
            vm.deduct_1(host)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 34usize, s_i32_0, 22i32, host)?;
            'blk_97: {
                if s_i32_0 != 0 {
                    return Err(WasmTrap::Unreachable);
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l1, 16u32)?;
            s_i32_1 = ops::i32_load(vm, 0, l138, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, s_i32_0, ops::i64_extend_i32_u(s_i32_1), host)?;
            l139 = s_i32_0;
            s_i32_1 = ops::i32_load(vm, 0, l10, 12u32)?;
            s_i64_0 = dispatch.call_p_i32_i32_ret_i64(vm, c_map, 40usize, l139, s_i32_1, host)?;
            l140 = s_i64_0;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2547i32, host)?;
            vm.enter_call()?;
            let __call_res = Self::f_e8da4f73cede(vm, dispatch, g_map, c_map, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l137, host);
            vm.exit_call();
            __call_res?;
            dispatch.call_p_i32_i64_ret_void(vm, c_map, 12usize, l0, l140, host)?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l11, 31i32, host)?;
    'blk_98: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l15, 0i64, host)?;
            l141 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 20usize, l1, l2, l3, l141, host)?;
            l142 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l142, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, 1i32, host)?;
            vm.deduct_1(host)?;
            'blk_99: {
                if s_i32_0 != 0 {
                    vm.enter_call()?;
                    let __call_res = Self::f_e8da4f73cede(vm, dispatch, g_map, c_map, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l141, host);
                    vm.exit_call();
                    __call_res?;
                    return Ok(());
                } else {
                }
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, l142, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 34usize, s_i32_0, 22i32, host)?;
            'blk_100: {
                if s_i32_0 != 0 {
                    return Err(WasmTrap::Unreachable);
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l1, 16u32)?;
            s_i32_1 = ops::i32_load(vm, 0, l142, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, s_i32_0, ops::i64_extend_i32_u(s_i32_1), host)?;
            l143 = s_i32_0;
            s_i32_1 = ops::i32_load(vm, 0, l10, 12u32)?;
            s_i64_0 = dispatch.call_p_i32_i32_ret_i64(vm, c_map, 40usize, l143, s_i32_1, host)?;
            l144 = s_i64_0;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2548i32, host)?;
            vm.enter_call()?;
            let __call_res = Self::f_e8da4f73cede(vm, dispatch, g_map, c_map, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l141, host);
            vm.exit_call();
            __call_res?;
            dispatch.call_p_i32_i64_ret_void(vm, c_map, 12usize, l0, l144, host)?;
            s_i32_10 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l15, 1i64, host)?;
            vm.enter_call()?;
            let __call_res = Self::f_e8da4f73cede(vm, dispatch, g_map, c_map, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, s_i32_10, host);
            vm.exit_call();
            __call_res?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l11, 32i32, host)?;
    'blk_101: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 33usize, l1, l2, 1i32, l13, host)?;
            l145 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l145, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 34usize, s_i32_0, 24i32, host)?;
            vm.deduct_1(host)?;
            'blk_102: {
                if s_i32_0 != 0 {
                    return Err(WasmTrap::Unreachable);
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l145, 4u32)?;
            l146 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l1, 24u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, s_i32_0, ops::i64_extend_i32_u(l146), host)?;
            l147 = s_i32_0;
            s_i32_1 = ops::i32_load(vm, 0, l10, 12u32)?;
            s_i64_0 = dispatch.call_p_i32_i32_ret_i64(vm, c_map, 43usize, l147, s_i32_1, host)?;
            l148 = s_i64_0;
            s_i32_0 = ops::i32_load(vm, 0, l147, 16u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, s_i32_0, l148, host)?;
            l149 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l149, 4u32)?;
            'blk_103: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l15, 4u32)?;
                    'blk_104: {
                        if ops::i64_ne(ops::i64_extend_i32_u(s_i32_0), 1i64) != 0 {
                            return Err(WasmTrap::Unreachable);
                        } else {
                        }
                    }
                    s_i32_3 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l15, 0i64, host)?;
                    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 20usize, l1, l2, l3, s_i32_3, host)?;
                    l150 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l150, 0u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, 1i32, host)?;
                    'blk_105: {
                        if s_i32_0 != 0 {
                            s_i32_10 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l15, 0i64, host)?;
                            vm.enter_call()?;
                            let __call_res = Self::f_e8da4f73cede(vm, dispatch, g_map, c_map, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, s_i32_10, host);
                            vm.exit_call();
                            __call_res?;
                            return Ok(());
                        } else {
                        }
                    }
                    s_i32_1 = ops::i32_load(vm, 0, l149, 8u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 44usize, l150, s_i32_1, host)?;
                    'blk_106: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            return Err(WasmTrap::Unreachable);
                        } else {
                        }
                    }
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l15, 4u32)?;
                    'blk_107: {
                        if ops::i64_ne(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                            return Err(WasmTrap::Unreachable);
                        } else {
                        }
                    }
                }
            }
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2219i32, host)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 38usize, l0, l1, l2, l5, l7, l8, 3i32, l146, host)?;
            dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 8usize, l0, 207i32, l148, host)?;
            s_i32_0 = ops::i32_load(vm, 0, l147, 20u32)?;
            l151 = s_i32_0;
            l152 = 0i64;
            'blk_108: {
                'blk_109: loop {
                    vm.deduct_1(host)?;
                    s_i32_1 = ops::i32_load(vm, 0, l151, 4u32)?;
                    if ops::i32_eqz(ops::i64_lt_u(l152, ops::i64_extend_i32_u(s_i32_1))) != 0 {
                        break 'blk_108;
                    }
                    s_i32_0 = ops::i32_load8_u(vm, 0, l149, 4u32)?;
                    'blk_110: {
                        if s_i32_0 != 0 {
                            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 45usize, l152, host)?;
                            s_i32_1 = ops::i32_load(vm, 0, l149, 12u32)?;
                            s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    'blk_111: {
                        if s_i32_0 != 0 {
                            s_i32_10 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l15, 0i64, host)?;
                            vm.enter_call()?;
                            let __call_res = Self::f_e8da4f73cede(vm, dispatch, g_map, c_map, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, s_i32_10, host);
                            vm.exit_call();
                            __call_res?;
                        } else {
                            s_i32_8 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l151, l152, host)?;
                            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 46usize, l0, l1, l2, l4, l5, l6, l7, l8, s_i32_8, host)?;
                        }
                    }
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 13usize, l152, 1i64, host)?;
                    l152 = s_i64_0;
                    continue 'blk_109;
                    break 'blk_109;
                }
            }
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2220i32, host)?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l11, 33i32, host)?;
    'blk_112: {
        if s_i32_0 != 0 {
            s_i32_3 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l14, 0i64, host)?;
            vm.deduct_1(host)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 10usize, l1, l2, 1i32, s_i32_3, host)?;
            l153 = s_i32_0;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2215i32, host)?;
            dispatch.call_p_i32_i64_ret_void(vm, c_map, 12usize, l0, 2i64, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l0, 0i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 312i32, host)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 46usize, l0, l1, l2, l4, l5, l6, l7, l8, l153, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2216i32, host)?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l11, 34i32, host)?;
    'blk_113: {
        if s_i32_0 != 0 {
            vm.deduct_1(host)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l15, 0i64, host)?;
            l154 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 20usize, l1, l2, l3, l154, host)?;
            l155 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l155, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, 1i32, host)?;
            'blk_114: {
                if s_i32_0 != 0 {
                    vm.enter_call()?;
                    let __call_res = Self::f_e8da4f73cede(vm, dispatch, g_map, c_map, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l154, host);
                    vm.exit_call();
                    __call_res?;
                    return Ok(());
                } else {
                }
            }
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2215i32, host)?;
            dispatch.call_p_i32_i64_ret_void(vm, c_map, 12usize, l0, 2i64, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l0, 1i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 312i32, host)?;
            vm.enter_call()?;
            let __call_res = Self::f_e8da4f73cede(vm, dispatch, g_map, c_map, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l154, host);
            vm.exit_call();
            __call_res?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2216i32, host)?;
            return Ok(());
        } else {
        }
    }
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l11, 35i32, host)?;
    'blk_115: {
        if s_i32_0 != 0 {
            s_i32_3 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l14, 0i64, host)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 10usize, l1, l2, 1i32, s_i32_3, host)?;
            l156 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l15, 0i64, host)?;
            l157 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 20usize, l1, l2, l3, l157, host)?;
            l158 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l158, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, 1i32, host)?;
            'blk_116: {
                if s_i32_0 != 0 {
                    vm.enter_call()?;
                    let __call_res = Self::f_e8da4f73cede(vm, dispatch, g_map, c_map, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l157, host);
                    vm.exit_call();
                    __call_res?;
                    return Ok(());
                } else {
                }
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, l156, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, 0i32, host)?;
            'blk_117: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load8_u(vm, 0, l157, 0u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, 24i32, host)?;
                    'blk_118: {
                        if s_i32_0 != 0 {
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2215i32, host)?;
                            dispatch.call_p_i32_i64_ret_void(vm, c_map, 12usize, l0, 2i64, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l0, 1i32, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 312i32, host)?;
                            dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 8usize, l0, 203i32, 0i64, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2216i32, host)?;
                        } else {
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2213i32, host)?;
                            vm.enter_call()?;
                            let __call_res = Self::f_e8da4f73cede(vm, dispatch, g_map, c_map, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l157, host);
                            vm.exit_call();
                            __call_res?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2215i32, host)?;
                            dispatch.call_p_i32_i64_ret_void(vm, c_map, 12usize, l0, 2i64, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l0, 1i32, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 312i32, host)?;
                            dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 8usize, l0, 203i32, 0i64, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2216i32, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2214i32, host)?;
                        }
                    }
                } else {
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2215i32, host)?;
                    dispatch.call_p_i32_i64_ret_void(vm, c_map, 12usize, l0, 3i64, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l0, 1i32, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 312i32, host)?;
                    vm.enter_call()?;
                    let __call_res = Self::f_e8da4f73cede(vm, dispatch, g_map, c_map, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l157, host);
                    vm.exit_call();
                    __call_res?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 312i32, host)?;
                    dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 8usize, l0, 203i32, 0i64, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2216i32, host)?;
                }
            }
            return Ok(());
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l11, 36i32, host)?;
    'blk_119: {
        if s_i32_0 != 0 {
            s_i32_3 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l14, 0i64, host)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 10usize, l1, l2, 1i32, s_i32_3, host)?;
            l159 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l15, 0i64, host)?;
            l160 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 20usize, l1, l2, l3, l160, host)?;
            l161 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l161, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, 1i32, host)?;
            'blk_120: {
                if s_i32_0 != 0 {
                    vm.enter_call()?;
                    let __call_res = Self::f_e8da4f73cede(vm, dispatch, g_map, c_map, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l160, host);
                    vm.exit_call();
                    __call_res?;
                    return Ok(());
                } else {
                }
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, l159, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, 0i32, host)?;
            'blk_121: {
                if s_i32_0 != 0 {
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2215i32, host)?;
                    dispatch.call_p_i32_i64_ret_void(vm, c_map, 12usize, l0, 2i64, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l0, 0i32, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 312i32, host)?;
                    vm.enter_call()?;
                    let __call_res = Self::f_e8da4f73cede(vm, dispatch, g_map, c_map, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l160, host);
                    vm.exit_call();
                    __call_res?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2216i32, host)?;
                } else {
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2215i32, host)?;
                    dispatch.call_p_i32_i64_ret_void(vm, c_map, 12usize, l0, 3i64, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l0, 0i32, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 312i32, host)?;
                    dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 46usize, l0, l1, l2, l4, l5, l6, l7, l8, l159, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 312i32, host)?;
                    vm.enter_call()?;
                    let __call_res = Self::f_e8da4f73cede(vm, dispatch, g_map, c_map, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l160, host);
                    vm.exit_call();
                    __call_res?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2216i32, host)?;
                }
            }
            return Ok(());
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l11, 37i32, host)?;
    'blk_122: {
        if s_i32_0 != 0 {
            s_i32_3 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l14, 0i64, host)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 10usize, l1, l2, 1i32, s_i32_3, host)?;
            l162 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l162, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 34usize, s_i32_0, 23i32, host)?;
            'blk_123: {
                if s_i32_0 != 0 {
                    return Err(WasmTrap::Unreachable);
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l1, 20u32)?;
            s_i32_1 = ops::i32_load(vm, 0, l162, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, s_i32_0, ops::i64_extend_i32_u(s_i32_1), host)?;
            l163 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l163, 5u32)?;
            'blk_124: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l163, 0u32)?;
                    s_i32_1 = ops::i32_load(vm, 0, l2, 0u32)?;
                    s_i32_0 = ops::i32_ne(s_i32_0, s_i32_1);
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_125: {
                if s_i32_0 != 0 {
                    return Err(WasmTrap::Unreachable);
                } else {
                }
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l15, 0i64, host)?;
            l164 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 20usize, l1, l2, l3, l164, host)?;
            l165 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l165, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, 1i32, host)?;
            'blk_126: {
                if s_i32_0 != 0 {
                    vm.enter_call()?;
                    let __call_res = Self::f_e8da4f73cede(vm, dispatch, g_map, c_map, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l164, host);
                    vm.exit_call();
                    __call_res?;
                    return Ok(());
                } else {
                }
            }
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2219i32, host)?;
            s_i32_7 = ops::i32_load(vm, 0, l162, 4u32)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 38usize, l0, l1, l2, l5, l7, l8, 2i32, s_i32_7, host)?;
            vm.deduct_1(host)?;
            vm.enter_call()?;
            let __call_res = Self::f_e8da4f73cede(vm, dispatch, g_map, c_map, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l164, host);
            vm.exit_call();
            __call_res?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2220i32, host)?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l11, 38i32, host)?;
    'blk_127: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l15, 0i64, host)?;
            l166 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 20usize, l1, l2, l3, l166, host)?;
            l167 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l167, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, 1i32, host)?;
            'blk_128: {
                if s_i32_0 != 0 {
                    vm.enter_call()?;
                    let __call_res = Self::f_e8da4f73cede(vm, dispatch, g_map, c_map, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l166, host);
                    vm.exit_call();
                    __call_res?;
                    return Ok(());
                } else {
                }
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, l167, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 34usize, s_i32_0, 23i32, host)?;
            'blk_129: {
                if s_i32_0 != 0 {
                    return Err(WasmTrap::Unreachable);
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l1, 20u32)?;
            s_i32_1 = ops::i32_load(vm, 0, l167, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, s_i32_0, ops::i64_extend_i32_u(s_i32_1), host)?;
            l168 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l168, 5u32)?;
            'blk_130: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l168, 0u32)?;
                    s_i32_1 = ops::i32_load(vm, 0, l2, 0u32)?;
                    s_i32_0 = ops::i32_ne(s_i32_0, s_i32_1);
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_131: {
                if s_i32_0 != 0 {
                    return Err(WasmTrap::Unreachable);
                } else {
                }
            }
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2547i32, host)?;
            vm.enter_call()?;
            let __call_res = Self::f_e8da4f73cede(vm, dispatch, g_map, c_map, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l166, host);
            vm.exit_call();
            __call_res?;
            dispatch.call_p_i32_i64_ret_void(vm, c_map, 12usize, l0, 0i64, host)?;
            return Ok(());
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l11, 39i32, host)?;
    'blk_132: {
        if s_i32_0 != 0 {
            vm.deduct_1(host)?;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l15, 0i64, host)?;
            l169 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 20usize, l1, l2, l3, l169, host)?;
            l170 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l170, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, 1i32, host)?;
            'blk_133: {
                if s_i32_0 != 0 {
                    vm.enter_call()?;
                    let __call_res = Self::f_e8da4f73cede(vm, dispatch, g_map, c_map, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l169, host);
                    vm.exit_call();
                    __call_res?;
                    return Ok(());
                } else {
                }
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, l170, 0u32)?;
            l171 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 47usize, l1, l170, host)?;
            l172 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l10, 36u32)?;
            l173 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l173, 4u32)?;
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 35usize, ops::i64_extend_i32_u(s_i32_0), host)?;
            l174 = s_i32_0;
            l175 = 0i64;
            'blk_134: {
                'blk_135: loop {
                    vm.deduct_1(host)?;
                    s_i32_1 = ops::i32_load(vm, 0, l173, 4u32)?;
                    if ops::i32_eqz(ops::i64_lt_u(l175, ops::i64_extend_i32_u(s_i32_1))) != 0 {
                        break 'blk_134;
                    }
                    s_i32_1 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l173, l175, host)?;
                    s_i32_1 = ops::i32_load(vm, 0, s_i32_1, 0u32)?;
                    s_i64_0 = dispatch.call_p_i32_i32_ret_i64(vm, c_map, 48usize, l172, s_i32_1, host)?;
                    l176 = s_i64_0;
                    l177 = 0i64;
                    'blk_136: {
                        'blk_137: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_eqz(ops::i64_lt_u(l177, l175)) != 0 {
                                break 'blk_136;
                            }
                            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 49usize, l174, l177, host)?;
                            'blk_138: {
                                if ops::i64_eq(s_i64_0, l176) != 0 {
                                    return Err(WasmTrap::Unreachable);
                                } else {
                                }
                            }
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 13usize, l177, 1i64, host)?;
                            l177 = s_i64_0;
                            continue 'blk_137;
                            break 'blk_137;
                        }
                    }
                    dispatch.call_p_i32_i64_ret_void(vm, c_map, 36usize, l174, l176, host)?;
                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 13usize, l175, 1i64, host)?;
                    l175 = s_i64_0;
                    continue 'blk_135;
                    break 'blk_135;
                }
            }
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 22usize, l174, host)?;
            l178 = s_i32_0;
            'blk_139: {
                if ops::i32_eq(l12, 1i32) != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l173, 4u32)?;
                    s_i32_1 = ops::i32_load(vm, 0, l172, 4u32)?;
                    'blk_140: {
                        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), ops::i64_extend_i32_u(s_i32_1)) != 0 {
                            return Err(WasmTrap::Unreachable);
                        } else {
                        }
                    }
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l173, 4u32)?;
                    s_i32_1 = ops::i32_load(vm, 0, l172, 4u32)?;
                    'blk_141: {
                        if ops::i64_ne(ops::i64_extend_i32_u(s_i32_0), ops::i64_extend_i32_u(s_i32_1)) != 0 {
                            return Err(WasmTrap::Unreachable);
                        } else {
                        }
                    }
                }
            }
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 41usize, l9, host)?;
            l179 = s_i32_0;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2213i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2199i32, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 316i32, host)?;
            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 11usize, l0, l1, l2, l4, l5, l6, l7, l8, l170, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 15usize, l0, l179, host)?;
            vm.enter_call()?;
            let __call_res = Self::f_e8da4f73cede(vm, dispatch, g_map, c_map, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l169, host);
            vm.exit_call();
            __call_res?;
            s_i32_0 = ops::i32_load(vm, 0, l173, 4u32)?;
            'blk_142: {
                if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                    'blk_143: {
                        if ops::i32_eq(l12, 1i32) != 0 {
                            s_i32_10 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l15, 1i64, host)?;
                            vm.enter_call()?;
                            let __call_res = Self::f_e8da4f73cede(vm, dispatch, g_map, c_map, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, s_i32_10, host);
                            vm.exit_call();
                            __call_res?;
                        } else {
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2454i32, host)?;
                        }
                    }
                } else {
                    'blk_144: {
                        if ops::i32_eq(l12, 1i32) != 0 {
                            l180 = 0i64;
                            'blk_145: {
                                'blk_146: loop {
                                    vm.deduct_1(host)?;
                                    s_i32_1 = ops::i32_load(vm, 0, l173, 4u32)?;
                                    if ops::i32_eqz(ops::i64_lt_u(l180, ops::i64_extend_i32_u(s_i32_1))) != 0 {
                                        break 'blk_145;
                                    }
                                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 39usize, l178, l180, host)?;
                                    l181 = s_i64_0;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2448i32, host)?;
                                    dispatch.call_p_i32_i32_i32_i64_ret_void(vm, c_map, 50usize, l0, l171, l179, l181, host)?;
                                    s_i32_11 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l172, l181, host)?;
                                    s_i32_12 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l173, l180, host)?;
                                    dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 51usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l179, s_i32_11, s_i32_12, host)?;
                                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 13usize, l180, 1i64, host)?;
                                    l180 = s_i64_0;
                                    continue 'blk_146;
                                    break 'blk_146;
                                }
                            }
                            s_i32_10 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l15, 1i64, host)?;
                            vm.enter_call()?;
                            let __call_res = Self::f_e8da4f73cede(vm, dispatch, g_map, c_map, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, s_i32_10, host);
                            vm.exit_call();
                            __call_res?;
                        } else {
                            s_i32_0 = ops::i32_load(vm, 0, l173, 4u32)?;
                            s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 52usize, ops::i64_extend_i32_u(s_i32_0), 1i64, host)?;
                            l182 = s_i64_0;
                            l183 = 0i64;
                            'blk_147: {
                                'blk_148: loop {
                                    vm.deduct_1(host)?;
                                    if ops::i32_eqz(ops::i64_lt_u(l183, l182)) != 0 {
                                        break 'blk_147;
                                    }
                                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 39usize, l178, l183, host)?;
                                    l184 = s_i64_0;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2448i32, host)?;
                                    dispatch.call_p_i32_i32_i32_i64_ret_void(vm, c_map, 50usize, l0, l171, l179, l184, host)?;
                                    s_i32_11 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l172, l184, host)?;
                                    s_i32_12 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l173, l183, host)?;
                                    dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 51usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l179, s_i32_11, s_i32_12, host)?;
                                    s_i64_0 = dispatch.call_p_i64_i64_ret_i64(vm, c_map, 13usize, l183, 1i64, host)?;
                                    l183 = s_i64_0;
                                    continue 'blk_148;
                                    break 'blk_148;
                                }
                            }
                            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 39usize, l178, l182, host)?;
                            l185 = s_i64_0;
                            s_i32_11 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l172, l185, host)?;
                            s_i32_12 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l173, l182, host)?;
                            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 51usize, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l179, s_i32_11, s_i32_12, host)?;
                        }
                    }
                }
            }
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2214i32, host)?;
            return Ok(());
        } else {
        }
    }
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l11, 40i32, host)?;
    'blk_149: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, l15, 0i64, host)?;
            l186 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 20usize, l1, l2, l3, l186, host)?;
            l187 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l187, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, 1i32, host)?;
            'blk_150: {
                if s_i32_0 != 0 {
                    vm.enter_call()?;
                    let __call_res = Self::f_e8da4f73cede(vm, dispatch, g_map, c_map, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l186, host);
                    vm.exit_call();
                    __call_res?;
                    return Ok(());
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l3, 0u32)?;
            l188 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 41usize, l9, host)?;
            l189 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l187, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, 19i32, host)?;
            'blk_151: {
                if s_i32_0 != 0 {
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2213i32, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2199i32, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 316i32, host)?;
                    dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 11usize, l0, l1, l2, l4, l5, l6, l7, l8, l187, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 15usize, l0, l189, host)?;
                    vm.enter_call()?;
                    let __call_res = Self::f_e8da4f73cede(vm, dispatch, g_map, c_map, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l186, host);
                    vm.exit_call();
                    __call_res?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2448i32, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2532i32, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2547i32, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 42usize, l0, l189, host)?;
                    dispatch.call_p_i32_i64_ret_void(vm, c_map, 12usize, l0, 0i64, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2453i32, host)?;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l188, 0u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, 19i32, host)?;
                    'blk_152: {
                        if s_i32_0 != 0 {
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2215i32, host)?;
                            dispatch.call_p_i32_i64_ret_void(vm, c_map, 12usize, l0, 2i64, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l0, 0i32, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 312i32, host)?;
                            s_i32_8 = ops::i32_load(vm, 0, l188, 8u32)?;
                            s_i32_8 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, s_i32_8, 0i64, host)?;
                            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 46usize, l0, l1, l2, l4, l5, l6, l7, l8, s_i32_8, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2216i32, host)?;
                        } else {
                            s_i32_0 = ops::i32_load8_u(vm, 0, l188, 0u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, 20i32, host)?;
                            'blk_153: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l188, 8u32)?;
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, s_i32_0, 0i64, host)?;
                                    l190 = s_i32_0;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2215i32, host)?;
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l190, 0u32)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, 0i32, host)?;
                                    'blk_154: {
                                        if s_i32_0 != 0 {
                                            dispatch.call_p_i32_i64_ret_void(vm, c_map, 12usize, l0, 2i64, host)?;
                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l0, 0i32, host)?;
                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 312i32, host)?;
                                            dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 8usize, l0, 203i32, 7i64, host)?;
                                        } else {
                                            dispatch.call_p_i32_i64_ret_void(vm, c_map, 12usize, l0, 3i64, host)?;
                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l0, 0i32, host)?;
                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 312i32, host)?;
                                            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 46usize, l0, l1, l2, l4, l5, l6, l7, l8, l190, host)?;
                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 312i32, host)?;
                                            dispatch.call_p_i32_i32_i64_ret_void(vm, c_map, 8usize, l0, 203i32, 7i64, host)?;
                                        }
                                    }
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2216i32, host)?;
                                } else {
                                    return Err(WasmTrap::Unreachable);
                                }
                            }
                        }
                    }
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2455i32, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2547i32, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 42usize, l0, l189, host)?;
                    dispatch.call_p_i32_i64_ret_void(vm, c_map, 12usize, l0, 1i64, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2214i32, host)?;
                    return Ok(());
                } else {
                }
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, l187, 0u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, 20i32, host)?;
            'blk_155: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load8_u(vm, 0, l188, 0u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 34usize, s_i32_0, 20i32, host)?;
                    'blk_156: {
                        if s_i32_0 != 0 {
                            return Err(WasmTrap::Unreachable);
                        } else {
                        }
                    }
                    s_i32_0 = ops::i32_load(vm, 0, l187, 8u32)?;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, s_i32_0, 0i64, host)?;
                    l191 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l188, 8u32)?;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 9usize, s_i32_0, 0i64, host)?;
                    l192 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l191, 0u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, 0i32, host)?;
                    'blk_157: {
                        if s_i32_0 != 0 {
                            s_i64_0 = 1i64;
                        } else {
                            s_i64_0 = 2i64;
                        }
                    }
                    l193 = s_i64_0;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2213i32, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2199i32, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 316i32, host)?;
                    dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 11usize, l0, l1, l2, l4, l5, l6, l7, l8, l187, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 15usize, l0, l189, host)?;
                    vm.enter_call()?;
                    let __call_res = Self::f_e8da4f73cede(vm, dispatch, g_map, c_map, l0, l1, l2, l3, l4, l5, l6, l7, l8, l9, l186, host);
                    vm.exit_call();
                    __call_res?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2448i32, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2532i32, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2547i32, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 42usize, l0, l189, host)?;
                    dispatch.call_p_i32_i64_ret_void(vm, c_map, 12usize, l0, 0i64, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2453i32, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2215i32, host)?;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l192, 0u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, s_i32_0, 0i32, host)?;
                    'blk_158: {
                        if s_i32_0 != 0 {
                            dispatch.call_p_i32_i64_ret_void(vm, c_map, 12usize, l0, 2i64, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l0, 0i32, host)?;
                            vm.deduct_1(host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 312i32, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2547i32, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 42usize, l0, l189, host)?;
                            dispatch.call_p_i32_i64_ret_void(vm, c_map, 12usize, l0, l193, host)?;
                        } else {
                            dispatch.call_p_i32_i64_ret_void(vm, c_map, 12usize, l0, 3i64, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l0, 0i32, host)?;
                            vm.deduct_1(host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 312i32, host)?;
                            dispatch.call_p_i32_i32_i32_i32_i32_i32_i32_i32_i32_ret_void(vm, c_map, 46usize, l0, l1, l2, l4, l5, l6, l7, l8, l192, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 312i32, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2547i32, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 42usize, l0, l189, host)?;
                            dispatch.call_p_i32_i64_ret_void(vm, c_map, 12usize, l0, l193, host)?;
                        }
                    }
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2216i32, host)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2455i32, host)?;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l191, 0u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 34usize, s_i32_0, 0i32, host)?;
                    'blk_159: {
                        if s_i32_0 != 0 {
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2547i32, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 42usize, l0, l189, host)?;
                            dispatch.call_p_i32_i64_ret_void(vm, c_map, 12usize, l0, 1i64, host)?;
                        } else {
                        }
                    }
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 6usize, l0, 2214i32, host)?;
                    return Ok(());
                } else {
                }
            }
            return Err(WasmTrap::Unreachable);
        } else {
        }
    }
    return Err(WasmTrap::Unreachable);
    }

}
