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

//! Generated native Rust WebAssembly substitute chunk `85899_99792_10`.
//! Do not edit by hand; regenerate via `./scripts/generate-wasm-substitutes`.

use ctb_wasm_substitute_rt::{
    SubstituteVm, WasmSubstituteHost, WasmTrap, ops,
};

/// Signature-normalized deduplicated WebAssembly functions first defined in this `.ctbnodes` chunk.
pub struct ChunkFns;

impl ChunkFns {
    #[inline(never)]
    pub fn f_c8a674d104ae(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, p3: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i32 = p2;
    let mut l3: i32 = p3;
    let mut l4: i32 = 0i32;
    let mut l5: i64 = 0i64;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i64 = 0i64;
    let mut l9: i64 = 0i64;
    let mut l10: i64 = 0i64;
    let mut l11: i32 = 0i32;
    let mut l12: i32 = 0i32;
    let mut l13: i32 = 0i32;
    let mut l14: i32 = 0i32;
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
    let mut l38: i64 = 0i64;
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
    let mut l50: i64 = 0i64;
    let mut l51: i32 = 0i32;
    let mut l52: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l3, host)?;
    l4 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l4, 4u32)?;
    l5 = ops::i64_extend_i32_u(s_i32_0);
    'blk_1: {
        if ops::i64_lt_u(l5, 3i64) != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_2 = vm.get_mapped_i32(g_map, 0usize)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l4, 0i64, s_i32_2, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
            s_i32_0 = ops::i32_ne(s_i32_0, 2240i32);
        }
    }
    'blk_2: {
        if s_i32_0 != 0 {
            l6 = l3;
            return Ok(l6);
        } else {
        }
    }
    s_i32_2 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l4, ops::i64_sub(l5, 1i64), s_i32_2, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
    'blk_3: {
        if ops::i32_ne(s_i32_0, 2241i32) != 0 {
            l7 = l3;
            return Ok(l7);
        } else {
        }
    }
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 4usize, l4, 1i64, host)?;
    l8 = s_i64_0;
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 5usize, l4, l8, host)?;
    l9 = s_i64_0;
    l10 = ops::i64_sub(l5, 1i64);
    'blk_4: {
        if ops::i64_gt_u(l9, l10) != 0 {
            l11 = l3;
            return Ok(l11);
        } else {
        }
    }
    l12 = l2;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l12, host)?;
    'blk_5: {
        if ops::i32_eqz(s_i32_0) != 0 {
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 7usize, 24i64, host)?;
            l13 = s_i32_0;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 21i32, host)?;
            l14 = s_i32_1;
            ops::i32_store(vm, 0, l14, 0u32, ops::i32_add(l14, 16i32))?;
            ops::i32_store(vm, 0, l14, 4u32, 5i32)?;
            ops::i32_store(vm, 0, l14, 8u32, 5i32)?;
            ops::i32_store(vm, 0, l14, 12u32, 1i32)?;
            ops::i32_store8(vm, 0, l14, 16u32, 95i32)?;
            ops::i32_store8(vm, 0, l14, 17u32, 95i32)?;
            ops::i32_store8(vm, 0, l14, 18u32, 100i32)?;
            ops::i32_store8(vm, 0, l14, 19u32, 99i32)?;
            ops::i32_store8(vm, 0, l14, 20u32, 95i32)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l13, l14, host)?;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l0, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l13, s_i32_1, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l13, host)?;
            l12 = s_i32_0;
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 12usize, ops::i64_add(l5, 16i64), host)?;
    l15 = s_i32_0;
    l16 = 1116315i64;
    l17 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
    l18 = s_i32_1;
    ops::i64_store(vm, 0, l18, 0u32, l16)?;
    ops::i64_store(vm, 0, l18, 8u32, l17)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 13usize, l15, l18, host)?;
    s_i32_0 = l15;
    'blk_6: {
        if l1 != 0 {
            l19 = 1114629i64;
            l20 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
            l21 = s_i32_1;
            ops::i64_store(vm, 0, l21, 0u32, l19)?;
            ops::i64_store(vm, 0, l21, 8u32, l20)?;
            s_i32_1 = l21;
        } else {
            l22 = 1114630i64;
            l23 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
            l24 = s_i32_1;
            ops::i64_store(vm, 0, l24, 0u32, l22)?;
            ops::i64_store(vm, 0, l24, 8u32, l23)?;
            s_i32_1 = l24;
        }
    }
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 13usize, s_i32_0, s_i32_1, host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, l0, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 15usize, l15, s_i32_1, host)?;
    l25 = l4;
    l26 = l8;
    l27 = l9;
    'blk_7: {
        if ops::i64_le_u(l26, l27) != 0 {
            s_i32_1 = ops::i32_load(vm, 0, l25, 4u32)?;
            s_i32_0 = ops::i64_le_u(l27, ops::i64_extend_i32_u(s_i32_1));
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_8: {
        if s_i32_0 != 0 {
            l28 = 1i32;
            s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 16usize, l25, l26, l27, host)?;
            l29 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 8i32, host)?;
            l30 = s_i32_0;
            ops::i32_store8(vm, 0, l30, 0u32, l28)?;
            ops::i32_store(vm, 0, l30, 4u32, l29)?;
            s_i32_0 = l30;
        } else {
            l31 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
            l32 = s_i32_0;
            ops::i32_store(vm, 0, l32, 0u32, ops::i32_add(l32, 16i32))?;
            ops::i32_store(vm, 0, l32, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l32, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l32, 12u32, 1i32)?;
            l33 = l32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 8i32, host)?;
            l34 = s_i32_0;
            ops::i32_store8(vm, 0, l34, 0u32, l31)?;
            ops::i32_store(vm, 0, l34, 4u32, l33)?;
            s_i32_0 = l34;
        }
    }
    l35 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l35, 0u32)?;
    'blk_9: {
        if s_i32_0 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l35, 4u32)?;
            l36 = s_i32_0;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 15usize, l15, l36, host)?;
        } else {
        }
    }
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 17usize, l12, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 15usize, l15, s_i32_1, host)?;
    l37 = l4;
    l38 = l9;
    l39 = l10;
    'blk_10: {
        if ops::i64_le_u(l38, l39) != 0 {
            s_i32_1 = ops::i32_load(vm, 0, l37, 4u32)?;
            s_i32_0 = ops::i64_le_u(l39, ops::i64_extend_i32_u(s_i32_1));
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_11: {
        if s_i32_0 != 0 {
            l40 = 1i32;
            s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 16usize, l37, l38, l39, host)?;
            l41 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 8i32, host)?;
            l42 = s_i32_0;
            ops::i32_store8(vm, 0, l42, 0u32, l40)?;
            ops::i32_store(vm, 0, l42, 4u32, l41)?;
            s_i32_0 = l42;
        } else {
            l43 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
            l44 = s_i32_0;
            ops::i32_store(vm, 0, l44, 0u32, ops::i32_add(l44, 16i32))?;
            ops::i32_store(vm, 0, l44, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l44, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l44, 12u32, 1i32)?;
            l45 = l44;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 8i32, host)?;
            l46 = s_i32_0;
            ops::i32_store8(vm, 0, l46, 0u32, l43)?;
            vm.deduct_1(host)?;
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
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 15usize, l15, l48, host)?;
        } else {
        }
    }
    vm.deduct_1(host)?;
    l49 = 1116316i64;
    l50 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, 16i32, host)?;
    l51 = s_i32_1;
    ops::i64_store(vm, 0, l51, 0u32, l49)?;
    ops::i64_store(vm, 0, l51, 8u32, l50)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 13usize, l15, l51, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 11usize, l15, host)?;
    l52 = s_i32_0;
    return Ok(l52);
    }

    #[inline(never)]
    pub fn f_ab299085f3bb(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, p2: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = p2;
    let mut l3: i32 = 0i32;
    let mut l4: i64 = 0i64;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i64 = 0i64;
    let mut l9: i64 = 0i64;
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
    let mut l20: i32 = 0i32;
    let mut l21: i32 = 0i32;
    let mut l22: i32 = 0i32;
    let mut l23: i64 = 0i64;
    let mut l24: i64 = 0i64;
    let mut l25: i32 = 0i32;
    let mut l26: i64 = 0i64;
    let mut l27: i64 = 0i64;
    let mut l28: i32 = 0i32;
    let mut l29: i32 = 0i32;
    let mut l30: i32 = 0i32;
    let mut l31: i64 = 0i64;
    let mut l32: i64 = 0i64;
    let mut l33: i32 = 0i32;
    let mut l34: i32 = 0i32;
    let mut l35: i32 = 0i32;
    let mut l36: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, 16i64, host)?;
    l3 = s_i32_0;
    l4 = l1;
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l4, l2)) != 0 {
                break 'blk_1;
            }
            s_i32_2 = vm.get_mapped_i32(g_map, 0usize)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l4, s_i32_2, host)?;
            l5 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l5, host)?;
            l6 = s_i32_0;
            'blk_3: {
                if ops::i32_eq(l6, 255i32) != 0 {
                    l4 = ops::i64_add(l4, 2i64);
                    'blk_4: {
                        if ops::i64_gt_u(l4, l2) != 0 {
                            l4 = l2;
                        } else {
                        }
                    }
                    continue 'blk_2;
                } else {
                }
            }
            'blk_5: {
                if ops::i32_eq(l6, 246i32) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = ops::i32_eq(l6, 247i32);
                }
            }
            'blk_6: {
                if s_i32_0 != 0 {
                    s_i32_0 = 1i32;
                } else {
                    'blk_7: {
                        if ops::i32_eq(l6, 249i32) != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            s_i32_0 = ops::i32_eq(l6, 250i32);
                        }
                    }
                }
            }
            'blk_8: {
                if s_i32_0 != 0 {
                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 4usize, l0, l4, host)?;
                    l4 = s_i64_0;
                    'blk_9: {
                        if ops::i64_gt_u(l4, l2) != 0 {
                            l4 = l2;
                        } else {
                        }
                    }
                    continue 'blk_2;
                } else {
                }
            }
            'blk_10: {
                if ops::i32_eq(l6, 203i32) != 0 {
                    l4 = ops::i64_add(l4, 1i64);
                    'blk_11: {
                        'blk_12: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_eqz(ops::i64_lt_u(l4, l2)) != 0 {
                                break 'blk_11;
                            }
                            s_i32_2 = vm.get_mapped_i32(g_map, 0usize)?;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l4, s_i32_2, host)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                            l7 = s_i32_0;
                            l4 = ops::i64_add(l4, 1i64);
                            'blk_13: {
                                if ops::i32_eq(l7, 204i32) != 0 {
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
                if ops::i32_eq(l6, 270i32) != 0 {
                    l8 = 1114382i64;
                    l9 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l10 = s_i32_2;
                    ops::i64_store(vm, 0, l10, 0u32, l8)?;
                    ops::i64_store(vm, 0, l10, 8u32, l9)?;
                    l11 = 1114383i64;
                    l12 = 0i64;
                    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l13 = s_i32_3;
                    ops::i64_store(vm, 0, l13, 0u32, l11)?;
                    ops::i64_store(vm, 0, l13, 8u32, l12)?;
                    s_i64_0 = dispatch.call_p_i32_i64_i32_i32_ret_i64(vm, c_map, 6usize, l0, l4, l10, l13, host)?;
                    l4 = s_i64_0;
                    'blk_15: {
                        if ops::i64_gt_u(l4, l2) != 0 {
                            l4 = l2;
                        } else {
                        }
                    }
                    continue 'blk_2;
                } else {
                }
            }
            'blk_16: {
                if ops::i32_eq(l6, 260i32) != 0 {
                    l14 = 1114372i64;
                    l15 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l16 = s_i32_2;
                    ops::i64_store(vm, 0, l16, 0u32, l14)?;
                    ops::i64_store(vm, 0, l16, 8u32, l15)?;
                    l17 = 1114373i64;
                    l18 = 0i64;
                    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                    l19 = s_i32_3;
                    ops::i64_store(vm, 0, l19, 0u32, l17)?;
                    ops::i64_store(vm, 0, l19, 8u32, l18)?;
                    s_i64_0 = dispatch.call_p_i32_i64_i32_i32_ret_i64(vm, c_map, 6usize, l0, l4, l16, l19, host)?;
                    l4 = s_i64_0;
                    'blk_17: {
                        if ops::i64_gt_u(l4, l2) != 0 {
                            l4 = l2;
                        } else {
                        }
                    }
                    continue 'blk_2;
                } else {
                }
            }
            'blk_18: {
                if ops::i32_eq(l6, 2211i32) != 0 {
                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 4usize, l0, ops::i64_add(l4, 1i64), host)?;
                    l4 = s_i64_0;
                    'blk_19: {
                        if ops::i64_lt_u(l4, l2) != 0 {
                            s_i32_2 = vm.get_mapped_i32(g_map, 0usize)?;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l4, s_i32_2, host)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                            l20 = s_i32_0;
                            'blk_20: {
                                if ops::i32_eq(l20, 2240i32) != 0 {
                                    l4 = ops::i64_add(l4, 1i64);
                                } else {
                                    'blk_21: {
                                        if ops::i32_ne(l20, 270i32) != 0 {
                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l0, l4, host)?;
                                            l21 = s_i32_0;
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l21, 0u32)?;
                                            'blk_22: {
                                                if s_i32_0 != 0 {
                                                    s_i32_0 = ops::i32_load(vm, 0, l21, 4u32)?;
                                                    l22 = s_i32_0;
                                                    s_i32_0 = ops::i32_load(vm, 0, l22, 0u32)?;
                                                    l23 = 1116354i64;
                                                    l24 = 0i64;
                                                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                                    l25 = s_i32_1;
                                                    ops::i64_store(vm, 0, l25, 0u32, l23)?;
                                                    ops::i64_store(vm, 0, l25, 8u32, l24)?;
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, s_i32_0, l25, host)?;
                                                    'blk_23: {
                                                        if ops::i32_eqz(s_i32_0) != 0 {
                                                            s_i32_0 = ops::i32_load(vm, 0, l22, 0u32)?;
                                                            l26 = 1114711i64;
                                                            l27 = 0i64;
                                                            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, 16i32, host)?;
                                                            l28 = s_i32_1;
                                                            ops::i64_store(vm, 0, l28, 0u32, l26)?;
                                                            ops::i64_store(vm, 0, l28, 8u32, l27)?;
                                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 8usize, s_i32_0, l28, host)?;
                                                            s_i32_0 = ops::i32_eqz(s_i32_0);
                                                        } else {
                                                            s_i32_0 = 0i32;
                                                        }
                                                    }
                                                    'blk_24: {
                                                        if s_i32_0 != 0 {
                                                            s_i32_1 = ops::i32_load(vm, 0, l22, 0u32)?;
                                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l3, s_i32_1, host)?;
                                                        } else {
                                                        }
                                                    }
                                                    s_i64_0 = ops::i64_load(vm, 0, l22, 8u32)?;
                                                    l4 = s_i64_0;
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
                if ops::i32_eq(l6, 2673i32) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    'blk_26: {
                        if ops::i32_eq(l6, 2679i32) != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            'blk_27: {
                                if ops::i32_eq(l6, 2219i32) != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    'blk_28: {
                                        if ops::i32_eq(l6, 2227i32) != 0 {
                                            s_i32_0 = 1i32;
                                        } else {
                                            'blk_29: {
                                                if ops::i32_eq(l6, 2233i32) != 0 {
                                                    s_i32_0 = 1i32;
                                                } else {
                                                    vm.deduct_1(host)?;
                                                    s_i32_0 = ops::i32_eq(l6, 2197i32);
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
            'blk_30: {
                if s_i32_0 != 0 {
                    l4 = ops::i64_add(l4, 1i64);
                    'blk_31: {
                        if ops::i64_lt_u(l4, l2) != 0 {
                            s_i32_2 = vm.get_mapped_i32(g_map, 0usize)?;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l4, s_i32_2, host)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                            s_i32_0 = ops::i32_ne(s_i32_0, 270i32);
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    'blk_32: {
                        if s_i32_0 != 0 {
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l0, l4, host)?;
                            l29 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l29, 0u32)?;
                            'blk_33: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l29, 4u32)?;
                                    l30 = s_i32_0;
                                    s_i32_1 = ops::i32_load(vm, 0, l30, 0u32)?;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l3, s_i32_1, host)?;
                                    s_i64_0 = ops::i64_load(vm, 0, l30, 8u32)?;
                                    l4 = s_i64_0;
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
            'blk_34: {
                if ops::i32_eq(l6, 2202i32) != 0 {
                    l4 = ops::i64_add(l4, 1i64);
                    'blk_35: {
                        if ops::i64_lt_u(l4, l2) != 0 {
                            s_i32_2 = vm.get_mapped_i32(g_map, 0usize)?;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l4, s_i32_2, host)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                            'blk_36: {
                                if ops::i32_eq(s_i32_0, 316i32) != 0 {
                                    l4 = ops::i64_add(l4, 1i64);
                                } else {
                                    l31 = l4;
                                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 10usize, l0, l31, host)?;
                                    l32 = s_i64_0;
                                    vm.enter_call()?;
                                    let __call_res = Self::f_ab299085f3bb(vm, dispatch, g_map, c_map, l0, l31, l32, host);
                                    vm.exit_call();
                                    s_i32_0 = __call_res?;
                                    l33 = s_i32_0;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 11usize, l3, l33, host)?;
                                    l4 = l32;
                                }
                            }
                            'blk_37: {
                                if ops::i64_lt_u(l4, l2) != 0 {
                                    s_i32_2 = vm.get_mapped_i32(g_map, 0usize)?;
                                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l4, s_i32_2, host)?;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                                    s_i32_0 = ops::i32_ne(s_i32_0, 270i32);
                                } else {
                                    s_i32_0 = 0i32;
                                }
                            }
                            'blk_38: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 7usize, l0, l4, host)?;
                                    l34 = s_i32_0;
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l34, 0u32)?;
                                    'blk_39: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = ops::i32_load(vm, 0, l34, 4u32)?;
                                            l35 = s_i32_0;
                                            s_i32_1 = ops::i32_load(vm, 0, l35, 0u32)?;
                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l3, s_i32_1, host)?;
                                            s_i64_0 = ops::i64_load(vm, 0, l35, 8u32)?;
                                            l4 = s_i64_0;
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
            l4 = ops::i64_add(l4, 1i64);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, l3, host)?;
    l36 = s_i32_0;
    return Ok(l36);
    }

    #[inline(never)]
    pub fn f_242584f0625b(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], host: &mut dyn WasmSubstituteHost) -> std::result::Result<(), WasmTrap> {
    let mut l0: i64 = 0i64;
    let mut l1: i64 = 0i64;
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
    let mut l50: i64 = 0i64;
    let mut l51: i64 = 0i64;
    let mut l52: i32 = 0i32;
    let mut l53: i64 = 0i64;
    let mut l54: i64 = 0i64;
    let mut l55: i32 = 0i32;
    let mut l56: i64 = 0i64;
    let mut l57: i64 = 0i64;
    let mut l58: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    vm.deduct_1(host)?;
    s_i32_0 = vm.get_mapped_i32(g_map, 0usize)?;
    'blk_1: {
        if s_i32_0 != 0 {
            return Ok(());
        }
    }
    vm.set_mapped_i32(g_map, 0usize, 1i32)?;
    vm.set_mapped_i32(g_map, 1usize, 0i32)?;
    vm.set_mapped_i32(g_map, 2usize, 1i32)?;
    vm.set_mapped_i32(g_map, 3usize, 2i32)?;
    vm.set_mapped_i32(g_map, 4usize, 3i32)?;
    vm.set_mapped_i32(g_map, 5usize, 4i32)?;
    vm.set_mapped_i32(g_map, 6usize, 6i32)?;
    vm.set_mapped_i32(g_map, 7usize, 7i32)?;
    l0 = 0i64;
    l1 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l2 = s_i32_0;
    ops::i64_store(vm, 0, l2, 0u32, l0)?;
    ops::i64_store(vm, 0, l2, 8u32, l1)?;
    vm.set_mapped_i32(g_map, 8usize, l2)?;
    l3 = 1i64;
    l4 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l5 = s_i32_0;
    ops::i64_store(vm, 0, l5, 0u32, l3)?;
    ops::i64_store(vm, 0, l5, 8u32, l4)?;
    vm.set_mapped_i32(g_map, 9usize, l5)?;
    l6 = -1i64;
    l7 = -1i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l8 = s_i32_0;
    ops::i64_store(vm, 0, l8, 0u32, l6)?;
    ops::i64_store(vm, 0, l8, 8u32, l7)?;
    vm.set_mapped_i32(g_map, 10usize, l8)?;
    vm.set_mapped_i32(g_map, 11usize, 5i32)?;
    vm.set_mapped_i32(g_map, 12usize, 8i32)?;
    vm.set_mapped_i32(g_map, 13usize, 9i32)?;
    vm.set_mapped_i32(g_map, 14usize, 10i32)?;
    l9 = 0i64;
    l10 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l11 = s_i32_0;
    ops::i64_store(vm, 0, l11, 0u32, l9)?;
    ops::i64_store(vm, 0, l11, 8u32, l10)?;
    vm.set_mapped_i32(g_map, 15usize, l11)?;
    l12 = 1i64;
    l13 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l14 = s_i32_0;
    ops::i64_store(vm, 0, l14, 0u32, l12)?;
    ops::i64_store(vm, 0, l14, 8u32, l13)?;
    vm.set_mapped_i32(g_map, 16usize, l14)?;
    l15 = -1i64;
    l16 = -1i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l17 = s_i32_0;
    ops::i64_store(vm, 0, l17, 0u32, l15)?;
    ops::i64_store(vm, 0, l17, 8u32, l16)?;
    vm.set_mapped_i32(g_map, 17usize, l17)?;
    l18 = 0i64;
    l19 = i64::MIN;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l20 = s_i32_0;
    ops::i64_store(vm, 0, l20, 0u32, l18)?;
    ops::i64_store(vm, 0, l20, 8u32, l19)?;
    vm.set_mapped_i32(g_map, 18usize, l20)?;
    l21 = -1i64;
    l22 = 9223372036854775807i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l23 = s_i32_0;
    ops::i64_store(vm, 0, l23, 0u32, l21)?;
    ops::i64_store(vm, 0, l23, 8u32, l22)?;
    vm.set_mapped_i32(g_map, 19usize, l23)?;
    l24 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l25 = s_i32_0;
    ops::i32_store(vm, 0, l25, 0u32, ops::i32_add(l25, 16i32))?;
    ops::i32_store(vm, 0, l25, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l25, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l25, 12u32, 1i32)?;
    l26 = l25;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 8i32, host)?;
    l27 = s_i32_0;
    ops::i32_store8(vm, 0, l27, 0u32, l24)?;
    ops::i32_store(vm, 0, l27, 4u32, l26)?;
    vm.set_mapped_i32(g_map, 20usize, l27)?;
    l28 = 0i32;
    l29 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 20i32, host)?;
    l30 = s_i32_0;
    ops::i32_store(vm, 0, l30, 0u32, ops::i32_add(l30, 16i32))?;
    ops::i32_store(vm, 0, l30, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l30, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l30, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l30, 16u32, l29)?;
    l31 = l30;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 8i32, host)?;
    l32 = s_i32_0;
    ops::i32_store8(vm, 0, l32, 0u32, l28)?;
    ops::i32_store(vm, 0, l32, 4u32, l31)?;
    vm.set_mapped_i32(g_map, 21usize, l32)?;
    l33 = 1i32;
    l34 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 20i32, host)?;
    l35 = s_i32_0;
    ops::i32_store(vm, 0, l35, 0u32, ops::i32_add(l35, 16i32))?;
    ops::i32_store(vm, 0, l35, 4u32, 1i32)?;
    ops::i32_store(vm, 0, l35, 8u32, 1i32)?;
    ops::i32_store(vm, 0, l35, 12u32, 1i32)?;
    ops::i32_store(vm, 0, l35, 16u32, l34)?;
    l36 = l35;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 8i32, host)?;
    l37 = s_i32_0;
    ops::i32_store8(vm, 0, l37, 0u32, l33)?;
    ops::i32_store(vm, 0, l37, 4u32, l36)?;
    vm.set_mapped_i32(g_map, 22usize, l37)?;
    vm.set_mapped_i32(g_map, 23usize, -1i32)?;
    vm.deduct_1(host)?;
    l38 = 1114112i64;
    l39 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l40 = s_i32_0;
    ops::i64_store(vm, 0, l40, 0u32, l38)?;
    ops::i64_store(vm, 0, l40, 8u32, l39)?;
    vm.set_mapped_i32(g_map, 24usize, l40)?;
    l41 = 1114112i64;
    l42 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l43 = s_i32_0;
    ops::i64_store(vm, 0, l43, 0u32, l41)?;
    ops::i64_store(vm, 0, l43, 8u32, l42)?;
    vm.set_mapped_i32(g_map, 25usize, l43)?;
    l44 = 8589934592i64;
    l45 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l46 = s_i32_0;
    ops::i64_store(vm, 0, l46, 0u32, l44)?;
    ops::i64_store(vm, 0, l46, 8u32, l45)?;
    vm.set_mapped_i32(g_map, 26usize, l46)?;
    l47 = 12884901887i64;
    l48 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l49 = s_i32_0;
    ops::i64_store(vm, 0, l49, 0u32, l47)?;
    ops::i64_store(vm, 0, l49, 8u32, l48)?;
    vm.set_mapped_i32(g_map, 27usize, l49)?;
    vm.set_mapped_i32(g_map, 28usize, -1i32)?;
    l50 = 0i64;
    l51 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l52 = s_i32_0;
    ops::i64_store(vm, 0, l52, 0u32, l50)?;
    ops::i64_store(vm, 0, l52, 8u32, l51)?;
    vm.set_mapped_i32(g_map, 29usize, l52)?;
    l53 = 3342336i64;
    l54 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l55 = s_i32_0;
    ops::i64_store(vm, 0, l55, 0u32, l53)?;
    ops::i64_store(vm, 0, l55, 8u32, l54)?;
    vm.set_mapped_i32(g_map, 30usize, l55)?;
    l56 = 1116039i64;
    l57 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 0usize, 16i32, host)?;
    l58 = s_i32_0;
    ops::i64_store(vm, 0, l58, 0u32, l56)?;
    ops::i64_store(vm, 0, l58, 8u32, l57)?;
    vm.set_mapped_i32(g_map, 31usize, l58)?;
    return Ok(());
    }

    #[inline(never)]
    pub fn f_3979c3ef66c9(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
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
    let mut l58: i64 = 0i64;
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
    let mut l116: i64 = 0i64;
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
    let mut l156: i32 = 0i32;
    let mut l157: i32 = 0i32;
    let mut l158: i32 = 0i32;
    let mut l159: i32 = 0i32;
    let mut l160: i64 = 0i64;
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
    let mut l180: i64 = 0i64;
    let mut l181: i64 = 0i64;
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
    let mut l194: i64 = 0i64;
    let mut l195: i32 = 0i32;
    let mut l196: i32 = 0i32;
    let mut l197: i32 = 0i32;
    let mut l198: i32 = 0i32;
    let mut l199: i32 = 0i32;
    let mut l200: i32 = 0i32;
    let mut l201: i32 = 0i32;
    let mut l202: i32 = 0i32;
    let mut l203: i32 = 0i32;
    let mut l204: i64 = 0i64;
    let mut l205: i32 = 0i32;
    let mut l206: i32 = 0i32;
    let mut l207: i32 = 0i32;
    let mut l208: i32 = 0i32;
    let mut l209: i64 = 0i64;
    let mut l210: i64 = 0i64;
    let mut l211: i32 = 0i32;
    let mut l212: i32 = 0i32;
    let mut l213: i32 = 0i32;
    let mut l214: i32 = 0i32;
    let mut l215: i32 = 0i32;
    let mut l216: i64 = 0i64;
    let mut l217: i64 = 0i64;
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
    let mut l275: i32 = 0i32;
    let mut l276: i32 = 0i32;
    let mut l277: i32 = 0i32;
    let mut l278: i32 = 0i32;
    let mut l279: i32 = 0i32;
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
    let mut l300: i64 = 0i64;
    let mut l301: i64 = 0i64;
    let mut l302: i32 = 0i32;
    let mut l303: i32 = 0i32;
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
    let mut l334: i64 = 0i64;
    let mut l335: i64 = 0i64;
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
    let mut l348: i64 = 0i64;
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
    let mut l359: i64 = 0i64;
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
    let mut l374: i32 = 0i32;
    let mut l375: i32 = 0i32;
    let mut l376: i32 = 0i32;
    let mut l377: i32 = 0i32;
    let mut l378: i64 = 0i64;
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
    let mut l391: i64 = 0i64;
    let mut l392: i64 = 0i64;
    let mut l393: i32 = 0i32;
    let mut l394: i32 = 0i32;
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
    let mut l409: i32 = 0i32;
    let mut l410: i32 = 0i32;
    let mut l411: i32 = 0i32;
    let mut l412: i32 = 0i32;
    let mut l413: i32 = 0i32;
    let mut l414: i32 = 0i32;
    let mut l415: i32 = 0i32;
    let mut l416: i32 = 0i32;
    let mut l417: i64 = 0i64;
    let mut l418: i32 = 0i32;
    let mut l419: i32 = 0i32;
    let mut l420: i32 = 0i32;
    let mut l421: i32 = 0i32;
    let mut l422: i32 = 0i32;
    let mut l423: i32 = 0i32;
    let mut l424: i32 = 0i32;
    let mut l425: i32 = 0i32;
    let mut l426: i32 = 0i32;
    let mut l427: i64 = 0i64;
    let mut l428: i32 = 0i32;
    let mut l429: i32 = 0i32;
    let mut l430: i32 = 0i32;
    let mut l431: i32 = 0i32;
    let mut l432: i32 = 0i32;
    let mut l433: i32 = 0i32;
    let mut l434: i32 = 0i32;
    let mut l435: i32 = 0i32;
    let mut l436: i32 = 0i32;
    let mut l437: i64 = 0i64;
    let mut l438: i64 = 0i64;
    let mut l439: i32 = 0i32;
    let mut l440: i64 = 0i64;
    let mut l441: i32 = 0i32;
    let mut l442: i32 = 0i32;
    let mut l443: i64 = 0i64;
    let mut l444: i32 = 0i32;
    let mut l445: i32 = 0i32;
    let mut l446: i64 = 0i64;
    let mut l447: i64 = 0i64;
    let mut l448: i32 = 0i32;
    let mut l449: i64 = 0i64;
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
    let mut l460: i32 = 0i32;
    let mut l461: i32 = 0i32;
    let mut l462: i32 = 0i32;
    let mut l463: i64 = 0i64;
    let mut l464: i32 = 0i32;
    let mut l465: i64 = 0i64;
    let mut l466: i32 = 0i32;
    let mut l467: i32 = 0i32;
    let mut l468: i32 = 0i32;
    let mut l469: i32 = 0i32;
    let mut l470: i32 = 0i32;
    let mut l471: i32 = 0i32;
    let mut l472: i32 = 0i32;
    let mut l473: i32 = 0i32;
    let mut l474: i32 = 0i32;
    let mut l475: i32 = 0i32;
    let mut l476: i64 = 0i64;
    let mut l477: i64 = 0i64;
    let mut l478: i32 = 0i32;
    let mut l479: i32 = 0i32;
    let mut l480: i32 = 0i32;
    let mut l481: i32 = 0i32;
    let mut l482: i32 = 0i32;
    let mut l483: i32 = 0i32;
    let mut l484: i32 = 0i32;
    let mut l485: i32 = 0i32;
    let mut l486: i32 = 0i32;
    let mut l487: i32 = 0i32;
    let mut l488: i32 = 0i32;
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
    let mut l502: i64 = 0i64;
    let mut l503: i32 = 0i32;
    let mut l504: i32 = 0i32;
    let mut l505: i32 = 0i32;
    let mut l506: i32 = 0i32;
    let mut l507: i32 = 0i32;
    let mut l508: i32 = 0i32;
    let mut l509: i32 = 0i32;
    let mut l510: i32 = 0i32;
    let mut l511: i32 = 0i32;
    let mut l512: i64 = 0i64;
    let mut l513: i32 = 0i32;
    let mut l514: i32 = 0i32;
    let mut l515: i32 = 0i32;
    let mut l516: i32 = 0i32;
    let mut l517: i32 = 0i32;
    let mut l518: i32 = 0i32;
    let mut l519: i32 = 0i32;
    let mut l520: i32 = 0i32;
    let mut l521: i32 = 0i32;
    let mut l522: i32 = 0i32;
    let mut l523: i32 = 0i32;
    let mut l524: i64 = 0i64;
    let mut l525: i32 = 0i32;
    let mut l526: i64 = 0i64;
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
    let mut l537: i64 = 0i64;
    let mut l538: i64 = 0i64;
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
    let mut l552: i32 = 0i32;
    let mut l553: i32 = 0i32;
    let mut l554: i32 = 0i32;
    let mut l555: i32 = 0i32;
    let mut l556: i32 = 0i32;
    let mut l557: i32 = 0i32;
    let mut l558: i32 = 0i32;
    let mut l559: i32 = 0i32;
    let mut l560: i32 = 0i32;
    let mut l561: i32 = 0i32;
    let mut l562: i32 = 0i32;
    let mut l563: i32 = 0i32;
    let mut l564: i32 = 0i32;
    let mut l565: i32 = 0i32;
    let mut l566: i64 = 0i64;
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
    let mut l580: i64 = 0i64;
    let mut l581: i32 = 0i32;
    let mut l582: i64 = 0i64;
    let mut l583: i32 = 0i32;
    let mut l584: i32 = 0i32;
    let mut l585: i32 = 0i32;
    let mut l586: i32 = 0i32;
    let mut l587: i32 = 0i32;
    let mut l588: i32 = 0i32;
    let mut l589: i32 = 0i32;
    let mut l590: i32 = 0i32;
    let mut l591: i32 = 0i32;
    let mut l592: i32 = 0i32;
    let mut l593: i64 = 0i64;
    let mut l594: i64 = 0i64;
    let mut l595: i32 = 0i32;
    let mut l596: i32 = 0i32;
    let mut l597: i32 = 0i32;
    let mut l598: i32 = 0i32;
    let mut l599: i32 = 0i32;
    let mut l600: i32 = 0i32;
    let mut l601: i32 = 0i32;
    let mut l602: i32 = 0i32;
    let mut l603: i32 = 0i32;
    let mut l604: i32 = 0i32;
    let mut l605: i32 = 0i32;
    let mut l606: i32 = 0i32;
    let mut l607: i32 = 0i32;
    let mut l608: i32 = 0i32;
    let mut l609: i32 = 0i32;
    let mut l610: i32 = 0i32;
    let mut l611: i32 = 0i32;
    let mut l612: i32 = 0i32;
    let mut l613: i32 = 0i32;
    let mut l614: i32 = 0i32;
    let mut l615: i32 = 0i32;
    let mut l616: i32 = 0i32;
    let mut l617: i32 = 0i32;
    let mut l618: i32 = 0i32;
    let mut l619: i64 = 0i64;
    let mut l620: i32 = 0i32;
    let mut l621: i32 = 0i32;
    let mut l622: i32 = 0i32;
    let mut l623: i32 = 0i32;
    let mut l624: i32 = 0i32;
    let mut l625: i32 = 0i32;
    let mut l626: i32 = 0i32;
    let mut l627: i32 = 0i32;
    let mut l628: i32 = 0i32;
    let mut l629: i64 = 0i64;
    let mut l630: i32 = 0i32;
    let mut l631: i32 = 0i32;
    let mut l632: i32 = 0i32;
    let mut l633: i32 = 0i32;
    let mut l634: i32 = 0i32;
    let mut l635: i32 = 0i32;
    let mut l636: i32 = 0i32;
    let mut l637: i32 = 0i32;
    let mut l638: i32 = 0i32;
    let mut l639: i64 = 0i64;
    let mut l640: i64 = 0i64;
    let mut l641: i32 = 0i32;
    let mut l642: i64 = 0i64;
    let mut l643: i32 = 0i32;
    let mut l644: i32 = 0i32;
    let mut l645: i64 = 0i64;
    let mut l646: i32 = 0i32;
    let mut l647: i32 = 0i32;
    let mut l648: i64 = 0i64;
    let mut l649: i64 = 0i64;
    let mut l650: i64 = 0i64;
    let mut l651: i32 = 0i32;
    let mut l652: i64 = 0i64;
    let mut l653: i32 = 0i32;
    let mut l654: i32 = 0i32;
    let mut l655: i64 = 0i64;
    let mut l656: i32 = 0i32;
    let mut l657: i32 = 0i32;
    let mut l658: i64 = 0i64;
    let mut l659: i64 = 0i64;
    let mut l660: i64 = 0i64;
    let mut l661: i64 = 0i64;
    let mut l662: i32 = 0i32;
    let mut l663: i32 = 0i32;
    let mut l664: i32 = 0i32;
    let mut l665: i32 = 0i32;
    let mut l666: i32 = 0i32;
    let mut l667: i32 = 0i32;
    let mut l668: i32 = 0i32;
    let mut l669: i32 = 0i32;
    let mut l670: i64 = 0i64;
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
    let mut l681: i64 = 0i64;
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
    let mut l694: i32 = 0i32;
    let mut l695: i64 = 0i64;
    let mut l696: i32 = 0i32;
    let mut l697: i64 = 0i64;
    let mut l698: i32 = 0i32;
    let mut l699: i32 = 0i32;
    let mut l700: i32 = 0i32;
    let mut l701: i32 = 0i32;
    let mut l702: i32 = 0i32;
    let mut l703: i32 = 0i32;
    let mut l704: i32 = 0i32;
    let mut l705: i32 = 0i32;
    let mut l706: i32 = 0i32;
    let mut l707: i32 = 0i32;
    let mut l708: i64 = 0i64;
    let mut l709: i64 = 0i64;
    let mut l710: i32 = 0i32;
    let mut l711: i32 = 0i32;
    let mut l712: i32 = 0i32;
    let mut l713: i32 = 0i32;
    let mut l714: i32 = 0i32;
    let mut l715: i32 = 0i32;
    let mut l716: i32 = 0i32;
    let mut l717: i32 = 0i32;
    let mut l718: i32 = 0i32;
    let mut l719: i32 = 0i32;
    let mut l720: i32 = 0i32;
    let mut l721: i32 = 0i32;
    let mut l722: i32 = 0i32;
    let mut l723: i32 = 0i32;
    let mut l724: i32 = 0i32;
    let mut l725: i32 = 0i32;
    let mut l726: i32 = 0i32;
    let mut l727: i32 = 0i32;
    let mut l728: i32 = 0i32;
    let mut l729: i32 = 0i32;
    let mut l730: i32 = 0i32;
    let mut l731: i32 = 0i32;
    let mut l732: i32 = 0i32;
    let mut l733: i32 = 0i32;
    let mut l734: i64 = 0i64;
    let mut l735: i32 = 0i32;
    let mut l736: i32 = 0i32;
    let mut l737: i32 = 0i32;
    let mut l738: i32 = 0i32;
    let mut l739: i32 = 0i32;
    let mut l740: i32 = 0i32;
    let mut l741: i32 = 0i32;
    let mut l742: i32 = 0i32;
    let mut l743: i32 = 0i32;
    let mut l744: i64 = 0i64;
    let mut l745: i32 = 0i32;
    let mut l746: i32 = 0i32;
    let mut l747: i32 = 0i32;
    let mut l748: i32 = 0i32;
    let mut l749: i32 = 0i32;
    let mut l750: i32 = 0i32;
    let mut l751: i32 = 0i32;
    let mut l752: i32 = 0i32;
    let mut l753: i32 = 0i32;
    let mut l754: i32 = 0i32;
    let mut l755: i32 = 0i32;
    let mut l756: i64 = 0i64;
    let mut l757: i32 = 0i32;
    let mut l758: i64 = 0i64;
    let mut l759: i32 = 0i32;
    let mut l760: i32 = 0i32;
    let mut l761: i32 = 0i32;
    let mut l762: i32 = 0i32;
    let mut l763: i32 = 0i32;
    let mut l764: i32 = 0i32;
    let mut l765: i32 = 0i32;
    let mut l766: i32 = 0i32;
    let mut l767: i32 = 0i32;
    let mut l768: i32 = 0i32;
    let mut l769: i64 = 0i64;
    let mut l770: i64 = 0i64;
    let mut l771: i32 = 0i32;
    let mut l772: i32 = 0i32;
    let mut l773: i32 = 0i32;
    let mut l774: i32 = 0i32;
    let mut l775: i32 = 0i32;
    let mut l776: i32 = 0i32;
    let mut l777: i32 = 0i32;
    let mut l778: i32 = 0i32;
    let mut l779: i32 = 0i32;
    let mut l780: i32 = 0i32;
    let mut l781: i32 = 0i32;
    let mut l782: i32 = 0i32;
    let mut l783: i32 = 0i32;
    let mut l784: i32 = 0i32;
    let mut l785: i32 = 0i32;
    let mut l786: i32 = 0i32;
    let mut l787: i32 = 0i32;
    let mut l788: i32 = 0i32;
    let mut l789: i32 = 0i32;
    let mut l790: i32 = 0i32;
    let mut l791: i32 = 0i32;
    let mut l792: i32 = 0i32;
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
    let mut l807: i64 = 0i64;
    let mut l808: i32 = 0i32;
    let mut l809: i32 = 0i32;
    let mut l810: i64 = 0i64;
    let mut l811: i32 = 0i32;
    let mut l812: i32 = 0i32;
    let mut l813: i64 = 0i64;
    let mut l814: i64 = 0i64;
    let mut l815: i64 = 0i64;
    let mut l816: i32 = 0i32;
    let mut l817: i64 = 0i64;
    let mut l818: i32 = 0i32;
    let mut l819: i32 = 0i32;
    let mut l820: i64 = 0i64;
    let mut l821: i32 = 0i32;
    let mut l822: i32 = 0i32;
    let mut l823: i64 = 0i64;
    let mut l824: i64 = 0i64;
    let mut l825: i32 = 0i32;
    let mut l826: i64 = 0i64;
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
    let mut l838: i64 = 0i64;
    let mut l839: i32 = 0i32;
    let mut l840: i32 = 0i32;
    let mut l841: i32 = 0i32;
    let mut l842: i32 = 0i32;
    let mut l843: i32 = 0i32;
    let mut l844: i32 = 0i32;
    let mut l845: i32 = 0i32;
    let mut l846: i32 = 0i32;
    let mut l847: i32 = 0i32;
    let mut l848: i32 = 0i32;
    let mut l849: i32 = 0i32;
    let mut l850: i32 = 0i32;
    let mut l851: i32 = 0i32;
    let mut l852: i32 = 0i32;
    let mut l853: i32 = 0i32;
    let mut l854: i32 = 0i32;
    let mut l855: i32 = 0i32;
    let mut l856: i32 = 0i32;
    let mut l857: i32 = 0i32;
    let mut l858: i32 = 0i32;
    let mut l859: i32 = 0i32;
    let mut l860: i32 = 0i32;
    let mut l861: i32 = 0i32;
    let mut l862: i32 = 0i32;
    let mut l863: i64 = 0i64;
    let mut l864: i64 = 0i64;
    let mut l865: i32 = 0i32;
    let mut l866: i32 = 0i32;
    let mut l867: i32 = 0i32;
    let mut l868: i32 = 0i32;
    let mut l869: i32 = 0i32;
    let mut l870: i32 = 0i32;
    let mut l871: i32 = 0i32;
    let mut l872: i32 = 0i32;
    let mut l873: i64 = 0i64;
    let mut l874: i32 = 0i32;
    let mut l875: i32 = 0i32;
    let mut l876: i32 = 0i32;
    let mut l877: i32 = 0i32;
    let mut l878: i32 = 0i32;
    let mut l879: i32 = 0i32;
    let mut l880: i32 = 0i32;
    let mut l881: i32 = 0i32;
    let mut l882: i32 = 0i32;
    let mut l883: i32 = 0i32;
    let mut l884: i64 = 0i64;
    let mut l885: i64 = 0i64;
    let mut l886: i32 = 0i32;
    let mut l887: i32 = 0i32;
    let mut l888: i32 = 0i32;
    let mut l889: i32 = 0i32;
    let mut l890: i32 = 0i32;
    let mut l891: i32 = 0i32;
    let mut l892: i32 = 0i32;
    let mut l893: i32 = 0i32;
    let mut l894: i32 = 0i32;
    let mut l895: i32 = 0i32;
    let mut l896: i64 = 0i64;
    let mut l897: i32 = 0i32;
    let mut l898: i32 = 0i32;
    let mut l899: i32 = 0i32;
    let mut l900: i32 = 0i32;
    let mut l901: i32 = 0i32;
    let mut l902: i32 = 0i32;
    let mut l903: i32 = 0i32;
    let mut l904: i32 = 0i32;
    let mut l905: i32 = 0i32;
    let mut l906: i32 = 0i32;
    let mut l907: i64 = 0i64;
    let mut l908: i64 = 0i64;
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
    let mut l923: i32 = 0i32;
    let mut l924: i32 = 0i32;
    let mut l925: i32 = 0i32;
    let mut l926: i32 = 0i32;
    let mut l927: i32 = 0i32;
    let mut l928: i32 = 0i32;
    let mut l929: i32 = 0i32;
    let mut l930: i32 = 0i32;
    let mut l931: i32 = 0i32;
    let mut l932: i32 = 0i32;
    let mut l933: i32 = 0i32;
    let mut l934: i64 = 0i64;
    let mut l935: i64 = 0i64;
    let mut l936: i32 = 0i32;
    let mut l937: i64 = 0i64;
    let mut l938: i32 = 0i32;
    let mut l939: i32 = 0i32;
    let mut l940: i64 = 0i64;
    let mut l941: i32 = 0i32;
    let mut l942: i32 = 0i32;
    let mut l943: i64 = 0i64;
    let mut l944: i64 = 0i64;
    let mut l945: i32 = 0i32;
    let mut l946: i64 = 0i64;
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
    let mut l958: i64 = 0i64;
    let mut l959: i32 = 0i32;
    let mut l960: i32 = 0i32;
    let mut l961: i32 = 0i32;
    let mut l962: i32 = 0i32;
    let mut l963: i32 = 0i32;
    let mut l964: i32 = 0i32;
    let mut l965: i32 = 0i32;
    let mut l966: i32 = 0i32;
    let mut l967: i32 = 0i32;
    let mut l968: i32 = 0i32;
    let mut l969: i32 = 0i32;
    let mut l970: i32 = 0i32;
    let mut l971: i32 = 0i32;
    let mut l972: i32 = 0i32;
    let mut l973: i32 = 0i32;
    let mut l974: i32 = 0i32;
    let mut l975: i32 = 0i32;
    let mut l976: i32 = 0i32;
    let mut l977: i32 = 0i32;
    let mut l978: i32 = 0i32;
    let mut l979: i32 = 0i32;
    let mut l980: i32 = 0i32;
    let mut l981: i32 = 0i32;
    let mut l982: i32 = 0i32;
    let mut l983: i64 = 0i64;
    let mut l984: i32 = 0i32;
    let mut l985: i32 = 0i32;
    let mut l986: i64 = 0i64;
    let mut l987: i32 = 0i32;
    let mut l988: i64 = 0i64;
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
    let mut l999: i64 = 0i64;
    let mut l1000: i64 = 0i64;
    let mut l1001: i32 = 0i32;
    let mut l1002: i64 = 0i64;
    let mut l1003: i32 = 0i32;
    let mut l1004: i32 = 0i32;
    let mut l1005: i64 = 0i64;
    let mut l1006: i32 = 0i32;
    let mut l1007: i32 = 0i32;
    let mut l1008: i64 = 0i64;
    let mut l1009: i64 = 0i64;
    let mut l1010: i32 = 0i32;
    let mut l1011: i64 = 0i64;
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
    let mut l1025: i64 = 0i64;
    let mut l1026: i64 = 0i64;
    let mut l1027: i32 = 0i32;
    let mut l1028: i32 = 0i32;
    let mut l1029: i32 = 0i32;
    let mut l1030: i32 = 0i32;
    let mut l1031: i32 = 0i32;
    let mut l1032: i32 = 0i32;
    let mut l1033: i32 = 0i32;
    let mut l1034: i32 = 0i32;
    let mut l1035: i32 = 0i32;
    let mut l1036: i64 = 0i64;
    let mut l1037: i32 = 0i32;
    let mut l1038: i32 = 0i32;
    let mut l1039: i32 = 0i32;
    let mut l1040: i32 = 0i32;
    let mut l1041: i32 = 0i32;
    let mut l1042: i32 = 0i32;
    let mut l1043: i32 = 0i32;
    let mut l1044: i32 = 0i32;
    let mut l1045: i32 = 0i32;
    let mut l1046: i32 = 0i32;
    let mut l1047: i32 = 0i32;
    let mut l1048: i32 = 0i32;
    let mut l1049: i64 = 0i64;
    let mut l1050: i64 = 0i64;
    let mut l1051: i32 = 0i32;
    let mut l1052: i32 = 0i32;
    let mut l1053: i32 = 0i32;
    let mut l1054: i32 = 0i32;
    let mut l1055: i32 = 0i32;
    let mut l1056: i32 = 0i32;
    let mut l1057: i32 = 0i32;
    let mut l1058: i32 = 0i32;
    let mut l1059: i32 = 0i32;
    let mut l1060: i32 = 0i32;
    let mut l1061: i64 = 0i64;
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
    let mut l1074: i64 = 0i64;
    let mut l1075: i64 = 0i64;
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
    let mut l1086: i64 = 0i64;
    let mut l1087: i32 = 0i32;
    let mut l1088: i32 = 0i32;
    let mut l1089: i32 = 0i32;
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
    let mut l1108: i32 = 0i32;
    let mut l1109: i32 = 0i32;
    let mut l1110: i64 = 0i64;
    let mut l1111: i32 = 0i32;
    let mut l1112: i32 = 0i32;
    let mut l1113: i32 = 0i32;
    let mut l1114: i32 = 0i32;
    let mut l1115: i32 = 0i32;
    let mut l1116: i32 = 0i32;
    let mut l1117: i32 = 0i32;
    let mut l1118: i32 = 0i32;
    let mut l1119: i32 = 0i32;
    let mut l1120: i64 = 0i64;
    let mut l1121: i32 = 0i32;
    let mut l1122: i32 = 0i32;
    let mut l1123: i32 = 0i32;
    let mut l1124: i32 = 0i32;
    let mut l1125: i32 = 0i32;
    let mut l1126: i32 = 0i32;
    let mut l1127: i32 = 0i32;
    let mut l1128: i32 = 0i32;
    let mut l1129: i32 = 0i32;
    let mut l1130: i32 = 0i32;
    let mut l1131: i32 = 0i32;
    let mut l1132: i64 = 0i64;
    let mut l1133: i32 = 0i32;
    let mut l1134: i32 = 0i32;
    let mut l1135: i32 = 0i32;
    let mut l1136: i32 = 0i32;
    let mut l1137: i32 = 0i32;
    let mut l1138: i32 = 0i32;
    let mut l1139: i32 = 0i32;
    let mut l1140: i32 = 0i32;
    let mut l1141: i32 = 0i32;
    let mut l1142: i32 = 0i32;
    let mut l1143: i64 = 0i64;
    let mut l1144: i64 = 0i64;
    let mut l1145: i32 = 0i32;
    let mut l1146: i32 = 0i32;
    let mut l1147: i32 = 0i32;
    let mut l1148: i32 = 0i32;
    let mut l1149: i32 = 0i32;
    let mut l1150: i32 = 0i32;
    let mut l1151: i32 = 0i32;
    let mut l1152: i32 = 0i32;
    let mut l1153: i32 = 0i32;
    let mut l1154: i32 = 0i32;
    let mut l1155: i32 = 0i32;
    let mut l1156: i32 = 0i32;
    let mut l1157: i32 = 0i32;
    let mut l1158: i32 = 0i32;
    let mut l1159: i32 = 0i32;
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
    let mut l1171: i64 = 0i64;
    let mut l1172: i32 = 0i32;
    let mut l1173: i32 = 0i32;
    let mut l1174: i32 = 0i32;
    let mut l1175: i32 = 0i32;
    let mut l1176: i64 = 0i64;
    let mut l1177: i32 = 0i32;
    let mut l1178: i64 = 0i64;
    let mut l1179: i32 = 0i32;
    let mut l1180: i32 = 0i32;
    let mut l1181: i32 = 0i32;
    let mut l1182: i32 = 0i32;
    let mut l1183: i32 = 0i32;
    let mut l1184: i32 = 0i32;
    let mut l1185: i32 = 0i32;
    let mut l1186: i32 = 0i32;
    let mut l1187: i32 = 0i32;
    let mut l1188: i32 = 0i32;
    let mut l1189: i64 = 0i64;
    let mut l1190: i64 = 0i64;
    let mut l1191: i32 = 0i32;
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
    let mut l1210: i32 = 0i32;
    let mut l1211: i32 = 0i32;
    let mut l1212: i32 = 0i32;
    let mut l1213: i32 = 0i32;
    let mut l1214: i32 = 0i32;
    let mut l1215: i32 = 0i32;
    let mut l1216: i32 = 0i32;
    let mut l1217: i32 = 0i32;
    let mut l1218: i64 = 0i64;
    let mut l1219: i32 = 0i32;
    let mut l1220: i64 = 0i64;
    let mut l1221: i32 = 0i32;
    let mut l1222: i32 = 0i32;
    let mut l1223: i32 = 0i32;
    let mut l1224: i32 = 0i32;
    let mut l1225: i32 = 0i32;
    let mut l1226: i32 = 0i32;
    let mut l1227: i32 = 0i32;
    let mut l1228: i32 = 0i32;
    let mut l1229: i32 = 0i32;
    let mut l1230: i32 = 0i32;
    let mut l1231: i64 = 0i64;
    let mut l1232: i64 = 0i64;
    let mut l1233: i32 = 0i32;
    let mut l1234: i32 = 0i32;
    let mut l1235: i32 = 0i32;
    let mut l1236: i32 = 0i32;
    let mut l1237: i32 = 0i32;
    let mut l1238: i32 = 0i32;
    let mut l1239: i32 = 0i32;
    let mut l1240: i32 = 0i32;
    let mut l1241: i32 = 0i32;
    let mut l1242: i32 = 0i32;
    let mut l1243: i32 = 0i32;
    let mut l1244: i32 = 0i32;
    let mut l1245: i32 = 0i32;
    let mut l1246: i32 = 0i32;
    let mut l1247: i32 = 0i32;
    let mut l1248: i32 = 0i32;
    let mut l1249: i32 = 0i32;
    let mut l1250: i32 = 0i32;
    let mut l1251: i32 = 0i32;
    let mut l1252: i32 = 0i32;
    let mut l1253: i32 = 0i32;
    let mut l1254: i32 = 0i32;
    let mut l1255: i32 = 0i32;
    let mut l1256: i32 = 0i32;
    let mut l1257: i64 = 0i64;
    let mut l1258: i32 = 0i32;
    let mut l1259: i32 = 0i32;
    let mut l1260: i32 = 0i32;
    let mut l1261: i32 = 0i32;
    let mut l1262: i32 = 0i32;
    let mut l1263: i32 = 0i32;
    let mut l1264: i32 = 0i32;
    let mut l1265: i32 = 0i32;
    let mut l1266: i32 = 0i32;
    let mut l1267: i32 = 0i32;
    let mut l1268: i64 = 0i64;
    let mut l1269: i64 = 0i64;
    let mut l1270: i32 = 0i32;
    let mut l1271: i32 = 0i32;
    let mut l1272: i32 = 0i32;
    let mut l1273: i32 = 0i32;
    let mut l1274: i32 = 0i32;
    let mut l1275: i32 = 0i32;
    let mut l1276: i32 = 0i32;
    let mut l1277: i32 = 0i32;
    let mut l1278: i32 = 0i32;
    let mut l1279: i32 = 0i32;
    let mut l1280: i32 = 0i32;
    let mut l1281: i32 = 0i32;
    let mut l1282: i32 = 0i32;
    let mut l1283: i32 = 0i32;
    let mut l1284: i32 = 0i32;
    let mut l1285: i32 = 0i32;
    let mut l1286: i32 = 0i32;
    let mut l1287: i32 = 0i32;
    let mut l1288: i32 = 0i32;
    let mut l1289: i32 = 0i32;
    let mut l1290: i32 = 0i32;
    let mut l1291: i32 = 0i32;
    let mut l1292: i32 = 0i32;
    let mut l1293: i32 = 0i32;
    let mut l1294: i32 = 0i32;
    let mut l1295: i32 = 0i32;
    let mut l1296: i32 = 0i32;
    let mut l1297: i32 = 0i32;
    let mut l1298: i64 = 0i64;
    let mut l1299: i32 = 0i32;
    let mut l1300: i64 = 0i64;
    let mut l1301: i32 = 0i32;
    let mut l1302: i32 = 0i32;
    let mut l1303: i32 = 0i32;
    let mut l1304: i32 = 0i32;
    let mut l1305: i32 = 0i32;
    let mut l1306: i32 = 0i32;
    let mut l1307: i32 = 0i32;
    let mut l1308: i32 = 0i32;
    let mut l1309: i32 = 0i32;
    let mut l1310: i32 = 0i32;
    let mut l1311: i64 = 0i64;
    let mut l1312: i64 = 0i64;
    let mut l1313: i32 = 0i32;
    let mut l1314: i32 = 0i32;
    let mut l1315: i32 = 0i32;
    let mut l1316: i32 = 0i32;
    let mut l1317: i32 = 0i32;
    let mut l1318: i32 = 0i32;
    let mut l1319: i32 = 0i32;
    let mut l1320: i32 = 0i32;
    let mut l1321: i32 = 0i32;
    let mut l1322: i32 = 0i32;
    let mut l1323: i32 = 0i32;
    let mut l1324: i32 = 0i32;
    let mut l1325: i32 = 0i32;
    let mut l1326: i32 = 0i32;
    let mut l1327: i32 = 0i32;
    let mut l1328: i32 = 0i32;
    let mut l1329: i32 = 0i32;
    let mut l1330: i32 = 0i32;
    let mut l1331: i32 = 0i32;
    let mut l1332: i32 = 0i32;
    let mut l1333: i32 = 0i32;
    let mut l1334: i32 = 0i32;
    let mut l1335: i32 = 0i32;
    let mut l1336: i32 = 0i32;
    let mut l1337: i32 = 0i32;
    let mut l1338: i32 = 0i32;
    let mut l1339: i32 = 0i32;
    let mut l1340: i32 = 0i32;
    let mut l1341: i32 = 0i32;
    let mut l1342: i32 = 0i32;
    let mut l1343: i32 = 0i32;
    let mut l1344: i32 = 0i32;
    let mut l1345: i32 = 0i32;
    let mut l1346: i32 = 0i32;
    let mut l1347: i32 = 0i32;
    let mut l1348: i32 = 0i32;
    let mut l1349: i32 = 0i32;
    let mut l1350: i32 = 0i32;
    let mut l1351: i32 = 0i32;
    let mut l1352: i64 = 0i64;
    let mut l1353: i64 = 0i64;
    let mut l1354: i32 = 0i32;
    let mut l1355: i32 = 0i32;
    let mut l1356: i32 = 0i32;
    let mut l1357: i32 = 0i32;
    let mut l1358: i32 = 0i32;
    let mut l1359: i32 = 0i32;
    let mut l1360: i32 = 0i32;
    let mut l1361: i32 = 0i32;
    let mut l1362: i32 = 0i32;
    let mut l1363: i32 = 0i32;
    let mut l1364: i32 = 0i32;
    let mut l1365: i32 = 0i32;
    let mut l1366: i64 = 0i64;
    let mut l1367: i32 = 0i32;
    let mut l1368: i32 = 0i32;
    let mut l1369: i32 = 0i32;
    let mut l1370: i32 = 0i32;
    let mut l1371: i32 = 0i32;
    let mut l1372: i32 = 0i32;
    let mut l1373: i32 = 0i32;
    let mut l1374: i32 = 0i32;
    let mut l1375: i32 = 0i32;
    let mut l1376: i32 = 0i32;
    let mut l1377: i32 = 0i32;
    let mut l1378: i32 = 0i32;
    let mut l1379: i32 = 0i32;
    let mut l1380: i32 = 0i32;
    let mut l1381: i64 = 0i64;
    let mut l1382: i32 = 0i32;
    let mut l1383: i32 = 0i32;
    let mut l1384: i32 = 0i32;
    let mut l1385: i32 = 0i32;
    let mut l1386: i32 = 0i32;
    let mut l1387: i32 = 0i32;
    let mut l1388: i32 = 0i32;
    let mut l1389: i32 = 0i32;
    let mut l1390: i32 = 0i32;
    let mut l1391: i32 = 0i32;
    let mut l1392: i32 = 0i32;
    let mut l1393: i64 = 0i64;
    let mut l1394: i64 = 0i64;
    let mut l1395: i32 = 0i32;
    let mut l1396: i32 = 0i32;
    let mut l1397: i32 = 0i32;
    let mut l1398: i32 = 0i32;
    let mut l1399: i32 = 0i32;
    let mut l1400: i32 = 0i32;
    let mut l1401: i32 = 0i32;
    let mut l1402: i32 = 0i32;
    let mut l1403: i32 = 0i32;
    let mut l1404: i32 = 0i32;
    let mut l1405: i32 = 0i32;
    let mut l1406: i32 = 0i32;
    let mut l1407: i64 = 0i64;
    let mut l1408: i32 = 0i32;
    let mut l1409: i32 = 0i32;
    let mut l1410: i32 = 0i32;
    let mut l1411: i32 = 0i32;
    let mut l1412: i32 = 0i32;
    let mut l1413: i32 = 0i32;
    let mut l1414: i32 = 0i32;
    let mut l1415: i32 = 0i32;
    let mut l1416: i32 = 0i32;
    let mut l1417: i32 = 0i32;
    let mut l1418: i32 = 0i32;
    let mut l1419: i32 = 0i32;
    let mut l1420: i32 = 0i32;
    let mut l1421: i32 = 0i32;
    let mut l1422: i64 = 0i64;
    let mut l1423: i64 = 0i64;
    let mut l1424: i32 = 0i32;
    let mut l1425: i32 = 0i32;
    let mut l1426: i32 = 0i32;
    let mut l1427: i32 = 0i32;
    let mut l1428: i32 = 0i32;
    let mut l1429: i32 = 0i32;
    let mut l1430: i32 = 0i32;
    let mut l1431: i32 = 0i32;
    let mut l1432: i32 = 0i32;
    let mut l1433: i32 = 0i32;
    let mut l1434: i32 = 0i32;
    let mut l1435: i32 = 0i32;
    let mut l1436: i64 = 0i64;
    let mut l1437: i32 = 0i32;
    let mut l1438: i32 = 0i32;
    let mut l1439: i32 = 0i32;
    let mut l1440: i32 = 0i32;
    let mut l1441: i32 = 0i32;
    let mut l1442: i32 = 0i32;
    let mut l1443: i32 = 0i32;
    let mut l1444: i32 = 0i32;
    let mut l1445: i32 = 0i32;
    let mut l1446: i32 = 0i32;
    let mut l1447: i32 = 0i32;
    let mut l1448: i32 = 0i32;
    let mut l1449: i32 = 0i32;
    let mut l1450: i32 = 0i32;
    let mut l1451: i32 = 0i32;
    let mut l1452: i32 = 0i32;
    let mut l1453: i32 = 0i32;
    let mut l1454: i32 = 0i32;
    let mut l1455: i32 = 0i32;
    let mut l1456: i32 = 0i32;
    let mut l1457: i32 = 0i32;
    let mut l1458: i32 = 0i32;
    let mut l1459: i64 = 0i64;
    let mut l1460: i64 = 0i64;
    let mut l1461: i32 = 0i32;
    let mut l1462: i32 = 0i32;
    let mut l1463: i32 = 0i32;
    let mut l1464: i32 = 0i32;
    let mut l1465: i32 = 0i32;
    let mut l1466: i32 = 0i32;
    let mut l1467: i32 = 0i32;
    let mut l1468: i32 = 0i32;
    let mut l1469: i32 = 0i32;
    let mut l1470: i32 = 0i32;
    let mut l1471: i32 = 0i32;
    let mut l1472: i32 = 0i32;
    let mut l1473: i64 = 0i64;
    let mut l1474: i32 = 0i32;
    let mut l1475: i32 = 0i32;
    let mut l1476: i32 = 0i32;
    let mut l1477: i32 = 0i32;
    let mut l1478: i32 = 0i32;
    let mut l1479: i32 = 0i32;
    let mut l1480: i32 = 0i32;
    let mut l1481: i32 = 0i32;
    let mut l1482: i32 = 0i32;
    let mut l1483: i32 = 0i32;
    let mut l1484: i32 = 0i32;
    let mut l1485: i32 = 0i32;
    let mut l1486: i32 = 0i32;
    let mut l1487: i32 = 0i32;
    let mut l1488: i64 = 0i64;
    let mut l1489: i32 = 0i32;
    let mut l1490: i32 = 0i32;
    let mut l1491: i32 = 0i32;
    let mut l1492: i32 = 0i32;
    let mut l1493: i32 = 0i32;
    let mut l1494: i32 = 0i32;
    let mut l1495: i32 = 0i32;
    let mut l1496: i32 = 0i32;
    let mut l1497: i32 = 0i32;
    let mut l1498: i32 = 0i32;
    let mut l1499: i32 = 0i32;
    let mut l1500: i64 = 0i64;
    let mut l1501: i64 = 0i64;
    let mut l1502: i32 = 0i32;
    let mut l1503: i32 = 0i32;
    let mut l1504: i32 = 0i32;
    let mut l1505: i32 = 0i32;
    let mut l1506: i32 = 0i32;
    let mut l1507: i32 = 0i32;
    let mut l1508: i32 = 0i32;
    let mut l1509: i32 = 0i32;
    let mut l1510: i32 = 0i32;
    let mut l1511: i32 = 0i32;
    let mut l1512: i32 = 0i32;
    let mut l1513: i32 = 0i32;
    let mut l1514: i64 = 0i64;
    let mut l1515: i32 = 0i32;
    let mut l1516: i32 = 0i32;
    let mut l1517: i32 = 0i32;
    let mut l1518: i32 = 0i32;
    let mut l1519: i32 = 0i32;
    let mut l1520: i32 = 0i32;
    let mut l1521: i32 = 0i32;
    let mut l1522: i32 = 0i32;
    let mut l1523: i32 = 0i32;
    let mut l1524: i32 = 0i32;
    let mut l1525: i32 = 0i32;
    let mut l1526: i32 = 0i32;
    let mut l1527: i32 = 0i32;
    let mut l1528: i32 = 0i32;
    let mut l1529: i64 = 0i64;
    let mut l1530: i64 = 0i64;
    let mut l1531: i32 = 0i32;
    let mut l1532: i32 = 0i32;
    let mut l1533: i32 = 0i32;
    let mut l1534: i32 = 0i32;
    let mut l1535: i32 = 0i32;
    let mut l1536: i32 = 0i32;
    let mut l1537: i32 = 0i32;
    let mut l1538: i32 = 0i32;
    let mut l1539: i32 = 0i32;
    let mut l1540: i32 = 0i32;
    let mut l1541: i32 = 0i32;
    let mut l1542: i32 = 0i32;
    let mut l1543: i64 = 0i64;
    let mut l1544: i32 = 0i32;
    let mut l1545: i32 = 0i32;
    let mut l1546: i32 = 0i32;
    let mut l1547: i32 = 0i32;
    let mut l1548: i32 = 0i32;
    let mut l1549: i32 = 0i32;
    let mut l1550: i32 = 0i32;
    let mut l1551: i32 = 0i32;
    let mut l1552: i32 = 0i32;
    let mut l1553: i32 = 0i32;
    let mut l1554: i32 = 0i32;
    let mut l1555: i32 = 0i32;
    let mut l1556: i32 = 0i32;
    let mut l1557: i32 = 0i32;
    let mut l1558: i32 = 0i32;
    let mut l1559: i32 = 0i32;
    let mut l1560: i32 = 0i32;
    let mut l1561: i32 = 0i32;
    let mut l1562: i32 = 0i32;
    let mut l1563: i32 = 0i32;
    let mut l1564: i32 = 0i32;
    let mut l1565: i32 = 0i32;
    let mut l1566: i32 = 0i32;
    let mut l1567: i32 = 0i32;
    let mut l1568: i32 = 0i32;
    let mut l1569: i32 = 0i32;
    let mut l1570: i64 = 0i64;
    let mut l1571: i32 = 0i32;
    let mut l1572: i32 = 0i32;
    let mut l1573: i32 = 0i32;
    let mut l1574: i64 = 0i64;
    let mut l1575: i64 = 0i64;
    let mut l1576: i64 = 0i64;
    let mut l1577: i64 = 0i64;
    let mut l1578: i32 = 0i32;
    let mut l1579: i32 = 0i32;
    let mut l1580: i32 = 0i32;
    let mut l1581: i32 = 0i32;
    let mut l1582: i32 = 0i32;
    let mut l1583: i32 = 0i32;
    let mut l1584: i32 = 0i32;
    let mut l1585: i32 = 0i32;
    let mut l1586: i32 = 0i32;
    let mut l1587: i32 = 0i32;
    let mut l1588: i32 = 0i32;
    let mut l1589: i64 = 0i64;
    let mut l1590: i32 = 0i32;
    let mut l1591: i32 = 0i32;
    let mut l1592: i32 = 0i32;
    let mut l1593: i32 = 0i32;
    let mut l1594: i32 = 0i32;
    let mut l1595: i32 = 0i32;
    let mut l1596: i32 = 0i32;
    let mut l1597: i32 = 0i32;
    let mut l1598: i32 = 0i32;
    let mut l1599: i32 = 0i32;
    let mut l1600: i32 = 0i32;
    let mut l1601: i32 = 0i32;
    let mut l1602: i32 = 0i32;
    let mut l1603: i64 = 0i64;
    let mut l1604: i64 = 0i64;
    let mut l1605: i32 = 0i32;
    let mut l1606: i32 = 0i32;
    let mut l1607: i32 = 0i32;
    let mut l1608: i32 = 0i32;
    let mut l1609: i32 = 0i32;
    let mut l1610: i32 = 0i32;
    let mut l1611: i32 = 0i32;
    let mut l1612: i32 = 0i32;
    let mut l1613: i32 = 0i32;
    let mut l1614: i64 = 0i64;
    let mut l1615: i64 = 0i64;
    let mut l1616: i32 = 0i32;
    let mut l1617: i32 = 0i32;
    let mut l1618: i32 = 0i32;
    let mut l1619: i32 = 0i32;
    let mut l1620: i32 = 0i32;
    let mut l1621: i32 = 0i32;
    let mut l1622: i32 = 0i32;
    let mut l1623: i32 = 0i32;
    let mut l1624: i32 = 0i32;
    let mut l1625: i32 = 0i32;
    let mut l1626: i64 = 0i64;
    let mut l1627: i32 = 0i32;
    let mut l1628: i32 = 0i32;
    let mut l1629: i32 = 0i32;
    let mut l1630: i32 = 0i32;
    let mut l1631: i32 = 0i32;
    let mut l1632: i32 = 0i32;
    let mut l1633: i32 = 0i32;
    let mut l1634: i32 = 0i32;
    let mut l1635: i32 = 0i32;
    let mut l1636: i32 = 0i32;
    let mut l1637: i64 = 0i64;
    let mut l1638: i64 = 0i64;
    let mut l1639: i32 = 0i32;
    let mut l1640: i32 = 0i32;
    let mut l1641: i32 = 0i32;
    let mut l1642: i32 = 0i32;
    let mut l1643: i32 = 0i32;
    let mut l1644: i32 = 0i32;
    let mut l1645: i32 = 0i32;
    let mut l1646: i32 = 0i32;
    let mut l1647: i32 = 0i32;
    let mut l1648: i32 = 0i32;
    let mut l1649: i32 = 0i32;
    let mut l1650: i32 = 0i32;
    let mut l1651: i32 = 0i32;
    let mut l1652: i32 = 0i32;
    let mut l1653: i32 = 0i32;
    let mut l1654: i32 = 0i32;
    let mut l1655: i32 = 0i32;
    let mut l1656: i32 = 0i32;
    let mut l1657: i32 = 0i32;
    let mut l1658: i32 = 0i32;
    let mut l1659: i32 = 0i32;
    let mut l1660: i32 = 0i32;
    let mut l1661: i32 = 0i32;
    let mut l1662: i32 = 0i32;
    let mut l1663: i64 = 0i64;
    let mut l1664: i64 = 0i64;
    let mut l1665: i32 = 0i32;
    let mut l1666: i32 = 0i32;
    let mut l1667: i32 = 0i32;
    let mut l1668: i32 = 0i32;
    let mut l1669: i32 = 0i32;
    let mut l1670: i32 = 0i32;
    let mut l1671: i32 = 0i32;
    let mut l1672: i32 = 0i32;
    let mut l1673: i32 = 0i32;
    let mut l1674: i64 = 0i64;
    let mut l1675: i32 = 0i32;
    let mut l1676: i32 = 0i32;
    let mut l1677: i32 = 0i32;
    let mut l1678: i32 = 0i32;
    let mut l1679: i32 = 0i32;
    let mut l1680: i32 = 0i32;
    let mut l1681: i32 = 0i32;
    let mut l1682: i32 = 0i32;
    let mut l1683: i32 = 0i32;
    let mut l1684: i32 = 0i32;
    let mut l1685: i64 = 0i64;
    let mut l1686: i32 = 0i32;
    let mut l1687: i32 = 0i32;
    let mut l1688: i32 = 0i32;
    let mut l1689: i32 = 0i32;
    let mut l1690: i32 = 0i32;
    let mut l1691: i32 = 0i32;
    let mut l1692: i32 = 0i32;
    let mut l1693: i32 = 0i32;
    let mut l1694: i32 = 0i32;
    let mut l1695: i32 = 0i32;
    let mut l1696: i64 = 0i64;
    let mut l1697: i64 = 0i64;
    let mut l1698: i32 = 0i32;
    let mut l1699: i32 = 0i32;
    let mut l1700: i32 = 0i32;
    let mut l1701: i32 = 0i32;
    let mut l1702: i32 = 0i32;
    let mut l1703: i32 = 0i32;
    let mut l1704: i32 = 0i32;
    let mut l1705: i32 = 0i32;
    let mut l1706: i32 = 0i32;
    let mut l1707: i32 = 0i32;
    let mut l1708: i32 = 0i32;
    let mut l1709: i32 = 0i32;
    let mut l1710: i32 = 0i32;
    let mut l1711: i32 = 0i32;
    let mut l1712: i32 = 0i32;
    let mut l1713: i32 = 0i32;
    let mut l1714: i32 = 0i32;
    let mut l1715: i32 = 0i32;
    let mut l1716: i32 = 0i32;
    let mut l1717: i32 = 0i32;
    let mut l1718: i32 = 0i32;
    let mut l1719: i32 = 0i32;
    let mut l1720: i32 = 0i32;
    let mut l1721: i32 = 0i32;
    let mut l1722: i32 = 0i32;
    let mut l1723: i32 = 0i32;
    let mut l1724: i32 = 0i32;
    let mut l1725: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l1, host)?;
    l3 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l3, 0u32)?;
    'blk_1: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l4 = l0;
            l5 = 1i32;
            l6 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l7 = s_i32_0;
            ops::i32_store(vm, 0, l7, 0u32, l4)?;
            ops::i32_store8(vm, 0, l7, 4u32, l5)?;
            ops::i32_store(vm, 0, l7, 8u32, l6)?;
            l8 = l7;
            return Ok(l8);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l3, 4u32)?;
    l9 = s_i32_0;
    l10 = l0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, 16i64, host)?;
    l11 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l13 = s_i32_0;
    ops::i32_store(vm, 0, l13, 0u32, ops::i32_add(l13, 16i32))?;
    ops::i32_store(vm, 0, l13, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l13, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l13, 12u32, 1i32)?;
    l12 = l13;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l15 = s_i32_0;
    ops::i32_store(vm, 0, l15, 0u32, ops::i32_add(l15, 16i32))?;
    ops::i32_store(vm, 0, l15, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l15, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l15, 12u32, 1i32)?;
    l14 = l15;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, 8i64, host)?;
    l16 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, 16i64, host)?;
    l17 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l19 = s_i32_0;
    ops::i32_store(vm, 0, l19, 0u32, ops::i32_add(l19, 16i32))?;
    ops::i32_store(vm, 0, l19, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l19, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l19, 12u32, 1i32)?;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l19, 64i64, host)?;
    l18 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l21 = s_i32_0;
    ops::i32_store(vm, 0, l21, 0u32, ops::i32_add(l21, 16i32))?;
    ops::i32_store(vm, 0, l21, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l21, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l21, 12u32, 1i32)?;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l21, 64i64, host)?;
    l20 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l23 = s_i32_0;
    ops::i32_store(vm, 0, l23, 0u32, ops::i32_add(l23, 16i32))?;
    ops::i32_store(vm, 0, l23, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l23, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l23, 12u32, 1i32)?;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l23, 64i64, host)?;
    l22 = s_i32_0;
    l24 = l9;
    s_i32_0 = ops::i32_load(vm, 0, l24, 0u32)?;
    l25 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l24, 4u32)?;
    l26 = s_i32_0;
    l27 = 0i32;
    'blk_2: {
        'blk_3: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l27, l26) != 0 {
                break 'blk_2;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l25, ops::i32_mul(l27, 4i32)), 0u32)?;
            l28 = s_i32_0;
            'blk_4: {
                s_i32_0 = ops::i32_load(vm, 0, l28, 28u32)?;
                l29 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l29, 0u32)?;
                l30 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l29, 4u32)?;
                l31 = s_i32_0;
                l32 = 0i32;
                'blk_5: {
                    'blk_6: loop {
                        vm.deduct_1(host)?;
                        if ops::i32_ge_u(l32, l31) != 0 {
                            break 'blk_5;
                        }
                        s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l30, ops::i32_mul(l32, 4i32)), 0u32)?;
                        l33 = s_i32_0;
                        'blk_7: {
                            s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 5usize, l33, host)?;
                            l34 = s_i64_0;
                            l35 = l34;
                            s_i32_1 = ops::i32_load(vm, 0, l20, 4u32)?;
                            'blk_8: {
                                if ops::i64_lt_u(l35, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                    l36 = 1i32;
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l20, l35, host)?;
                                    l37 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                    l38 = s_i32_0;
                                    ops::i32_store8(vm, 0, l38, 0u32, l36)?;
                                    ops::i32_store(vm, 0, l38, 4u32, l37)?;
                                    s_i32_0 = l38;
                                } else {
                                    l39 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l40 = s_i32_0;
                                    ops::i32_store(vm, 0, l40, 0u32, ops::i32_add(l40, 16i32))?;
                                    ops::i32_store(vm, 0, l40, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l40, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l40, 12u32, 1i32)?;
                                    l41 = l40;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                    l42 = s_i32_0;
                                    ops::i32_store8(vm, 0, l42, 0u32, l39)?;
                                    ops::i32_store(vm, 0, l42, 4u32, l41)?;
                                    s_i32_0 = l42;
                                }
                            }
                            l43 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l43, 0u32)?;
                            'blk_9: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l43, 4u32)?;
                                    l44 = s_i32_0;
                                    s_i32_0 = l44;
                                } else {
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l45 = s_i32_0;
                                    ops::i32_store(vm, 0, l45, 0u32, ops::i32_add(l45, 16i32))?;
                                    ops::i32_store(vm, 0, l45, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l45, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l45, 12u32, 1i32)?;
                                    s_i32_0 = l45;
                                }
                            }
                            l46 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l46, l33, host)?;
                            'blk_10: {
                                if ops::i32_eqz(s_i32_0) != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l46, 4u32)?;
                                    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, ops::i64_add(ops::i64_extend_i32_u(s_i32_0), 1i64), host)?;
                                    l47 = s_i32_0;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l47, l46, host)?;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l47, l33, host)?;
                                    l48 = l34;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l47, host)?;
                                    l49 = s_i32_0;
                                    s_i32_1 = ops::i32_load(vm, 0, l20, 4u32)?;
                                    'blk_11: {
                                        if ops::i64_lt_u(l48, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                            dispatch.call_p_i32_i64_i32_ret_void(vm, c_map, 11usize, l20, l48, l49, host)?;
                                            l50 = 1i32;
                                            l51 = 0i32;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                            l52 = s_i32_0;
                                            ops::i32_store8(vm, 0, l52, 0u32, l50)?;
                                            ops::i32_store8(vm, 0, l52, 1u32, l51)?;
                                            s_i32_0 = l52;
                                        } else {
                                            l53 = 0i32;
                                            l54 = 2i32;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                            l55 = s_i32_0;
                                            ops::i32_store8(vm, 0, l55, 0u32, l53)?;
                                            ops::i32_store8(vm, 0, l55, 1u32, l54)?;
                                            s_i32_0 = l55;
                                        }
                                    }
                                    l56 = s_i32_0;
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l56, 0u32)?;
                                    'blk_12: {
                                        if s_i32_0 != 0 {
                                        } else {
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l56, 1u32)?;
                                            l57 = s_i32_0;
                                        }
                                    }
                                } else {
                                }
                            }
                            l58 = l34;
                            s_i32_1 = ops::i32_load(vm, 0, l22, 4u32)?;
                            'blk_13: {
                                if ops::i64_lt_u(l58, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                    l59 = 1i32;
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l22, l58, host)?;
                                    l60 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                    l61 = s_i32_0;
                                    ops::i32_store8(vm, 0, l61, 0u32, l59)?;
                                    ops::i32_store(vm, 0, l61, 4u32, l60)?;
                                    s_i32_0 = l61;
                                } else {
                                    l62 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l63 = s_i32_0;
                                    ops::i32_store(vm, 0, l63, 0u32, ops::i32_add(l63, 16i32))?;
                                    ops::i32_store(vm, 0, l63, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l63, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l63, 12u32, 1i32)?;
                                    l64 = l63;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                    l65 = s_i32_0;
                                    ops::i32_store8(vm, 0, l65, 0u32, l62)?;
                                    ops::i32_store(vm, 0, l65, 4u32, l64)?;
                                    s_i32_0 = l65;
                                }
                            }
                            l66 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l66, 0u32)?;
                            'blk_14: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l66, 4u32)?;
                                    l67 = s_i32_0;
                                    s_i32_0 = l67;
                                } else {
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l68 = s_i32_0;
                                    ops::i32_store(vm, 0, l68, 0u32, ops::i32_add(l68, 16i32))?;
                                    ops::i32_store(vm, 0, l68, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l68, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l68, 12u32, 1i32)?;
                                    s_i32_0 = l68;
                                }
                            }
                            l69 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l69, l33, host)?;
                            'blk_15: {
                                if ops::i32_eqz(s_i32_0) != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l69, 4u32)?;
                                    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, ops::i64_add(ops::i64_extend_i32_u(s_i32_0), 1i64), host)?;
                                    l70 = s_i32_0;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l70, l69, host)?;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l70, l33, host)?;
                                    l71 = l34;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l70, host)?;
                                    l72 = s_i32_0;
                                    s_i32_1 = ops::i32_load(vm, 0, l22, 4u32)?;
                                    'blk_16: {
                                        if ops::i64_lt_u(l71, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                            dispatch.call_p_i32_i64_i32_ret_void(vm, c_map, 11usize, l22, l71, l72, host)?;
                                            l73 = 1i32;
                                            l74 = 0i32;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                            l75 = s_i32_0;
                                            ops::i32_store8(vm, 0, l75, 0u32, l73)?;
                                            ops::i32_store8(vm, 0, l75, 1u32, l74)?;
                                            s_i32_0 = l75;
                                        } else {
                                            l76 = 0i32;
                                            l77 = 2i32;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                            l78 = s_i32_0;
                                            ops::i32_store8(vm, 0, l78, 0u32, l76)?;
                                            ops::i32_store8(vm, 0, l78, 1u32, l77)?;
                                            s_i32_0 = l78;
                                        }
                                    }
                                    l79 = s_i32_0;
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l79, 0u32)?;
                                    'blk_17: {
                                        if s_i32_0 != 0 {
                                        } else {
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l79, 1u32)?;
                                            l80 = s_i32_0;
                                        }
                                    }
                                } else {
                                }
                            }
                        }
                        l32 = ops::i32_add(l32, 1i32);
                        continue 'blk_6;
                        break 'blk_6;
                    }
                }
                s_i32_0 = ops::i32_load(vm, 0, l28, 20u32)?;
                l81 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l81, 0u32)?;
                l82 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l81, 4u32)?;
                l83 = s_i32_0;
                l84 = 0i32;
                'blk_18: {
                    'blk_19: loop {
                        vm.deduct_1(host)?;
                        if ops::i32_ge_u(l84, l83) != 0 {
                            break 'blk_18;
                        }
                        s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l82, ops::i32_mul(l84, 4i32)), 0u32)?;
                        l85 = s_i32_0;
                        'blk_20: {
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, l14, l85, host)?;
                            'blk_21: {
                                if ops::i32_eqz(s_i32_0) != 0 {
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, l14, l85, host)?;
                                    l14 = s_i32_0;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l16, l85, host)?;
                                } else {
                                }
                            }
                        }
                        l84 = ops::i32_add(l84, 1i32);
                        continue 'blk_19;
                        break 'blk_19;
                    }
                }
                s_i32_0 = ops::i32_load(vm, 0, l28, 32u32)?;
                l86 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l86, 0u32)?;
                l87 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l86, 4u32)?;
                l88 = s_i32_0;
                l89 = 0i32;
                'blk_22: {
                    'blk_23: loop {
                        vm.deduct_1(host)?;
                        if ops::i32_ge_u(l89, l88) != 0 {
                            break 'blk_22;
                        }
                        s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l87, ops::i32_mul(l89, 4i32)), 0u32)?;
                        l90 = s_i32_0;
                        'blk_24: {
                            s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 5usize, l90, host)?;
                            l91 = s_i64_0;
                            l92 = l91;
                            s_i32_1 = ops::i32_load(vm, 0, l18, 4u32)?;
                            'blk_25: {
                                if ops::i64_lt_u(l92, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                    l93 = 1i32;
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l18, l92, host)?;
                                    l94 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                    l95 = s_i32_0;
                                    ops::i32_store8(vm, 0, l95, 0u32, l93)?;
                                    ops::i32_store(vm, 0, l95, 4u32, l94)?;
                                    s_i32_0 = l95;
                                } else {
                                    l96 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l97 = s_i32_0;
                                    ops::i32_store(vm, 0, l97, 0u32, ops::i32_add(l97, 16i32))?;
                                    ops::i32_store(vm, 0, l97, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l97, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l97, 12u32, 1i32)?;
                                    l98 = l97;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                    l99 = s_i32_0;
                                    ops::i32_store8(vm, 0, l99, 0u32, l96)?;
                                    ops::i32_store(vm, 0, l99, 4u32, l98)?;
                                    s_i32_0 = l99;
                                }
                            }
                            l100 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l100, 0u32)?;
                            'blk_26: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l100, 4u32)?;
                                    l101 = s_i32_0;
                                    s_i32_0 = l101;
                                } else {
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l102 = s_i32_0;
                                    ops::i32_store(vm, 0, l102, 0u32, ops::i32_add(l102, 16i32))?;
                                    ops::i32_store(vm, 0, l102, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l102, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l102, 12u32, 1i32)?;
                                    s_i32_0 = l102;
                                }
                            }
                            l103 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l103, l90, host)?;
                            'blk_27: {
                                if ops::i32_eqz(s_i32_0) != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l103, 4u32)?;
                                    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, ops::i64_add(ops::i64_extend_i32_u(s_i32_0), 1i64), host)?;
                                    l104 = s_i32_0;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l104, l103, host)?;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l104, l90, host)?;
                                    l105 = l91;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l104, host)?;
                                    l106 = s_i32_0;
                                    s_i32_1 = ops::i32_load(vm, 0, l18, 4u32)?;
                                    'blk_28: {
                                        if ops::i64_lt_u(l105, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                            dispatch.call_p_i32_i64_i32_ret_void(vm, c_map, 11usize, l18, l105, l106, host)?;
                                            l107 = 1i32;
                                            l108 = 0i32;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                            l109 = s_i32_0;
                                            ops::i32_store8(vm, 0, l109, 0u32, l107)?;
                                            ops::i32_store8(vm, 0, l109, 1u32, l108)?;
                                            s_i32_0 = l109;
                                        } else {
                                            l110 = 0i32;
                                            l111 = 2i32;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                            l112 = s_i32_0;
                                            ops::i32_store8(vm, 0, l112, 0u32, l110)?;
                                            ops::i32_store8(vm, 0, l112, 1u32, l111)?;
                                            s_i32_0 = l112;
                                        }
                                    }
                                    l113 = s_i32_0;
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l113, 0u32)?;
                                    'blk_29: {
                                        if s_i32_0 != 0 {
                                        } else {
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l113, 1u32)?;
                                            l114 = s_i32_0;
                                        }
                                    }
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l17, l90, host)?;
                                } else {
                                }
                            }
                        }
                        l89 = ops::i32_add(l89, 1i32);
                        continue 'blk_23;
                        break 'blk_23;
                    }
                }
            }
            l27 = ops::i32_add(l27, 1i32);
            continue 'blk_3;
            break 'blk_3;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l22, host)?;
    l115 = s_i32_0;
    l116 = 0i64;
    l117 = 0i64;
    'blk_30: {
        'blk_31: loop {
            vm.deduct_1(host)?;
            s_i32_1 = ops::i32_load(vm, 0, l16, 4u32)?;
            'blk_32: {
                if ops::i64_lt_u(l116, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_1 = ops::i32_load(vm, 0, l17, 4u32)?;
                    s_i32_0 = ops::i64_lt_u(l117, ops::i64_extend_i32_u(s_i32_1));
                }
            }
            if ops::i32_eqz(s_i32_0) != 0 {
                break 'blk_30;
            }
            'blk_33: {
                'blk_34: loop {
                    vm.deduct_1(host)?;
                    s_i32_1 = ops::i32_load(vm, 0, l16, 4u32)?;
                    if ops::i32_eqz(ops::i64_lt_u(l116, ops::i64_extend_i32_u(s_i32_1))) != 0 {
                        break 'blk_33;
                    }
                    l118 = l116;
                    s_i32_1 = ops::i32_load(vm, 0, l16, 4u32)?;
                    'blk_35: {
                        if ops::i64_lt_u(l118, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                            l119 = 1i32;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l16, l118, host)?;
                            l120 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                            l121 = s_i32_0;
                            ops::i32_store8(vm, 0, l121, 0u32, l119)?;
                            ops::i32_store(vm, 0, l121, 4u32, l120)?;
                            s_i32_0 = l121;
                        } else {
                            l122 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l123 = s_i32_0;
                            ops::i32_store(vm, 0, l123, 0u32, ops::i32_add(l123, 16i32))?;
                            ops::i32_store(vm, 0, l123, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l123, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l123, 12u32, 1i32)?;
                            l124 = l123;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                            l125 = s_i32_0;
                            ops::i32_store8(vm, 0, l125, 0u32, l122)?;
                            ops::i32_store(vm, 0, l125, 4u32, l124)?;
                            s_i32_0 = l125;
                        }
                    }
                    l126 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l126, 0u32)?;
                    'blk_36: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l126, 4u32)?;
                            l127 = s_i32_0;
                            s_i32_0 = l127;
                        } else {
                            break 'blk_33;
                        }
                    }
                    l128 = s_i32_0;
                    l116 = ops::i64_add(l116, 1i64);
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, l12, l128, host)?;
                    'blk_37: {
                        if s_i32_0 != 0 {
                            continue 'blk_34;
                        } else {
                        }
                    }
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, l12, l128, host)?;
                    l12 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 14usize, l128, host)?;
                    l129 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 15usize, l10, l129, l2, host)?;
                    l130 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l130, 0u32)?;
                    l10 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l130, 4u32)?;
                    'blk_38: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l131 = l10;
                            l132 = 0i32;
                            s_i32_0 = ops::i32_load(vm, 0, l130, 12u32)?;
                            l133 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                            l134 = s_i32_0;
                            ops::i32_store(vm, 0, l134, 0u32, l131)?;
                            ops::i32_store8(vm, 0, l134, 4u32, l132)?;
                            ops::i32_store(vm, 0, l134, 8u32, l133)?;
                            l135 = l134;
                            return Ok(l135);
                        } else {
                        }
                    }
                    s_i32_0 = ops::i32_load(vm, 0, l130, 8u32)?;
                    l136 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l136, 0u32)?;
                    l137 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l136, 4u32)?;
                    l138 = s_i32_0;
                    l139 = 0i32;
                    'blk_39: {
                        'blk_40: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_ge_u(l139, l138) != 0 {
                                break 'blk_39;
                            }
                            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l137, ops::i32_mul(l139, 4i32)), 0u32)?;
                            l140 = s_i32_0;
                            'blk_41: {
                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l11, l140, host)?;
                                s_i32_0 = ops::i32_load(vm, 0, l140, 28u32)?;
                                l141 = s_i32_0;
                                s_i32_0 = ops::i32_load(vm, 0, l141, 0u32)?;
                                l142 = s_i32_0;
                                s_i32_0 = ops::i32_load(vm, 0, l141, 4u32)?;
                                l143 = s_i32_0;
                                l144 = 0i32;
                                'blk_42: {
                                    'blk_43: loop {
                                        vm.deduct_1(host)?;
                                        if ops::i32_ge_u(l144, l143) != 0 {
                                            break 'blk_42;
                                        }
                                        s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l142, ops::i32_mul(l144, 4i32)), 0u32)?;
                                        l145 = s_i32_0;
                                        'blk_44: {
                                            s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 5usize, l145, host)?;
                                            l146 = s_i64_0;
                                            l147 = l146;
                                            s_i32_1 = ops::i32_load(vm, 0, l20, 4u32)?;
                                            'blk_45: {
                                                if ops::i64_lt_u(l147, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                    l148 = 1i32;
                                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l20, l147, host)?;
                                                    l149 = s_i32_0;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                                    l150 = s_i32_0;
                                                    ops::i32_store8(vm, 0, l150, 0u32, l148)?;
                                                    ops::i32_store(vm, 0, l150, 4u32, l149)?;
                                                    s_i32_0 = l150;
                                                } else {
                                                    l151 = 0i32;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                    l152 = s_i32_0;
                                                    ops::i32_store(vm, 0, l152, 0u32, ops::i32_add(l152, 16i32))?;
                                                    ops::i32_store(vm, 0, l152, 4u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l152, 8u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l152, 12u32, 1i32)?;
                                                    l153 = l152;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                                    l154 = s_i32_0;
                                                    ops::i32_store8(vm, 0, l154, 0u32, l151)?;
                                                    ops::i32_store(vm, 0, l154, 4u32, l153)?;
                                                    s_i32_0 = l154;
                                                }
                                            }
                                            l155 = s_i32_0;
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l155, 0u32)?;
                                            'blk_46: {
                                                if s_i32_0 != 0 {
                                                    s_i32_0 = ops::i32_load(vm, 0, l155, 4u32)?;
                                                    l156 = s_i32_0;
                                                    s_i32_0 = l156;
                                                } else {
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                    l157 = s_i32_0;
                                                    ops::i32_store(vm, 0, l157, 0u32, ops::i32_add(l157, 16i32))?;
                                                    ops::i32_store(vm, 0, l157, 4u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l157, 8u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l157, 12u32, 1i32)?;
                                                    s_i32_0 = l157;
                                                }
                                            }
                                            l158 = s_i32_0;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l158, l145, host)?;
                                            'blk_47: {
                                                if ops::i32_eqz(s_i32_0) != 0 {
                                                    s_i32_0 = ops::i32_load(vm, 0, l158, 4u32)?;
                                                    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, ops::i64_add(ops::i64_extend_i32_u(s_i32_0), 1i64), host)?;
                                                    l159 = s_i32_0;
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l159, l158, host)?;
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l159, l145, host)?;
                                                    l160 = l146;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l159, host)?;
                                                    l161 = s_i32_0;
                                                    s_i32_1 = ops::i32_load(vm, 0, l20, 4u32)?;
                                                    'blk_48: {
                                                        if ops::i64_lt_u(l160, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                            dispatch.call_p_i32_i64_i32_ret_void(vm, c_map, 11usize, l20, l160, l161, host)?;
                                                            l162 = 1i32;
                                                            l163 = 0i32;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                                            l164 = s_i32_0;
                                                            ops::i32_store8(vm, 0, l164, 0u32, l162)?;
                                                            ops::i32_store8(vm, 0, l164, 1u32, l163)?;
                                                            s_i32_0 = l164;
                                                        } else {
                                                            l165 = 0i32;
                                                            l166 = 2i32;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                                            l167 = s_i32_0;
                                                            ops::i32_store8(vm, 0, l167, 0u32, l165)?;
                                                            ops::i32_store8(vm, 0, l167, 1u32, l166)?;
                                                            s_i32_0 = l167;
                                                        }
                                                    }
                                                    l168 = s_i32_0;
                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l168, 0u32)?;
                                                    'blk_49: {
                                                        if s_i32_0 != 0 {
                                                        } else {
                                                            s_i32_0 = ops::i32_load8_u(vm, 0, l168, 1u32)?;
                                                            l169 = s_i32_0;
                                                        }
                                                    }
                                                } else {
                                                }
                                            }
                                        }
                                        l144 = ops::i32_add(l144, 1i32);
                                        continue 'blk_43;
                                        break 'blk_43;
                                    }
                                }
                                s_i32_0 = ops::i32_load(vm, 0, l140, 20u32)?;
                                l170 = s_i32_0;
                                s_i32_0 = ops::i32_load(vm, 0, l170, 0u32)?;
                                l171 = s_i32_0;
                                s_i32_0 = ops::i32_load(vm, 0, l170, 4u32)?;
                                l172 = s_i32_0;
                                l173 = 0i32;
                                'blk_50: {
                                    'blk_51: loop {
                                        vm.deduct_1(host)?;
                                        if ops::i32_ge_u(l173, l172) != 0 {
                                            break 'blk_50;
                                        }
                                        s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l171, ops::i32_mul(l173, 4i32)), 0u32)?;
                                        l174 = s_i32_0;
                                        'blk_52: {
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, l14, l174, host)?;
                                            'blk_53: {
                                                if ops::i32_eqz(s_i32_0) != 0 {
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, l14, l174, host)?;
                                                    l14 = s_i32_0;
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l16, l174, host)?;
                                                } else {
                                                }
                                            }
                                        }
                                        l173 = ops::i32_add(l173, 1i32);
                                        continue 'blk_51;
                                        break 'blk_51;
                                    }
                                }
                                s_i32_0 = ops::i32_load(vm, 0, l140, 32u32)?;
                                l175 = s_i32_0;
                                s_i32_0 = ops::i32_load(vm, 0, l175, 0u32)?;
                                l176 = s_i32_0;
                                s_i32_0 = ops::i32_load(vm, 0, l175, 4u32)?;
                                l177 = s_i32_0;
                                l178 = 0i32;
                                'blk_54: {
                                    'blk_55: loop {
                                        vm.deduct_1(host)?;
                                        if ops::i32_ge_u(l178, l177) != 0 {
                                            break 'blk_54;
                                        }
                                        s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l176, ops::i32_mul(l178, 4i32)), 0u32)?;
                                        l179 = s_i32_0;
                                        'blk_56: {
                                            s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 5usize, l179, host)?;
                                            l180 = s_i64_0;
                                            l181 = l180;
                                            s_i32_1 = ops::i32_load(vm, 0, l18, 4u32)?;
                                            'blk_57: {
                                                if ops::i64_lt_u(l181, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                    l182 = 1i32;
                                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l18, l181, host)?;
                                                    l183 = s_i32_0;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                                    l184 = s_i32_0;
                                                    ops::i32_store8(vm, 0, l184, 0u32, l182)?;
                                                    ops::i32_store(vm, 0, l184, 4u32, l183)?;
                                                    s_i32_0 = l184;
                                                } else {
                                                    l185 = 0i32;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                    l186 = s_i32_0;
                                                    ops::i32_store(vm, 0, l186, 0u32, ops::i32_add(l186, 16i32))?;
                                                    ops::i32_store(vm, 0, l186, 4u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l186, 8u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l186, 12u32, 1i32)?;
                                                    l187 = l186;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                                    l188 = s_i32_0;
                                                    ops::i32_store8(vm, 0, l188, 0u32, l185)?;
                                                    ops::i32_store(vm, 0, l188, 4u32, l187)?;
                                                    s_i32_0 = l188;
                                                }
                                            }
                                            l189 = s_i32_0;
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l189, 0u32)?;
                                            'blk_58: {
                                                if s_i32_0 != 0 {
                                                    s_i32_0 = ops::i32_load(vm, 0, l189, 4u32)?;
                                                    l190 = s_i32_0;
                                                    s_i32_0 = l190;
                                                } else {
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                    l191 = s_i32_0;
                                                    ops::i32_store(vm, 0, l191, 0u32, ops::i32_add(l191, 16i32))?;
                                                    ops::i32_store(vm, 0, l191, 4u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l191, 8u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l191, 12u32, 1i32)?;
                                                    s_i32_0 = l191;
                                                }
                                            }
                                            l192 = s_i32_0;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l192, l179, host)?;
                                            'blk_59: {
                                                if ops::i32_eqz(s_i32_0) != 0 {
                                                    s_i32_0 = ops::i32_load(vm, 0, l192, 4u32)?;
                                                    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, ops::i64_add(ops::i64_extend_i32_u(s_i32_0), 1i64), host)?;
                                                    l193 = s_i32_0;
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l193, l192, host)?;
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l193, l179, host)?;
                                                    l194 = l180;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l193, host)?;
                                                    l195 = s_i32_0;
                                                    s_i32_1 = ops::i32_load(vm, 0, l18, 4u32)?;
                                                    'blk_60: {
                                                        if ops::i64_lt_u(l194, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                            dispatch.call_p_i32_i64_i32_ret_void(vm, c_map, 11usize, l18, l194, l195, host)?;
                                                            l196 = 1i32;
                                                            l197 = 0i32;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                                            l198 = s_i32_0;
                                                            ops::i32_store8(vm, 0, l198, 0u32, l196)?;
                                                            ops::i32_store8(vm, 0, l198, 1u32, l197)?;
                                                            s_i32_0 = l198;
                                                        } else {
                                                            l199 = 0i32;
                                                            l200 = 2i32;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                                            l201 = s_i32_0;
                                                            ops::i32_store8(vm, 0, l201, 0u32, l199)?;
                                                            ops::i32_store8(vm, 0, l201, 1u32, l200)?;
                                                            s_i32_0 = l201;
                                                        }
                                                    }
                                                    l202 = s_i32_0;
                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l202, 0u32)?;
                                                    'blk_61: {
                                                        if s_i32_0 != 0 {
                                                        } else {
                                                            s_i32_0 = ops::i32_load8_u(vm, 0, l202, 1u32)?;
                                                            l203 = s_i32_0;
                                                        }
                                                    }
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l17, l179, host)?;
                                                } else {
                                                }
                                            }
                                        }
                                        l178 = ops::i32_add(l178, 1i32);
                                        continue 'blk_55;
                                        break 'blk_55;
                                    }
                                }
                            }
                            l139 = ops::i32_add(l139, 1i32);
                            continue 'blk_40;
                            break 'blk_40;
                        }
                    }
                    continue 'blk_34;
                    break 'blk_34;
                }
            }
            s_i32_1 = ops::i32_load(vm, 0, l17, 4u32)?;
            'blk_62: {
                if ops::i64_lt_u(l117, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    l204 = l117;
                    s_i32_1 = ops::i32_load(vm, 0, l17, 4u32)?;
                    'blk_63: {
                        if ops::i64_lt_u(l204, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                            l205 = 1i32;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l17, l204, host)?;
                            l206 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                            l207 = s_i32_0;
                            ops::i32_store8(vm, 0, l207, 0u32, l205)?;
                            ops::i32_store(vm, 0, l207, 4u32, l206)?;
                            s_i32_0 = l207;
                        } else {
                            l208 = 0i32;
                            l209 = 0i64;
                            l210 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l211 = s_i32_0;
                            ops::i64_store(vm, 0, l211, 0u32, l209)?;
                            ops::i64_store(vm, 0, l211, 8u32, l210)?;
                            l212 = l211;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                            l213 = s_i32_0;
                            ops::i32_store8(vm, 0, l213, 0u32, l208)?;
                            ops::i32_store(vm, 0, l213, 4u32, l212)?;
                            s_i32_0 = l213;
                        }
                    }
                    l214 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l214, 0u32)?;
                    'blk_64: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l214, 4u32)?;
                            l215 = s_i32_0;
                            s_i32_0 = l215;
                        } else {
                            l216 = 0i64;
                            l217 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l218 = s_i32_0;
                            ops::i64_store(vm, 0, l218, 0u32, l216)?;
                            ops::i64_store(vm, 0, l218, 8u32, l217)?;
                            s_i32_0 = l218;
                        }
                    }
                    l219 = s_i32_0;
                    l117 = ops::i64_add(l117, 1i64);
                    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 5usize, l219, host)?;
                    l220 = s_i64_0;
                    s_i32_1 = ops::i32_load(vm, 0, l20, 4u32)?;
                    'blk_65: {
                        if ops::i64_lt_u(l220, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                            l221 = 1i32;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l20, l220, host)?;
                            l222 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                            l223 = s_i32_0;
                            ops::i32_store8(vm, 0, l223, 0u32, l221)?;
                            ops::i32_store(vm, 0, l223, 4u32, l222)?;
                            s_i32_0 = l223;
                        } else {
                            l224 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l225 = s_i32_0;
                            ops::i32_store(vm, 0, l225, 0u32, ops::i32_add(l225, 16i32))?;
                            ops::i32_store(vm, 0, l225, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l225, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l225, 12u32, 1i32)?;
                            l226 = l225;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                            l227 = s_i32_0;
                            ops::i32_store8(vm, 0, l227, 0u32, l224)?;
                            ops::i32_store(vm, 0, l227, 4u32, l226)?;
                            s_i32_0 = l227;
                        }
                    }
                    l228 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l228, 0u32)?;
                    'blk_66: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l228, 4u32)?;
                            l229 = s_i32_0;
                            s_i32_0 = l229;
                        } else {
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l230 = s_i32_0;
                            ops::i32_store(vm, 0, l230, 0u32, ops::i32_add(l230, 16i32))?;
                            ops::i32_store(vm, 0, l230, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l230, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l230, 12u32, 1i32)?;
                            s_i32_0 = l230;
                        }
                    }
                    l231 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l231, l219, host)?;
                    'blk_67: {
                        if s_i32_0 != 0 {
                            continue 'blk_31;
                        } else {
                        }
                    }
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 16usize, l219, host)?;
                    l232 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 17usize, l10, l232, host)?;
                    l233 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l233, 0u32)?;
                    l10 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l233, 4u32)?;
                    'blk_68: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l234 = l10;
                            l235 = 0i32;
                            s_i32_0 = ops::i32_load(vm, 0, l233, 12u32)?;
                            l236 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                            l237 = s_i32_0;
                            ops::i32_store(vm, 0, l237, 0u32, l234)?;
                            ops::i32_store8(vm, 0, l237, 4u32, l235)?;
                            ops::i32_store(vm, 0, l237, 8u32, l236)?;
                            l238 = l237;
                            return Ok(l238);
                        } else {
                        }
                    }
                    s_i32_0 = ops::i32_load8_u(vm, 0, l233, 5u32)?;
                    'blk_69: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l233, 8u32)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 18usize, s_i32_0, host)?;
                            l239 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, l14, l239, host)?;
                            'blk_70: {
                                if ops::i32_eqz(s_i32_0) != 0 {
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, l14, l239, host)?;
                                    l14 = s_i32_0;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l16, l239, host)?;
                                } else {
                                }
                            }
                            continue 'blk_31;
                        } else {
                        }
                    }
                    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 19usize, l10, l232, l2, host)?;
                    l240 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l240, 0u32)?;
                    l10 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l240, 4u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 20usize, s_i32_0, 2i32, host)?;
                    'blk_71: {
                        if s_i32_0 != 0 {
                            l241 = l10;
                            l242 = 0i32;
                            s_i32_0 = ops::i32_load(vm, 0, l240, 8u32)?;
                            l243 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                            l244 = s_i32_0;
                            ops::i32_store(vm, 0, l244, 0u32, l241)?;
                            ops::i32_store8(vm, 0, l244, 4u32, l242)?;
                            ops::i32_store(vm, 0, l244, 8u32, l243)?;
                            l245 = l244;
                            return Ok(l245);
                        } else {
                        }
                    }
                    s_i32_0 = ops::i32_load8_u(vm, 0, l240, 4u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 21usize, s_i32_0, 1i32, host)?;
                    'blk_72: {
                        if s_i32_0 != 0 {
                            continue 'blk_31;
                        } else {
                        }
                    }
                    s_i32_0 = ops::i32_load(vm, 0, l240, 8u32)?;
                    l246 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 22usize, l246, host)?;
                    l247 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l247, 4u32)?;
                    vm.deduct_1(host)?;
                    'blk_73: {
                        if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                            s_i32_2 = vm.get_mapped_i32(g_map, 0usize)?;
                            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 23usize, l247, 0i64, s_i32_2, host)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 24usize, s_i32_0, host)?;
                            s_i32_0 = ops::i32_eq(s_i32_0, 2240i32);
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    'blk_74: {
                        if s_i32_0 != 0 {
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 25usize, l219, host)?;
                            l248 = ops::i32_eqz(s_i32_0);
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l250 = s_i32_0;
                            ops::i32_store(vm, 0, l250, 0u32, ops::i32_add(l250, 16i32))?;
                            ops::i32_store(vm, 0, l250, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l250, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l250, 12u32, 1i32)?;
                            l249 = l250;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 25usize, l219, host)?;
                            'blk_75: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 26usize, l10, l219, host)?;
                                    l251 = s_i32_0;
                                    s_i32_0 = ops::i32_load(vm, 0, l251, 0u32)?;
                                    l10 = s_i32_0;
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l251, 4u32)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 20usize, s_i32_0, 2i32, host)?;
                                    'blk_76: {
                                        if s_i32_0 != 0 {
                                            l252 = l10;
                                            l253 = 0i32;
                                            s_i32_0 = ops::i32_load(vm, 0, l251, 8u32)?;
                                            l254 = s_i32_0;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                                            l255 = s_i32_0;
                                            ops::i32_store(vm, 0, l255, 0u32, l252)?;
                                            ops::i32_store8(vm, 0, l255, 4u32, l253)?;
                                            ops::i32_store(vm, 0, l255, 8u32, l254)?;
                                            l256 = l255;
                                            return Ok(l256);
                                        } else {
                                        }
                                    }
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l251, 4u32)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 20usize, s_i32_0, 1i32, host)?;
                                    'blk_77: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = ops::i32_load(vm, 0, l251, 8u32)?;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 22usize, s_i32_0, host)?;
                                            l257 = s_i32_0;
                                            s_i32_0 = ops::i32_load(vm, 0, l257, 4u32)?;
                                            'blk_78: {
                                                if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                                                    s_i32_2 = vm.get_mapped_i32(g_map, 0usize)?;
                                                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 23usize, l257, 0i64, s_i32_2, host)?;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 24usize, s_i32_0, host)?;
                                                    s_i32_0 = ops::i32_eq(s_i32_0, 2240i32);
                                                } else {
                                                    s_i32_0 = 0i32;
                                                }
                                            }
                                            'blk_79: {
                                                if s_i32_0 != 0 {
                                                    l248 = 1i32;
                                                } else {
                                                }
                                            }
                                        } else {
                                        }
                                    }
                                    'blk_80: {
                                        if ops::i32_eqz(l248) != 0 {
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 27usize, l10, l232, host)?;
                                            l258 = s_i32_0;
                                            s_i32_0 = ops::i32_load(vm, 0, l258, 0u32)?;
                                            l10 = s_i32_0;
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l258, 4u32)?;
                                            'blk_81: {
                                                if ops::i32_eqz(s_i32_0) != 0 {
                                                    l259 = l10;
                                                    l260 = 0i32;
                                                    s_i32_0 = ops::i32_load(vm, 0, l258, 12u32)?;
                                                    l261 = s_i32_0;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
                                                    l262 = s_i32_0;
                                                    ops::i32_store(vm, 0, l262, 0u32, l259)?;
                                                    ops::i32_store8(vm, 0, l262, 4u32, l260)?;
                                                    ops::i32_store(vm, 0, l262, 8u32, l261)?;
                                                    l263 = l262;
                                                    return Ok(l263);
                                                } else {
                                                }
                                            }
                                            s_i32_0 = ops::i32_load(vm, 0, l258, 8u32)?;
                                            l249 = s_i32_0;
                                        } else {
                                        }
                                    }
                                } else {
                                }
                            }
                            s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 28usize, l232, l248, l249, l246, host)?;
                            l246 = s_i32_0;
                        } else {
                        }
                    }
                    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 29usize, l232, l219, l246, l2, 0i32, host)?;
                    l264 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l264, 0u32)?;
                    'blk_82: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            continue 'blk_31;
                        } else {
                        }
                    }
                    s_i32_0 = ops::i32_load(vm, 0, l264, 4u32)?;
                    l265 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l265, 0u32)?;
                    l266 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l265, 4u32)?;
                    l267 = s_i32_0;
                    l268 = 0i32;
                    'blk_83: {
                        'blk_84: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_ge_u(l268, l267) != 0 {
                                break 'blk_83;
                            }
                            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l266, ops::i32_mul(l268, 4i32)), 0u32)?;
                            l269 = s_i32_0;
                            'blk_85: {
                                'blk_86: {
                                    if ops::i32_eqz(l2) != 0 {
                                        s_i32_0 = ops::i32_load8_u(vm, 0, l269, 8u32)?;
                                    } else {
                                        s_i32_0 = 0i32;
                                    }
                                }
                                'blk_87: {
                                    if s_i32_0 != 0 {
                                        break 'blk_85;
                                    } else {
                                    }
                                }
                                s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 30usize, 24i64, host)?;
                                l270 = s_i32_0;
                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 26i32, host)?;
                                l271 = s_i32_1;
                                ops::i32_store(vm, 0, l271, 0u32, ops::i32_add(l271, 16i32))?;
                                ops::i32_store(vm, 0, l271, 4u32, 10i32)?;
                                ops::i32_store(vm, 0, l271, 8u32, 10i32)?;
                                ops::i32_store(vm, 0, l271, 12u32, 1i32)?;
                                ops::i64_store(vm, 0, l271, 16u32, 7232614358460819236i64)?;
                                ops::i32_store8(vm, 0, l271, 24u32, 99i32)?;
                                ops::i32_store8(vm, 0, l271, 25u32, 95i32)?;
                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 31usize, l270, l271, host)?;
                                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 32usize, l232, host)?;
                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 31usize, l270, s_i32_1, host)?;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l270, host)?;
                                l272 = s_i32_0;
                                s_i32_0 = ops::i32_load8_u(vm, 0, l269, 8u32)?;
                                l273 = s_i32_0;
                                l274 = 0i32;
                                s_i32_0 = ops::i32_load8_u(vm, 0, l269, 9u32)?;
                                l275 = s_i32_0;
                                s_i32_0 = ops::i32_load8_u(vm, 0, l269, 10u32)?;
                                l276 = s_i32_0;
                                l277 = 0i32;
                                s_i32_0 = ops::i32_load8_u(vm, 0, l269, 9u32)?;
                                l278 = s_i32_0;
                                l279 = l219;
                                l280 = l272;
                                l281 = l272;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
                                l282 = s_i32_0;
                                ops::i32_store(vm, 0, l282, 0u32, ops::i32_add(l282, 16i32))?;
                                ops::i32_store(vm, 0, l282, 4u32, 1i32)?;
                                ops::i32_store(vm, 0, l282, 8u32, 1i32)?;
                                ops::i32_store(vm, 0, l282, 12u32, 1i32)?;
                                ops::i32_store(vm, 0, l282, 16u32, l281)?;
                                l283 = l282;
                                s_i32_0 = ops::i32_load(vm, 0, l269, 12u32)?;
                                l284 = s_i32_0;
                                s_i32_0 = ops::i32_load(vm, 0, l269, 16u32)?;
                                l285 = s_i32_0;
                                s_i32_0 = ops::i32_load(vm, 0, l269, 20u32)?;
                                l286 = s_i32_0;
                                s_i32_0 = ops::i32_load(vm, 0, l269, 24u32)?;
                                l287 = s_i32_0;
                                l288 = l269;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 20i32, host)?;
                                l289 = s_i32_0;
                                ops::i32_store(vm, 0, l289, 0u32, ops::i32_add(l289, 16i32))?;
                                ops::i32_store(vm, 0, l289, 4u32, 1i32)?;
                                ops::i32_store(vm, 0, l289, 8u32, 1i32)?;
                                ops::i32_store(vm, 0, l289, 12u32, 1i32)?;
                                ops::i32_store(vm, 0, l289, 16u32, l288)?;
                                l290 = l289;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                l291 = s_i32_0;
                                ops::i32_store(vm, 0, l291, 0u32, ops::i32_add(l291, 16i32))?;
                                ops::i32_store(vm, 0, l291, 4u32, 0i32)?;
                                ops::i32_store(vm, 0, l291, 8u32, 0i32)?;
                                ops::i32_store(vm, 0, l291, 12u32, 1i32)?;
                                l292 = l291;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 44i32, host)?;
                                l293 = s_i32_0;
                                ops::i32_store8(vm, 0, l293, 0u32, l273)?;
                                ops::i32_store8(vm, 0, l293, 1u32, l274)?;
                                ops::i32_store8(vm, 0, l293, 2u32, l275)?;
                                ops::i32_store8(vm, 0, l293, 3u32, l276)?;
                                ops::i32_store8(vm, 0, l293, 4u32, l277)?;
                                ops::i32_store8(vm, 0, l293, 5u32, l278)?;
                                ops::i32_store(vm, 0, l293, 8u32, l279)?;
                                ops::i32_store(vm, 0, l293, 12u32, l280)?;
                                ops::i32_store(vm, 0, l293, 16u32, l283)?;
                                ops::i32_store(vm, 0, l293, 20u32, l284)?;
                                ops::i32_store(vm, 0, l293, 24u32, l285)?;
                                ops::i32_store(vm, 0, l293, 28u32, l286)?;
                                ops::i32_store(vm, 0, l293, 32u32, l287)?;
                                ops::i32_store(vm, 0, l293, 36u32, l290)?;
                                ops::i32_store(vm, 0, l293, 40u32, l292)?;
                                l294 = l293;
                                dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l11, l294, host)?;
                                s_i32_0 = ops::i32_load(vm, 0, l269, 20u32)?;
                                l295 = s_i32_0;
                                s_i32_0 = ops::i32_load(vm, 0, l295, 0u32)?;
                                l296 = s_i32_0;
                                s_i32_0 = ops::i32_load(vm, 0, l295, 4u32)?;
                                l297 = s_i32_0;
                                l298 = 0i32;
                                'blk_88: {
                                    'blk_89: loop {
                                        vm.deduct_1(host)?;
                                        if ops::i32_ge_u(l298, l297) != 0 {
                                            break 'blk_88;
                                        }
                                        s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l296, ops::i32_mul(l298, 4i32)), 0u32)?;
                                        l299 = s_i32_0;
                                        'blk_90: {
                                            s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 5usize, l299, host)?;
                                            l300 = s_i64_0;
                                            l301 = l300;
                                            s_i32_1 = ops::i32_load(vm, 0, l20, 4u32)?;
                                            'blk_91: {
                                                if ops::i64_lt_u(l301, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                    l302 = 1i32;
                                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l20, l301, host)?;
                                                    l303 = s_i32_0;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                                    l304 = s_i32_0;
                                                    ops::i32_store8(vm, 0, l304, 0u32, l302)?;
                                                    ops::i32_store(vm, 0, l304, 4u32, l303)?;
                                                    s_i32_0 = l304;
                                                } else {
                                                    l305 = 0i32;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                    l306 = s_i32_0;
                                                    ops::i32_store(vm, 0, l306, 0u32, ops::i32_add(l306, 16i32))?;
                                                    ops::i32_store(vm, 0, l306, 4u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l306, 8u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l306, 12u32, 1i32)?;
                                                    l307 = l306;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                                    l308 = s_i32_0;
                                                    ops::i32_store8(vm, 0, l308, 0u32, l305)?;
                                                    ops::i32_store(vm, 0, l308, 4u32, l307)?;
                                                    s_i32_0 = l308;
                                                }
                                            }
                                            l309 = s_i32_0;
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l309, 0u32)?;
                                            'blk_92: {
                                                if s_i32_0 != 0 {
                                                    s_i32_0 = ops::i32_load(vm, 0, l309, 4u32)?;
                                                    l310 = s_i32_0;
                                                    s_i32_0 = l310;
                                                } else {
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                    l311 = s_i32_0;
                                                    ops::i32_store(vm, 0, l311, 0u32, ops::i32_add(l311, 16i32))?;
                                                    ops::i32_store(vm, 0, l311, 4u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l311, 8u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l311, 12u32, 1i32)?;
                                                    s_i32_0 = l311;
                                                }
                                            }
                                            l312 = s_i32_0;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l312, l299, host)?;
                                            'blk_93: {
                                                if ops::i32_eqz(s_i32_0) != 0 {
                                                    s_i32_0 = ops::i32_load(vm, 0, l312, 4u32)?;
                                                    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, ops::i64_add(ops::i64_extend_i32_u(s_i32_0), 1i64), host)?;
                                                    l313 = s_i32_0;
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l313, l312, host)?;
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l313, l299, host)?;
                                                    l314 = l300;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l313, host)?;
                                                    l315 = s_i32_0;
                                                    s_i32_1 = ops::i32_load(vm, 0, l20, 4u32)?;
                                                    'blk_94: {
                                                        if ops::i64_lt_u(l314, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                            dispatch.call_p_i32_i64_i32_ret_void(vm, c_map, 11usize, l20, l314, l315, host)?;
                                                            l316 = 1i32;
                                                            l317 = 0i32;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                                            l318 = s_i32_0;
                                                            ops::i32_store8(vm, 0, l318, 0u32, l316)?;
                                                            ops::i32_store8(vm, 0, l318, 1u32, l317)?;
                                                            s_i32_0 = l318;
                                                        } else {
                                                            l319 = 0i32;
                                                            l320 = 2i32;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                                            l321 = s_i32_0;
                                                            ops::i32_store8(vm, 0, l321, 0u32, l319)?;
                                                            ops::i32_store8(vm, 0, l321, 1u32, l320)?;
                                                            s_i32_0 = l321;
                                                        }
                                                    }
                                                    l322 = s_i32_0;
                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l322, 0u32)?;
                                                    'blk_95: {
                                                        if s_i32_0 != 0 {
                                                        } else {
                                                            s_i32_0 = ops::i32_load8_u(vm, 0, l322, 1u32)?;
                                                            l323 = s_i32_0;
                                                        }
                                                    }
                                                } else {
                                                }
                                            }
                                        }
                                        l298 = ops::i32_add(l298, 1i32);
                                        continue 'blk_89;
                                        break 'blk_89;
                                    }
                                }
                                s_i32_0 = ops::i32_load(vm, 0, l269, 12u32)?;
                                l324 = s_i32_0;
                                s_i32_0 = ops::i32_load(vm, 0, l324, 0u32)?;
                                l325 = s_i32_0;
                                s_i32_0 = ops::i32_load(vm, 0, l324, 4u32)?;
                                l326 = s_i32_0;
                                l327 = 0i32;
                                'blk_96: {
                                    'blk_97: loop {
                                        vm.deduct_1(host)?;
                                        if ops::i32_ge_u(l327, l326) != 0 {
                                            break 'blk_96;
                                        }
                                        s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l325, ops::i32_mul(l327, 4i32)), 0u32)?;
                                        l328 = s_i32_0;
                                        'blk_98: {
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 12usize, l14, l328, host)?;
                                            'blk_99: {
                                                if ops::i32_eqz(s_i32_0) != 0 {
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, l14, l328, host)?;
                                                    l14 = s_i32_0;
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l16, l328, host)?;
                                                } else {
                                                }
                                            }
                                        }
                                        l327 = ops::i32_add(l327, 1i32);
                                        continue 'blk_97;
                                        break 'blk_97;
                                    }
                                }
                                s_i32_0 = ops::i32_load(vm, 0, l269, 24u32)?;
                                l329 = s_i32_0;
                                s_i32_0 = ops::i32_load(vm, 0, l329, 0u32)?;
                                l330 = s_i32_0;
                                s_i32_0 = ops::i32_load(vm, 0, l329, 4u32)?;
                                l331 = s_i32_0;
                                l332 = 0i32;
                                'blk_100: {
                                    'blk_101: loop {
                                        vm.deduct_1(host)?;
                                        if ops::i32_ge_u(l332, l331) != 0 {
                                            break 'blk_100;
                                        }
                                        s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l330, ops::i32_mul(l332, 4i32)), 0u32)?;
                                        l333 = s_i32_0;
                                        'blk_102: {
                                            s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 5usize, l333, host)?;
                                            l334 = s_i64_0;
                                            l335 = l334;
                                            s_i32_1 = ops::i32_load(vm, 0, l18, 4u32)?;
                                            'blk_103: {
                                                if ops::i64_lt_u(l335, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                    l336 = 1i32;
                                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l18, l335, host)?;
                                                    l337 = s_i32_0;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                                    l338 = s_i32_0;
                                                    ops::i32_store8(vm, 0, l338, 0u32, l336)?;
                                                    ops::i32_store(vm, 0, l338, 4u32, l337)?;
                                                    s_i32_0 = l338;
                                                } else {
                                                    l339 = 0i32;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                    l340 = s_i32_0;
                                                    ops::i32_store(vm, 0, l340, 0u32, ops::i32_add(l340, 16i32))?;
                                                    ops::i32_store(vm, 0, l340, 4u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l340, 8u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l340, 12u32, 1i32)?;
                                                    l341 = l340;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                                    l342 = s_i32_0;
                                                    ops::i32_store8(vm, 0, l342, 0u32, l339)?;
                                                    ops::i32_store(vm, 0, l342, 4u32, l341)?;
                                                    s_i32_0 = l342;
                                                }
                                            }
                                            l343 = s_i32_0;
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l343, 0u32)?;
                                            'blk_104: {
                                                if s_i32_0 != 0 {
                                                    s_i32_0 = ops::i32_load(vm, 0, l343, 4u32)?;
                                                    l344 = s_i32_0;
                                                    s_i32_0 = l344;
                                                } else {
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                    l345 = s_i32_0;
                                                    ops::i32_store(vm, 0, l345, 0u32, ops::i32_add(l345, 16i32))?;
                                                    ops::i32_store(vm, 0, l345, 4u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l345, 8u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l345, 12u32, 1i32)?;
                                                    s_i32_0 = l345;
                                                }
                                            }
                                            l346 = s_i32_0;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l346, l333, host)?;
                                            'blk_105: {
                                                if ops::i32_eqz(s_i32_0) != 0 {
                                                    s_i32_0 = ops::i32_load(vm, 0, l346, 4u32)?;
                                                    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, ops::i64_add(ops::i64_extend_i32_u(s_i32_0), 1i64), host)?;
                                                    l347 = s_i32_0;
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l347, l346, host)?;
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l347, l333, host)?;
                                                    l348 = l334;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l347, host)?;
                                                    l349 = s_i32_0;
                                                    s_i32_1 = ops::i32_load(vm, 0, l18, 4u32)?;
                                                    'blk_106: {
                                                        if ops::i64_lt_u(l348, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                            dispatch.call_p_i32_i64_i32_ret_void(vm, c_map, 11usize, l18, l348, l349, host)?;
                                                            l350 = 1i32;
                                                            l351 = 0i32;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                                            l352 = s_i32_0;
                                                            ops::i32_store8(vm, 0, l352, 0u32, l350)?;
                                                            ops::i32_store8(vm, 0, l352, 1u32, l351)?;
                                                            s_i32_0 = l352;
                                                        } else {
                                                            l353 = 0i32;
                                                            l354 = 2i32;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                                            l355 = s_i32_0;
                                                            ops::i32_store8(vm, 0, l355, 0u32, l353)?;
                                                            ops::i32_store8(vm, 0, l355, 1u32, l354)?;
                                                            s_i32_0 = l355;
                                                        }
                                                    }
                                                    l356 = s_i32_0;
                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l356, 0u32)?;
                                                    'blk_107: {
                                                        if s_i32_0 != 0 {
                                                        } else {
                                                            s_i32_0 = ops::i32_load8_u(vm, 0, l356, 1u32)?;
                                                            l357 = s_i32_0;
                                                        }
                                                    }
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l17, l333, host)?;
                                                } else {
                                                }
                                            }
                                        }
                                        l332 = ops::i32_add(l332, 1i32);
                                        continue 'blk_101;
                                        break 'blk_101;
                                    }
                                }
                            }
                            l268 = ops::i32_add(l268, 1i32);
                            continue 'blk_84;
                            break 'blk_84;
                        }
                    }
                } else {
                }
            }
            continue 'blk_31;
            break 'blk_31;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l11, host)?;
    l358 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l358, 4u32)?;
    l359 = ops::i64_extend_i32_u(s_i32_0);
    'blk_108: {
        if ops::i64_eq(l359, 0i64) != 0 {
            l360 = l10;
            l361 = 1i32;
            l362 = l1;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l363 = s_i32_0;
            ops::i32_store(vm, 0, l363, 0u32, l360)?;
            ops::i32_store8(vm, 0, l363, 4u32, l361)?;
            ops::i32_store(vm, 0, l363, 8u32, l362)?;
            l364 = l363;
            return Ok(l364);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 33usize, l358, host)?;
    l365 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 34usize, 0i32, l359, host)?;
    l366 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 35usize, l359, host)?;
    l367 = s_i32_0;
    l368 = l9;
    s_i32_0 = ops::i32_load(vm, 0, l368, 0u32)?;
    l369 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l368, 4u32)?;
    l370 = s_i32_0;
    l371 = 0i32;
    'blk_109: {
        'blk_110: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l371, l370) != 0 {
                break 'blk_109;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l369, ops::i32_mul(l371, 4i32)), 0u32)?;
            l372 = s_i32_0;
            'blk_111: {
                s_i32_0 = ops::i32_load(vm, 0, l372, 32u32)?;
                l373 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l373, 0u32)?;
                l374 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l373, 4u32)?;
                l375 = s_i32_0;
                l376 = 0i32;
                'blk_112: {
                    'blk_113: loop {
                        vm.deduct_1(host)?;
                        if ops::i32_ge_u(l376, l375) != 0 {
                            break 'blk_112;
                        }
                        s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l374, ops::i32_mul(l376, 4i32)), 0u32)?;
                        l377 = s_i32_0;
                        'blk_114: {
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 36usize, l115, l377, host)?;
                            'blk_115: {
                                if ops::i32_eqz(s_i32_0) != 0 {
                                    l378 = 0i64;
                                    'blk_116: {
                                        'blk_117: loop {
                                            vm.deduct_1(host)?;
                                            if ops::i32_eqz(ops::i64_lt_u(l378, l359)) != 0 {
                                                break 'blk_116;
                                            }
                                            l379 = l358;
                                            l380 = l378;
                                            s_i32_1 = ops::i32_load(vm, 0, l379, 4u32)?;
                                            'blk_118: {
                                                if ops::i64_lt_u(l380, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                    l381 = 1i32;
                                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 37usize, l379, l380, host)?;
                                                    l382 = s_i32_0;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                                    l383 = s_i32_0;
                                                    ops::i32_store8(vm, 0, l383, 0u32, l381)?;
                                                    ops::i32_store(vm, 0, l383, 4u32, l382)?;
                                                    s_i32_0 = l383;
                                                } else {
                                                    l384 = 0i32;
                                                    l385 = 0i32;
                                                    l386 = 0i32;
                                                    l387 = 0i32;
                                                    l388 = 0i32;
                                                    l389 = 0i32;
                                                    l390 = 0i32;
                                                    l391 = 0i64;
                                                    l392 = 0i64;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                    l393 = s_i32_0;
                                                    ops::i64_store(vm, 0, l393, 0u32, l391)?;
                                                    ops::i64_store(vm, 0, l393, 8u32, l392)?;
                                                    l394 = l393;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                    l395 = s_i32_0;
                                                    ops::i32_store(vm, 0, l395, 0u32, ops::i32_add(l395, 16i32))?;
                                                    ops::i32_store(vm, 0, l395, 4u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l395, 8u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l395, 12u32, 1i32)?;
                                                    l396 = l395;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                    l397 = s_i32_0;
                                                    ops::i32_store(vm, 0, l397, 0u32, ops::i32_add(l397, 16i32))?;
                                                    ops::i32_store(vm, 0, l397, 4u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l397, 8u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l397, 12u32, 1i32)?;
                                                    l398 = l397;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                    l399 = s_i32_0;
                                                    ops::i32_store(vm, 0, l399, 0u32, ops::i32_add(l399, 16i32))?;
                                                    ops::i32_store(vm, 0, l399, 4u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l399, 8u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l399, 12u32, 1i32)?;
                                                    l400 = l399;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                    l401 = s_i32_0;
                                                    ops::i32_store(vm, 0, l401, 0u32, ops::i32_add(l401, 16i32))?;
                                                    ops::i32_store(vm, 0, l401, 4u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l401, 8u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l401, 12u32, 1i32)?;
                                                    l402 = l401;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                    l403 = s_i32_0;
                                                    ops::i32_store(vm, 0, l403, 0u32, ops::i32_add(l403, 16i32))?;
                                                    ops::i32_store(vm, 0, l403, 4u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l403, 8u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l403, 12u32, 1i32)?;
                                                    l404 = l403;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                    l405 = s_i32_0;
                                                    ops::i32_store(vm, 0, l405, 0u32, ops::i32_add(l405, 16i32))?;
                                                    ops::i32_store(vm, 0, l405, 4u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l405, 8u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l405, 12u32, 1i32)?;
                                                    l406 = l405;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                    l407 = s_i32_0;
                                                    ops::i32_store(vm, 0, l407, 0u32, ops::i32_add(l407, 16i32))?;
                                                    ops::i32_store(vm, 0, l407, 4u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l407, 8u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l407, 12u32, 1i32)?;
                                                    l408 = l407;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                    l409 = s_i32_0;
                                                    ops::i32_store(vm, 0, l409, 0u32, ops::i32_add(l409, 16i32))?;
                                                    ops::i32_store(vm, 0, l409, 4u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l409, 8u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l409, 12u32, 1i32)?;
                                                    l410 = l409;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 44i32, host)?;
                                                    l411 = s_i32_0;
                                                    ops::i32_store8(vm, 0, l411, 0u32, l385)?;
                                                    ops::i32_store8(vm, 0, l411, 1u32, l386)?;
                                                    ops::i32_store8(vm, 0, l411, 2u32, l387)?;
                                                    ops::i32_store8(vm, 0, l411, 3u32, l388)?;
                                                    ops::i32_store8(vm, 0, l411, 4u32, l389)?;
                                                    ops::i32_store8(vm, 0, l411, 5u32, l390)?;
                                                    ops::i32_store(vm, 0, l411, 8u32, l394)?;
                                                    ops::i32_store(vm, 0, l411, 12u32, l396)?;
                                                    ops::i32_store(vm, 0, l411, 16u32, l398)?;
                                                    ops::i32_store(vm, 0, l411, 20u32, l400)?;
                                                    ops::i32_store(vm, 0, l411, 24u32, l402)?;
                                                    ops::i32_store(vm, 0, l411, 28u32, l404)?;
                                                    ops::i32_store(vm, 0, l411, 32u32, l406)?;
                                                    ops::i32_store(vm, 0, l411, 36u32, l408)?;
                                                    ops::i32_store(vm, 0, l411, 40u32, l410)?;
                                                    l412 = l411;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                                    l413 = s_i32_0;
                                                    ops::i32_store8(vm, 0, l413, 0u32, l384)?;
                                                    ops::i32_store(vm, 0, l413, 4u32, l412)?;
                                                    s_i32_0 = l413;
                                                }
                                            }
                                            vm.deduct_1(host)?;
                                            l414 = s_i32_0;
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l414, 0u32)?;
                                            'blk_119: {
                                                if s_i32_0 != 0 {
                                                    s_i32_0 = ops::i32_load(vm, 0, l414, 4u32)?;
                                                    l415 = s_i32_0;
                                                    s_i32_0 = l415;
                                                } else {
                                                    break 'blk_116;
                                                }
                                            }
                                            l416 = s_i32_0;
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l416, 5u32)?;
                                            'blk_120: {
                                                if ops::i32_eqz(s_i32_0) != 0 {
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 38usize, l416, l377, host)?;
                                                } else {
                                                    s_i32_0 = 0i32;
                                                }
                                            }
                                            'blk_121: {
                                                if s_i32_0 != 0 {
                                                    l417 = l378;
                                                    s_i32_1 = ops::i32_load(vm, 0, l366, 4u32)?;
                                                    'blk_122: {
                                                        if ops::i64_lt_u(l417, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                            l418 = 1i32;
                                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 39usize, l366, l417, host)?;
                                                            l419 = s_i32_0;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                                            l420 = s_i32_0;
                                                            ops::i32_store8(vm, 0, l420, 0u32, l418)?;
                                                            ops::i32_store8(vm, 0, l420, 1u32, l419)?;
                                                            s_i32_0 = l420;
                                                        } else {
                                                            l421 = 0i32;
                                                            l422 = 0i32;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                                            l423 = s_i32_0;
                                                            ops::i32_store8(vm, 0, l423, 0u32, l421)?;
                                                            ops::i32_store8(vm, 0, l423, 1u32, l422)?;
                                                            s_i32_0 = l423;
                                                        }
                                                    }
                                                    l424 = s_i32_0;
                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l424, 0u32)?;
                                                    'blk_123: {
                                                        if s_i32_0 != 0 {
                                                            s_i32_0 = ops::i32_load8_u(vm, 0, l424, 1u32)?;
                                                            l425 = s_i32_0;
                                                            s_i32_0 = l425;
                                                        } else {
                                                            s_i32_0 = 1i32;
                                                        }
                                                    }
                                                    l426 = s_i32_0;
                                                    'blk_124: {
                                                        if ops::i32_eqz(l426) != 0 {
                                                            l427 = l378;
                                                            l428 = 1i32;
                                                            s_i32_1 = ops::i32_load(vm, 0, l366, 4u32)?;
                                                            'blk_125: {
                                                                if ops::i64_lt_u(l427, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                                    dispatch.call_p_i32_i64_i32_ret_void(vm, c_map, 40usize, l366, l427, l428, host)?;
                                                                    l429 = 1i32;
                                                                    l430 = 0i32;
                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                                                    l431 = s_i32_0;
                                                                    ops::i32_store8(vm, 0, l431, 0u32, l429)?;
                                                                    ops::i32_store8(vm, 0, l431, 1u32, l430)?;
                                                                    s_i32_0 = l431;
                                                                } else {
                                                                    l432 = 0i32;
                                                                    l433 = 2i32;
                                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                                                    l434 = s_i32_0;
                                                                    ops::i32_store8(vm, 0, l434, 0u32, l432)?;
                                                                    ops::i32_store8(vm, 0, l434, 1u32, l433)?;
                                                                    s_i32_0 = l434;
                                                                }
                                                            }
                                                            l435 = s_i32_0;
                                                            s_i32_0 = ops::i32_load8_u(vm, 0, l435, 0u32)?;
                                                            'blk_126: {
                                                                if s_i32_0 != 0 {
                                                                } else {
                                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l435, 1u32)?;
                                                                    l436 = s_i32_0;
                                                                }
                                                            }
                                                            dispatch.call_p_i32_i64_ret_void(vm, c_map, 41usize, l367, l378, host)?;
                                                        } else {
                                                        }
                                                    }
                                                } else {
                                                }
                                            }
                                            l378 = ops::i64_add(l378, 1i64);
                                            continue 'blk_117;
                                            break 'blk_117;
                                        }
                                    }
                                } else {
                                }
                            }
                        }
                        l376 = ops::i32_add(l376, 1i32);
                        continue 'blk_113;
                        break 'blk_113;
                    }
                }
            }
            l371 = ops::i32_add(l371, 1i32);
            continue 'blk_110;
            break 'blk_110;
        }
    }
    l437 = 0i64;
    'blk_127: {
        'blk_128: loop {
            vm.deduct_1(host)?;
            s_i32_1 = ops::i32_load(vm, 0, l367, 4u32)?;
            if ops::i32_eqz(ops::i64_lt_u(l437, ops::i64_extend_i32_u(s_i32_1))) != 0 {
                break 'blk_127;
            }
            l438 = l437;
            s_i32_1 = ops::i32_load(vm, 0, l367, 4u32)?;
            'blk_129: {
                if ops::i64_lt_u(l438, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    l439 = 1i32;
                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 42usize, l367, l438, host)?;
                    l440 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l441 = s_i32_0;
                    ops::i32_store8(vm, 0, l441, 0u32, l439)?;
                    ops::i64_store(vm, 0, l441, 8u32, l440)?;
                    s_i32_0 = l441;
                } else {
                    l442 = 0i32;
                    l443 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l444 = s_i32_0;
                    ops::i32_store8(vm, 0, l444, 0u32, l442)?;
                    ops::i64_store(vm, 0, l444, 8u32, l443)?;
                    s_i32_0 = l444;
                }
            }
            l445 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l445, 0u32)?;
            'blk_130: {
                if s_i32_0 != 0 {
                    s_i64_0 = ops::i64_load(vm, 0, l445, 8u32)?;
                    l446 = s_i64_0;
                    s_i64_0 = l446;
                } else {
                    break 'blk_127;
                }
            }
            l447 = s_i64_0;
            l437 = ops::i64_add(l437, 1i64);
            l448 = l365;
            l449 = l447;
            s_i32_1 = ops::i32_load(vm, 0, l448, 4u32)?;
            'blk_131: {
                if ops::i64_lt_u(l449, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    l450 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 37usize, l448, l449, host)?;
                    l451 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                    l452 = s_i32_0;
                    ops::i32_store8(vm, 0, l452, 0u32, l450)?;
                    ops::i32_store(vm, 0, l452, 4u32, l451)?;
                    s_i32_0 = l452;
                } else {
                    l453 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l454 = s_i32_0;
                    ops::i32_store(vm, 0, l454, 0u32, ops::i32_add(l454, 16i32))?;
                    ops::i32_store(vm, 0, l454, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l454, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l454, 12u32, 1i32)?;
                    l455 = l454;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                    l456 = s_i32_0;
                    ops::i32_store8(vm, 0, l456, 0u32, l453)?;
                    ops::i32_store(vm, 0, l456, 4u32, l455)?;
                    s_i32_0 = l456;
                }
            }
            l457 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l457, 0u32)?;
            'blk_132: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l457, 4u32)?;
                    l458 = s_i32_0;
                    l459 = l458;
                    s_i32_0 = ops::i32_load(vm, 0, l459, 0u32)?;
                    l460 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l459, 4u32)?;
                    l461 = s_i32_0;
                    l462 = 0i32;
                    'blk_133: {
                        'blk_134: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_ge_u(l462, l461) != 0 {
                                break 'blk_133;
                            }
                            s_i64_0 = ops::i64_load(vm, 0, ops::i32_add(l460, ops::i32_mul(l462, 8i32)), 0u32)?;
                            l463 = s_i64_0;
                            'blk_135: {
                                l464 = l358;
                                l465 = l463;
                                s_i32_1 = ops::i32_load(vm, 0, l464, 4u32)?;
                                'blk_136: {
                                    if ops::i64_lt_u(l465, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                        l466 = 1i32;
                                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 37usize, l464, l465, host)?;
                                        l467 = s_i32_0;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                        l468 = s_i32_0;
                                        ops::i32_store8(vm, 0, l468, 0u32, l466)?;
                                        ops::i32_store(vm, 0, l468, 4u32, l467)?;
                                        s_i32_0 = l468;
                                    } else {
                                        l469 = 0i32;
                                        l470 = 0i32;
                                        l471 = 0i32;
                                        l472 = 0i32;
                                        l473 = 0i32;
                                        l474 = 0i32;
                                        l475 = 0i32;
                                        l476 = 0i64;
                                        l477 = 0i64;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                        l478 = s_i32_0;
                                        ops::i64_store(vm, 0, l478, 0u32, l476)?;
                                        ops::i64_store(vm, 0, l478, 8u32, l477)?;
                                        l479 = l478;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                        l480 = s_i32_0;
                                        ops::i32_store(vm, 0, l480, 0u32, ops::i32_add(l480, 16i32))?;
                                        ops::i32_store(vm, 0, l480, 4u32, 0i32)?;
                                        ops::i32_store(vm, 0, l480, 8u32, 0i32)?;
                                        ops::i32_store(vm, 0, l480, 12u32, 1i32)?;
                                        l481 = l480;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                        l482 = s_i32_0;
                                        ops::i32_store(vm, 0, l482, 0u32, ops::i32_add(l482, 16i32))?;
                                        ops::i32_store(vm, 0, l482, 4u32, 0i32)?;
                                        ops::i32_store(vm, 0, l482, 8u32, 0i32)?;
                                        ops::i32_store(vm, 0, l482, 12u32, 1i32)?;
                                        l483 = l482;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                        l484 = s_i32_0;
                                        ops::i32_store(vm, 0, l484, 0u32, ops::i32_add(l484, 16i32))?;
                                        ops::i32_store(vm, 0, l484, 4u32, 0i32)?;
                                        ops::i32_store(vm, 0, l484, 8u32, 0i32)?;
                                        ops::i32_store(vm, 0, l484, 12u32, 1i32)?;
                                        l485 = l484;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                        l486 = s_i32_0;
                                        ops::i32_store(vm, 0, l486, 0u32, ops::i32_add(l486, 16i32))?;
                                        ops::i32_store(vm, 0, l486, 4u32, 0i32)?;
                                        ops::i32_store(vm, 0, l486, 8u32, 0i32)?;
                                        ops::i32_store(vm, 0, l486, 12u32, 1i32)?;
                                        l487 = l486;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                        l488 = s_i32_0;
                                        ops::i32_store(vm, 0, l488, 0u32, ops::i32_add(l488, 16i32))?;
                                        ops::i32_store(vm, 0, l488, 4u32, 0i32)?;
                                        ops::i32_store(vm, 0, l488, 8u32, 0i32)?;
                                        ops::i32_store(vm, 0, l488, 12u32, 1i32)?;
                                        l489 = l488;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                        l490 = s_i32_0;
                                        ops::i32_store(vm, 0, l490, 0u32, ops::i32_add(l490, 16i32))?;
                                        ops::i32_store(vm, 0, l490, 4u32, 0i32)?;
                                        ops::i32_store(vm, 0, l490, 8u32, 0i32)?;
                                        ops::i32_store(vm, 0, l490, 12u32, 1i32)?;
                                        l491 = l490;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                        l492 = s_i32_0;
                                        ops::i32_store(vm, 0, l492, 0u32, ops::i32_add(l492, 16i32))?;
                                        ops::i32_store(vm, 0, l492, 4u32, 0i32)?;
                                        ops::i32_store(vm, 0, l492, 8u32, 0i32)?;
                                        ops::i32_store(vm, 0, l492, 12u32, 1i32)?;
                                        l493 = l492;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                        l494 = s_i32_0;
                                        ops::i32_store(vm, 0, l494, 0u32, ops::i32_add(l494, 16i32))?;
                                        ops::i32_store(vm, 0, l494, 4u32, 0i32)?;
                                        ops::i32_store(vm, 0, l494, 8u32, 0i32)?;
                                        ops::i32_store(vm, 0, l494, 12u32, 1i32)?;
                                        l495 = l494;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 44i32, host)?;
                                        l496 = s_i32_0;
                                        ops::i32_store8(vm, 0, l496, 0u32, l470)?;
                                        ops::i32_store8(vm, 0, l496, 1u32, l471)?;
                                        ops::i32_store8(vm, 0, l496, 2u32, l472)?;
                                        ops::i32_store8(vm, 0, l496, 3u32, l473)?;
                                        ops::i32_store8(vm, 0, l496, 4u32, l474)?;
                                        ops::i32_store8(vm, 0, l496, 5u32, l475)?;
                                        ops::i32_store(vm, 0, l496, 8u32, l479)?;
                                        ops::i32_store(vm, 0, l496, 12u32, l481)?;
                                        ops::i32_store(vm, 0, l496, 16u32, l483)?;
                                        ops::i32_store(vm, 0, l496, 20u32, l485)?;
                                        ops::i32_store(vm, 0, l496, 24u32, l487)?;
                                        ops::i32_store(vm, 0, l496, 28u32, l489)?;
                                        ops::i32_store(vm, 0, l496, 32u32, l491)?;
                                        ops::i32_store(vm, 0, l496, 36u32, l493)?;
                                        ops::i32_store(vm, 0, l496, 40u32, l495)?;
                                        l497 = l496;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                        l498 = s_i32_0;
                                        vm.deduct_1(host)?;
                                        ops::i32_store8(vm, 0, l498, 0u32, l469)?;
                                        ops::i32_store(vm, 0, l498, 4u32, l497)?;
                                        s_i32_0 = l498;
                                    }
                                }
                                l499 = s_i32_0;
                                s_i32_0 = ops::i32_load8_u(vm, 0, l499, 0u32)?;
                                'blk_137: {
                                    if s_i32_0 != 0 {
                                        s_i32_0 = ops::i32_load(vm, 0, l499, 4u32)?;
                                        l500 = s_i32_0;
                                        s_i32_0 = ops::i32_load8_u(vm, 0, l500, 5u32)?;
                                    } else {
                                        s_i32_0 = 1i32;
                                    }
                                }
                                l501 = s_i32_0;
                                l502 = l463;
                                s_i32_1 = ops::i32_load(vm, 0, l366, 4u32)?;
                                'blk_138: {
                                    if ops::i64_lt_u(l502, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                        l503 = 1i32;
                                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 39usize, l366, l502, host)?;
                                        l504 = s_i32_0;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                        l505 = s_i32_0;
                                        ops::i32_store8(vm, 0, l505, 0u32, l503)?;
                                        ops::i32_store8(vm, 0, l505, 1u32, l504)?;
                                        s_i32_0 = l505;
                                    } else {
                                        l506 = 0i32;
                                        l507 = 0i32;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                        l508 = s_i32_0;
                                        ops::i32_store8(vm, 0, l508, 0u32, l506)?;
                                        ops::i32_store8(vm, 0, l508, 1u32, l507)?;
                                        s_i32_0 = l508;
                                    }
                                }
                                l509 = s_i32_0;
                                s_i32_0 = ops::i32_load8_u(vm, 0, l509, 0u32)?;
                                'blk_139: {
                                    if s_i32_0 != 0 {
                                        s_i32_0 = ops::i32_load8_u(vm, 0, l509, 1u32)?;
                                        l510 = s_i32_0;
                                        s_i32_0 = l510;
                                    } else {
                                        s_i32_0 = 1i32;
                                    }
                                }
                                l511 = s_i32_0;
                                'blk_140: {
                                    if ops::i32_eqz(l501) != 0 {
                                        s_i32_0 = ops::i32_eqz(l511);
                                    } else {
                                        s_i32_0 = 0i32;
                                    }
                                }
                                'blk_141: {
                                    if s_i32_0 != 0 {
                                        l512 = l463;
                                        l513 = 1i32;
                                        s_i32_1 = ops::i32_load(vm, 0, l366, 4u32)?;
                                        'blk_142: {
                                            if ops::i64_lt_u(l512, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                dispatch.call_p_i32_i64_i32_ret_void(vm, c_map, 40usize, l366, l512, l513, host)?;
                                                l514 = 1i32;
                                                l515 = 0i32;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                                l516 = s_i32_0;
                                                ops::i32_store8(vm, 0, l516, 0u32, l514)?;
                                                ops::i32_store8(vm, 0, l516, 1u32, l515)?;
                                                s_i32_0 = l516;
                                            } else {
                                                l517 = 0i32;
                                                l518 = 2i32;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                                l519 = s_i32_0;
                                                ops::i32_store8(vm, 0, l519, 0u32, l517)?;
                                                ops::i32_store8(vm, 0, l519, 1u32, l518)?;
                                                s_i32_0 = l519;
                                            }
                                        }
                                        l520 = s_i32_0;
                                        s_i32_0 = ops::i32_load8_u(vm, 0, l520, 0u32)?;
                                        'blk_143: {
                                            if s_i32_0 != 0 {
                                            } else {
                                                s_i32_0 = ops::i32_load8_u(vm, 0, l520, 1u32)?;
                                                l521 = s_i32_0;
                                            }
                                        }
                                        dispatch.call_p_i32_i64_ret_void(vm, c_map, 41usize, l367, l463, host)?;
                                    } else {
                                    }
                                }
                            }
                            l462 = ops::i32_add(l462, 1i32);
                            continue 'blk_134;
                            break 'blk_134;
                        }
                    }
                } else {
                }
            }
            continue 'blk_128;
            break 'blk_128;
        }
    }
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 43usize, 0i64, l359, host)?;
    l522 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 43usize, -1i64, l359, host)?;
    l523 = s_i32_0;
    l524 = 0i64;
    'blk_144: {
        'blk_145: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l524, l359)) != 0 {
                break 'blk_144;
            }
            l525 = l358;
            l526 = l524;
            s_i32_1 = ops::i32_load(vm, 0, l525, 4u32)?;
            'blk_146: {
                if ops::i64_lt_u(l526, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    l527 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 37usize, l525, l526, host)?;
                    l528 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                    l529 = s_i32_0;
                    ops::i32_store8(vm, 0, l529, 0u32, l527)?;
                    ops::i32_store(vm, 0, l529, 4u32, l528)?;
                    s_i32_0 = l529;
                } else {
                    l530 = 0i32;
                    l531 = 0i32;
                    l532 = 0i32;
                    l533 = 0i32;
                    l534 = 0i32;
                    l535 = 0i32;
                    l536 = 0i32;
                    l537 = 0i64;
                    l538 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l539 = s_i32_0;
                    ops::i64_store(vm, 0, l539, 0u32, l537)?;
                    ops::i64_store(vm, 0, l539, 8u32, l538)?;
                    l540 = l539;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l541 = s_i32_0;
                    ops::i32_store(vm, 0, l541, 0u32, ops::i32_add(l541, 16i32))?;
                    ops::i32_store(vm, 0, l541, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l541, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l541, 12u32, 1i32)?;
                    l542 = l541;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l543 = s_i32_0;
                    ops::i32_store(vm, 0, l543, 0u32, ops::i32_add(l543, 16i32))?;
                    ops::i32_store(vm, 0, l543, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l543, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l543, 12u32, 1i32)?;
                    l544 = l543;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l545 = s_i32_0;
                    ops::i32_store(vm, 0, l545, 0u32, ops::i32_add(l545, 16i32))?;
                    ops::i32_store(vm, 0, l545, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l545, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l545, 12u32, 1i32)?;
                    l546 = l545;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l547 = s_i32_0;
                    ops::i32_store(vm, 0, l547, 0u32, ops::i32_add(l547, 16i32))?;
                    ops::i32_store(vm, 0, l547, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l547, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l547, 12u32, 1i32)?;
                    l548 = l547;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l549 = s_i32_0;
                    ops::i32_store(vm, 0, l549, 0u32, ops::i32_add(l549, 16i32))?;
                    ops::i32_store(vm, 0, l549, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l549, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l549, 12u32, 1i32)?;
                    l550 = l549;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l551 = s_i32_0;
                    ops::i32_store(vm, 0, l551, 0u32, ops::i32_add(l551, 16i32))?;
                    ops::i32_store(vm, 0, l551, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l551, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l551, 12u32, 1i32)?;
                    l552 = l551;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l553 = s_i32_0;
                    ops::i32_store(vm, 0, l553, 0u32, ops::i32_add(l553, 16i32))?;
                    ops::i32_store(vm, 0, l553, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l553, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l553, 12u32, 1i32)?;
                    l554 = l553;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l555 = s_i32_0;
                    ops::i32_store(vm, 0, l555, 0u32, ops::i32_add(l555, 16i32))?;
                    ops::i32_store(vm, 0, l555, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l555, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l555, 12u32, 1i32)?;
                    l556 = l555;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 44i32, host)?;
                    l557 = s_i32_0;
                    ops::i32_store8(vm, 0, l557, 0u32, l531)?;
                    ops::i32_store8(vm, 0, l557, 1u32, l532)?;
                    ops::i32_store8(vm, 0, l557, 2u32, l533)?;
                    ops::i32_store8(vm, 0, l557, 3u32, l534)?;
                    ops::i32_store8(vm, 0, l557, 4u32, l535)?;
                    ops::i32_store8(vm, 0, l557, 5u32, l536)?;
                    ops::i32_store(vm, 0, l557, 8u32, l540)?;
                    ops::i32_store(vm, 0, l557, 12u32, l542)?;
                    ops::i32_store(vm, 0, l557, 16u32, l544)?;
                    ops::i32_store(vm, 0, l557, 20u32, l546)?;
                    ops::i32_store(vm, 0, l557, 24u32, l548)?;
                    ops::i32_store(vm, 0, l557, 28u32, l550)?;
                    ops::i32_store(vm, 0, l557, 32u32, l552)?;
                    ops::i32_store(vm, 0, l557, 36u32, l554)?;
                    ops::i32_store(vm, 0, l557, 40u32, l556)?;
                    l558 = l557;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                    l559 = s_i32_0;
                    ops::i32_store8(vm, 0, l559, 0u32, l530)?;
                    ops::i32_store(vm, 0, l559, 4u32, l558)?;
                    s_i32_0 = l559;
                }
            }
            vm.deduct_1(host)?;
            l560 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l560, 0u32)?;
            'blk_147: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l560, 4u32)?;
                    l561 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l561, 5u32)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            l562 = s_i32_0;
            'blk_148: {
                if l562 != 0 {
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 34usize, 0i32, l359, host)?;
                    l563 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 35usize, 8i64, host)?;
                    l564 = s_i32_0;
                    l565 = l365;
                    l566 = l524;
                    s_i32_1 = ops::i32_load(vm, 0, l565, 4u32)?;
                    'blk_149: {
                        if ops::i64_lt_u(l566, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                            l567 = 1i32;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 37usize, l565, l566, host)?;
                            l568 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                            l569 = s_i32_0;
                            ops::i32_store8(vm, 0, l569, 0u32, l567)?;
                            ops::i32_store(vm, 0, l569, 4u32, l568)?;
                            s_i32_0 = l569;
                        } else {
                            l570 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l571 = s_i32_0;
                            ops::i32_store(vm, 0, l571, 0u32, ops::i32_add(l571, 16i32))?;
                            ops::i32_store(vm, 0, l571, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l571, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l571, 12u32, 1i32)?;
                            l572 = l571;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                            l573 = s_i32_0;
                            ops::i32_store8(vm, 0, l573, 0u32, l570)?;
                            ops::i32_store(vm, 0, l573, 4u32, l572)?;
                            s_i32_0 = l573;
                        }
                    }
                    l574 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l574, 0u32)?;
                    'blk_150: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l574, 4u32)?;
                            l575 = s_i32_0;
                            l576 = l575;
                            s_i32_0 = ops::i32_load(vm, 0, l576, 0u32)?;
                            l577 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l576, 4u32)?;
                            l578 = s_i32_0;
                            l579 = 0i32;
                            'blk_151: {
                                'blk_152: loop {
                                    vm.deduct_1(host)?;
                                    if ops::i32_ge_u(l579, l578) != 0 {
                                        break 'blk_151;
                                    }
                                    s_i64_0 = ops::i64_load(vm, 0, ops::i32_add(l577, ops::i32_mul(l579, 8i32)), 0u32)?;
                                    l580 = s_i64_0;
                                    'blk_153: {
                                        l581 = l358;
                                        l582 = l580;
                                        s_i32_1 = ops::i32_load(vm, 0, l581, 4u32)?;
                                        'blk_154: {
                                            if ops::i64_lt_u(l582, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                l583 = 1i32;
                                                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 37usize, l581, l582, host)?;
                                                l584 = s_i32_0;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                                l585 = s_i32_0;
                                                ops::i32_store8(vm, 0, l585, 0u32, l583)?;
                                                ops::i32_store(vm, 0, l585, 4u32, l584)?;
                                                s_i32_0 = l585;
                                            } else {
                                                l586 = 0i32;
                                                l587 = 0i32;
                                                l588 = 0i32;
                                                l589 = 0i32;
                                                l590 = 0i32;
                                                l591 = 0i32;
                                                l592 = 0i32;
                                                l593 = 0i64;
                                                l594 = 0i64;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                l595 = s_i32_0;
                                                ops::i64_store(vm, 0, l595, 0u32, l593)?;
                                                ops::i64_store(vm, 0, l595, 8u32, l594)?;
                                                l596 = l595;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                l597 = s_i32_0;
                                                ops::i32_store(vm, 0, l597, 0u32, ops::i32_add(l597, 16i32))?;
                                                ops::i32_store(vm, 0, l597, 4u32, 0i32)?;
                                                ops::i32_store(vm, 0, l597, 8u32, 0i32)?;
                                                ops::i32_store(vm, 0, l597, 12u32, 1i32)?;
                                                l598 = l597;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                l599 = s_i32_0;
                                                ops::i32_store(vm, 0, l599, 0u32, ops::i32_add(l599, 16i32))?;
                                                ops::i32_store(vm, 0, l599, 4u32, 0i32)?;
                                                ops::i32_store(vm, 0, l599, 8u32, 0i32)?;
                                                ops::i32_store(vm, 0, l599, 12u32, 1i32)?;
                                                l600 = l599;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                l601 = s_i32_0;
                                                ops::i32_store(vm, 0, l601, 0u32, ops::i32_add(l601, 16i32))?;
                                                ops::i32_store(vm, 0, l601, 4u32, 0i32)?;
                                                ops::i32_store(vm, 0, l601, 8u32, 0i32)?;
                                                ops::i32_store(vm, 0, l601, 12u32, 1i32)?;
                                                l602 = l601;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                l603 = s_i32_0;
                                                ops::i32_store(vm, 0, l603, 0u32, ops::i32_add(l603, 16i32))?;
                                                ops::i32_store(vm, 0, l603, 4u32, 0i32)?;
                                                ops::i32_store(vm, 0, l603, 8u32, 0i32)?;
                                                ops::i32_store(vm, 0, l603, 12u32, 1i32)?;
                                                l604 = l603;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                l605 = s_i32_0;
                                                ops::i32_store(vm, 0, l605, 0u32, ops::i32_add(l605, 16i32))?;
                                                ops::i32_store(vm, 0, l605, 4u32, 0i32)?;
                                                ops::i32_store(vm, 0, l605, 8u32, 0i32)?;
                                                ops::i32_store(vm, 0, l605, 12u32, 1i32)?;
                                                l606 = l605;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                l607 = s_i32_0;
                                                ops::i32_store(vm, 0, l607, 0u32, ops::i32_add(l607, 16i32))?;
                                                ops::i32_store(vm, 0, l607, 4u32, 0i32)?;
                                                ops::i32_store(vm, 0, l607, 8u32, 0i32)?;
                                                ops::i32_store(vm, 0, l607, 12u32, 1i32)?;
                                                l608 = l607;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                l609 = s_i32_0;
                                                ops::i32_store(vm, 0, l609, 0u32, ops::i32_add(l609, 16i32))?;
                                                ops::i32_store(vm, 0, l609, 4u32, 0i32)?;
                                                ops::i32_store(vm, 0, l609, 8u32, 0i32)?;
                                                ops::i32_store(vm, 0, l609, 12u32, 1i32)?;
                                                l610 = l609;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                l611 = s_i32_0;
                                                ops::i32_store(vm, 0, l611, 0u32, ops::i32_add(l611, 16i32))?;
                                                ops::i32_store(vm, 0, l611, 4u32, 0i32)?;
                                                ops::i32_store(vm, 0, l611, 8u32, 0i32)?;
                                                ops::i32_store(vm, 0, l611, 12u32, 1i32)?;
                                                l612 = l611;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 44i32, host)?;
                                                l613 = s_i32_0;
                                                ops::i32_store8(vm, 0, l613, 0u32, l587)?;
                                                ops::i32_store8(vm, 0, l613, 1u32, l588)?;
                                                ops::i32_store8(vm, 0, l613, 2u32, l589)?;
                                                ops::i32_store8(vm, 0, l613, 3u32, l590)?;
                                                ops::i32_store8(vm, 0, l613, 4u32, l591)?;
                                                ops::i32_store8(vm, 0, l613, 5u32, l592)?;
                                                ops::i32_store(vm, 0, l613, 8u32, l596)?;
                                                ops::i32_store(vm, 0, l613, 12u32, l598)?;
                                                ops::i32_store(vm, 0, l613, 16u32, l600)?;
                                                ops::i32_store(vm, 0, l613, 20u32, l602)?;
                                                ops::i32_store(vm, 0, l613, 24u32, l604)?;
                                                ops::i32_store(vm, 0, l613, 28u32, l606)?;
                                                ops::i32_store(vm, 0, l613, 32u32, l608)?;
                                                ops::i32_store(vm, 0, l613, 36u32, l610)?;
                                                ops::i32_store(vm, 0, l613, 40u32, l612)?;
                                                l614 = l613;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                                l615 = s_i32_0;
                                                vm.deduct_1(host)?;
                                                ops::i32_store8(vm, 0, l615, 0u32, l586)?;
                                                ops::i32_store(vm, 0, l615, 4u32, l614)?;
                                                s_i32_0 = l615;
                                            }
                                        }
                                        l616 = s_i32_0;
                                        s_i32_0 = ops::i32_load8_u(vm, 0, l616, 0u32)?;
                                        'blk_155: {
                                            if s_i32_0 != 0 {
                                                s_i32_0 = ops::i32_load(vm, 0, l616, 4u32)?;
                                                l617 = s_i32_0;
                                                s_i32_0 = ops::i32_load8_u(vm, 0, l617, 5u32)?;
                                            } else {
                                                s_i32_0 = 1i32;
                                            }
                                        }
                                        l618 = s_i32_0;
                                        l619 = l580;
                                        s_i32_1 = ops::i32_load(vm, 0, l563, 4u32)?;
                                        'blk_156: {
                                            if ops::i64_lt_u(l619, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                l620 = 1i32;
                                                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 39usize, l563, l619, host)?;
                                                l621 = s_i32_0;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                                l622 = s_i32_0;
                                                ops::i32_store8(vm, 0, l622, 0u32, l620)?;
                                                ops::i32_store8(vm, 0, l622, 1u32, l621)?;
                                                s_i32_0 = l622;
                                            } else {
                                                l623 = 0i32;
                                                l624 = 0i32;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                                l625 = s_i32_0;
                                                ops::i32_store8(vm, 0, l625, 0u32, l623)?;
                                                ops::i32_store8(vm, 0, l625, 1u32, l624)?;
                                                s_i32_0 = l625;
                                            }
                                        }
                                        l626 = s_i32_0;
                                        s_i32_0 = ops::i32_load8_u(vm, 0, l626, 0u32)?;
                                        'blk_157: {
                                            if s_i32_0 != 0 {
                                                s_i32_0 = ops::i32_load8_u(vm, 0, l626, 1u32)?;
                                                l627 = s_i32_0;
                                                s_i32_0 = l627;
                                            } else {
                                                s_i32_0 = 1i32;
                                            }
                                        }
                                        l628 = s_i32_0;
                                        'blk_158: {
                                            if ops::i32_eqz(l618) != 0 {
                                                s_i32_0 = ops::i32_eqz(l628);
                                            } else {
                                                s_i32_0 = 0i32;
                                            }
                                        }
                                        'blk_159: {
                                            if s_i32_0 != 0 {
                                                l629 = l580;
                                                l630 = 1i32;
                                                s_i32_1 = ops::i32_load(vm, 0, l563, 4u32)?;
                                                'blk_160: {
                                                    if ops::i64_lt_u(l629, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                        dispatch.call_p_i32_i64_i32_ret_void(vm, c_map, 40usize, l563, l629, l630, host)?;
                                                        l631 = 1i32;
                                                        l632 = 0i32;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                                        l633 = s_i32_0;
                                                        ops::i32_store8(vm, 0, l633, 0u32, l631)?;
                                                        ops::i32_store8(vm, 0, l633, 1u32, l632)?;
                                                        s_i32_0 = l633;
                                                    } else {
                                                        l634 = 0i32;
                                                        l635 = 2i32;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                                        l636 = s_i32_0;
                                                        ops::i32_store8(vm, 0, l636, 0u32, l634)?;
                                                        ops::i32_store8(vm, 0, l636, 1u32, l635)?;
                                                        s_i32_0 = l636;
                                                    }
                                                }
                                                l637 = s_i32_0;
                                                s_i32_0 = ops::i32_load8_u(vm, 0, l637, 0u32)?;
                                                'blk_161: {
                                                    if s_i32_0 != 0 {
                                                    } else {
                                                        s_i32_0 = ops::i32_load8_u(vm, 0, l637, 1u32)?;
                                                        l638 = s_i32_0;
                                                    }
                                                }
                                                dispatch.call_p_i32_i64_ret_void(vm, c_map, 41usize, l564, l580, host)?;
                                            } else {
                                            }
                                        }
                                    }
                                    l579 = ops::i32_add(l579, 1i32);
                                    continue 'blk_152;
                                    break 'blk_152;
                                }
                            }
                        } else {
                        }
                    }
                    l639 = 0i64;
                    'blk_162: {
                        'blk_163: loop {
                            vm.deduct_1(host)?;
                            s_i32_1 = ops::i32_load(vm, 0, l564, 4u32)?;
                            if ops::i32_eqz(ops::i64_lt_u(l639, ops::i64_extend_i32_u(s_i32_1))) != 0 {
                                break 'blk_162;
                            }
                            l640 = l639;
                            s_i32_1 = ops::i32_load(vm, 0, l564, 4u32)?;
                            'blk_164: {
                                if ops::i64_lt_u(l640, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                    l641 = 1i32;
                                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 42usize, l564, l640, host)?;
                                    l642 = s_i64_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l643 = s_i32_0;
                                    ops::i32_store8(vm, 0, l643, 0u32, l641)?;
                                    ops::i64_store(vm, 0, l643, 8u32, l642)?;
                                    s_i32_0 = l643;
                                } else {
                                    l644 = 0i32;
                                    l645 = 0i64;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l646 = s_i32_0;
                                    ops::i32_store8(vm, 0, l646, 0u32, l644)?;
                                    ops::i64_store(vm, 0, l646, 8u32, l645)?;
                                    s_i32_0 = l646;
                                }
                            }
                            l647 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l647, 0u32)?;
                            'blk_165: {
                                if s_i32_0 != 0 {
                                    s_i64_0 = ops::i64_load(vm, 0, l647, 8u32)?;
                                    l648 = s_i64_0;
                                    s_i64_0 = l648;
                                } else {
                                    break 'blk_162;
                                }
                            }
                            l649 = s_i64_0;
                            l639 = ops::i64_add(l639, 1i64);
                            l650 = l649;
                            s_i32_1 = ops::i32_load(vm, 0, l522, 4u32)?;
                            'blk_166: {
                                if ops::i64_lt_u(l650, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                    l651 = 1i32;
                                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 42usize, l522, l650, host)?;
                                    l652 = s_i64_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l653 = s_i32_0;
                                    ops::i32_store8(vm, 0, l653, 0u32, l651)?;
                                    ops::i64_store(vm, 0, l653, 8u32, l652)?;
                                    s_i32_0 = l653;
                                } else {
                                    l654 = 0i32;
                                    l655 = 0i64;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l656 = s_i32_0;
                                    ops::i32_store8(vm, 0, l656, 0u32, l654)?;
                                    ops::i64_store(vm, 0, l656, 8u32, l655)?;
                                    s_i32_0 = l656;
                                }
                            }
                            l657 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l657, 0u32)?;
                            'blk_167: {
                                if s_i32_0 != 0 {
                                    s_i64_0 = ops::i64_load(vm, 0, l657, 8u32)?;
                                    l658 = s_i64_0;
                                    s_i64_0 = l658;
                                } else {
                                    s_i64_0 = 0i64;
                                }
                            }
                            l659 = s_i64_0;
                            l660 = l649;
                            l661 = ops::i64_add(l659, 1i64);
                            s_i32_1 = ops::i32_load(vm, 0, l522, 4u32)?;
                            'blk_168: {
                                if ops::i64_lt_u(l660, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                    dispatch.call_p_i32_i64_i64_ret_void(vm, c_map, 44usize, l522, l660, l661, host)?;
                                    l662 = 1i32;
                                    l663 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                    l664 = s_i32_0;
                                    ops::i32_store8(vm, 0, l664, 0u32, l662)?;
                                    ops::i32_store8(vm, 0, l664, 1u32, l663)?;
                                    s_i32_0 = l664;
                                } else {
                                    l665 = 0i32;
                                    l666 = 2i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                    l667 = s_i32_0;
                                    ops::i32_store8(vm, 0, l667, 0u32, l665)?;
                                    ops::i32_store8(vm, 0, l667, 1u32, l666)?;
                                    s_i32_0 = l667;
                                }
                            }
                            l668 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l668, 0u32)?;
                            'blk_169: {
                                if s_i32_0 != 0 {
                                } else {
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l668, 1u32)?;
                                    l669 = s_i32_0;
                                }
                            }
                            'blk_170: {
                                if ops::i64_eq(l659, 0i64) != 0 {
                                    l670 = l649;
                                    l671 = l524;
                                    s_i32_1 = ops::i32_load(vm, 0, l523, 4u32)?;
                                    'blk_171: {
                                        if ops::i64_lt_u(l670, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                            dispatch.call_p_i32_i64_i64_ret_void(vm, c_map, 44usize, l523, l670, l671, host)?;
                                            l672 = 1i32;
                                            l673 = 0i32;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                            l674 = s_i32_0;
                                            ops::i32_store8(vm, 0, l674, 0u32, l672)?;
                                            ops::i32_store8(vm, 0, l674, 1u32, l673)?;
                                            s_i32_0 = l674;
                                        } else {
                                            l675 = 0i32;
                                            l676 = 2i32;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                            l677 = s_i32_0;
                                            ops::i32_store8(vm, 0, l677, 0u32, l675)?;
                                            ops::i32_store8(vm, 0, l677, 1u32, l676)?;
                                            s_i32_0 = l677;
                                        }
                                    }
                                    l678 = s_i32_0;
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l678, 0u32)?;
                                    'blk_172: {
                                        if s_i32_0 != 0 {
                                        } else {
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l678, 1u32)?;
                                            l679 = s_i32_0;
                                        }
                                    }
                                } else {
                                }
                            }
                            l680 = l365;
                            l681 = l649;
                            s_i32_1 = ops::i32_load(vm, 0, l680, 4u32)?;
                            'blk_173: {
                                if ops::i64_lt_u(l681, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                    l682 = 1i32;
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 37usize, l680, l681, host)?;
                                    l683 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                    l684 = s_i32_0;
                                    ops::i32_store8(vm, 0, l684, 0u32, l682)?;
                                    ops::i32_store(vm, 0, l684, 4u32, l683)?;
                                    s_i32_0 = l684;
                                } else {
                                    l685 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l686 = s_i32_0;
                                    ops::i32_store(vm, 0, l686, 0u32, ops::i32_add(l686, 16i32))?;
                                    ops::i32_store(vm, 0, l686, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l686, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l686, 12u32, 1i32)?;
                                    l687 = l686;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                    l688 = s_i32_0;
                                    ops::i32_store8(vm, 0, l688, 0u32, l685)?;
                                    ops::i32_store(vm, 0, l688, 4u32, l687)?;
                                    s_i32_0 = l688;
                                }
                            }
                            l689 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l689, 0u32)?;
                            'blk_174: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l689, 4u32)?;
                                    l690 = s_i32_0;
                                    l691 = l690;
                                    s_i32_0 = ops::i32_load(vm, 0, l691, 0u32)?;
                                    l692 = s_i32_0;
                                    s_i32_0 = ops::i32_load(vm, 0, l691, 4u32)?;
                                    l693 = s_i32_0;
                                    l694 = 0i32;
                                    'blk_175: {
                                        'blk_176: loop {
                                            vm.deduct_1(host)?;
                                            if ops::i32_ge_u(l694, l693) != 0 {
                                                break 'blk_175;
                                            }
                                            s_i64_0 = ops::i64_load(vm, 0, ops::i32_add(l692, ops::i32_mul(l694, 8i32)), 0u32)?;
                                            l695 = s_i64_0;
                                            'blk_177: {
                                                l696 = l358;
                                                l697 = l695;
                                                s_i32_1 = ops::i32_load(vm, 0, l696, 4u32)?;
                                                'blk_178: {
                                                    if ops::i64_lt_u(l697, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                        l698 = 1i32;
                                                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 37usize, l696, l697, host)?;
                                                        l699 = s_i32_0;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                                        l700 = s_i32_0;
                                                        ops::i32_store8(vm, 0, l700, 0u32, l698)?;
                                                        ops::i32_store(vm, 0, l700, 4u32, l699)?;
                                                        s_i32_0 = l700;
                                                    } else {
                                                        l701 = 0i32;
                                                        l702 = 0i32;
                                                        l703 = 0i32;
                                                        l704 = 0i32;
                                                        l705 = 0i32;
                                                        l706 = 0i32;
                                                        l707 = 0i32;
                                                        l708 = 0i64;
                                                        l709 = 0i64;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                        l710 = s_i32_0;
                                                        ops::i64_store(vm, 0, l710, 0u32, l708)?;
                                                        ops::i64_store(vm, 0, l710, 8u32, l709)?;
                                                        l711 = l710;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                        l712 = s_i32_0;
                                                        ops::i32_store(vm, 0, l712, 0u32, ops::i32_add(l712, 16i32))?;
                                                        ops::i32_store(vm, 0, l712, 4u32, 0i32)?;
                                                        ops::i32_store(vm, 0, l712, 8u32, 0i32)?;
                                                        ops::i32_store(vm, 0, l712, 12u32, 1i32)?;
                                                        l713 = l712;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                        l714 = s_i32_0;
                                                        ops::i32_store(vm, 0, l714, 0u32, ops::i32_add(l714, 16i32))?;
                                                        ops::i32_store(vm, 0, l714, 4u32, 0i32)?;
                                                        ops::i32_store(vm, 0, l714, 8u32, 0i32)?;
                                                        ops::i32_store(vm, 0, l714, 12u32, 1i32)?;
                                                        l715 = l714;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                        l716 = s_i32_0;
                                                        ops::i32_store(vm, 0, l716, 0u32, ops::i32_add(l716, 16i32))?;
                                                        ops::i32_store(vm, 0, l716, 4u32, 0i32)?;
                                                        ops::i32_store(vm, 0, l716, 8u32, 0i32)?;
                                                        ops::i32_store(vm, 0, l716, 12u32, 1i32)?;
                                                        l717 = l716;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                        l718 = s_i32_0;
                                                        ops::i32_store(vm, 0, l718, 0u32, ops::i32_add(l718, 16i32))?;
                                                        ops::i32_store(vm, 0, l718, 4u32, 0i32)?;
                                                        ops::i32_store(vm, 0, l718, 8u32, 0i32)?;
                                                        ops::i32_store(vm, 0, l718, 12u32, 1i32)?;
                                                        l719 = l718;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                        l720 = s_i32_0;
                                                        ops::i32_store(vm, 0, l720, 0u32, ops::i32_add(l720, 16i32))?;
                                                        ops::i32_store(vm, 0, l720, 4u32, 0i32)?;
                                                        ops::i32_store(vm, 0, l720, 8u32, 0i32)?;
                                                        ops::i32_store(vm, 0, l720, 12u32, 1i32)?;
                                                        l721 = l720;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                        l722 = s_i32_0;
                                                        ops::i32_store(vm, 0, l722, 0u32, ops::i32_add(l722, 16i32))?;
                                                        ops::i32_store(vm, 0, l722, 4u32, 0i32)?;
                                                        ops::i32_store(vm, 0, l722, 8u32, 0i32)?;
                                                        ops::i32_store(vm, 0, l722, 12u32, 1i32)?;
                                                        l723 = l722;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                        l724 = s_i32_0;
                                                        ops::i32_store(vm, 0, l724, 0u32, ops::i32_add(l724, 16i32))?;
                                                        ops::i32_store(vm, 0, l724, 4u32, 0i32)?;
                                                        ops::i32_store(vm, 0, l724, 8u32, 0i32)?;
                                                        ops::i32_store(vm, 0, l724, 12u32, 1i32)?;
                                                        l725 = l724;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                        l726 = s_i32_0;
                                                        ops::i32_store(vm, 0, l726, 0u32, ops::i32_add(l726, 16i32))?;
                                                        ops::i32_store(vm, 0, l726, 4u32, 0i32)?;
                                                        ops::i32_store(vm, 0, l726, 8u32, 0i32)?;
                                                        ops::i32_store(vm, 0, l726, 12u32, 1i32)?;
                                                        l727 = l726;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 44i32, host)?;
                                                        l728 = s_i32_0;
                                                        ops::i32_store8(vm, 0, l728, 0u32, l702)?;
                                                        ops::i32_store8(vm, 0, l728, 1u32, l703)?;
                                                        ops::i32_store8(vm, 0, l728, 2u32, l704)?;
                                                        ops::i32_store8(vm, 0, l728, 3u32, l705)?;
                                                        ops::i32_store8(vm, 0, l728, 4u32, l706)?;
                                                        ops::i32_store8(vm, 0, l728, 5u32, l707)?;
                                                        ops::i32_store(vm, 0, l728, 8u32, l711)?;
                                                        ops::i32_store(vm, 0, l728, 12u32, l713)?;
                                                        ops::i32_store(vm, 0, l728, 16u32, l715)?;
                                                        ops::i32_store(vm, 0, l728, 20u32, l717)?;
                                                        ops::i32_store(vm, 0, l728, 24u32, l719)?;
                                                        ops::i32_store(vm, 0, l728, 28u32, l721)?;
                                                        ops::i32_store(vm, 0, l728, 32u32, l723)?;
                                                        ops::i32_store(vm, 0, l728, 36u32, l725)?;
                                                        ops::i32_store(vm, 0, l728, 40u32, l727)?;
                                                        l729 = l728;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                                        l730 = s_i32_0;
                                                        vm.deduct_1(host)?;
                                                        ops::i32_store8(vm, 0, l730, 0u32, l701)?;
                                                        ops::i32_store(vm, 0, l730, 4u32, l729)?;
                                                        s_i32_0 = l730;
                                                    }
                                                }
                                                l731 = s_i32_0;
                                                s_i32_0 = ops::i32_load8_u(vm, 0, l731, 0u32)?;
                                                'blk_179: {
                                                    if s_i32_0 != 0 {
                                                        s_i32_0 = ops::i32_load(vm, 0, l731, 4u32)?;
                                                        l732 = s_i32_0;
                                                        s_i32_0 = ops::i32_load8_u(vm, 0, l732, 5u32)?;
                                                    } else {
                                                        s_i32_0 = 1i32;
                                                    }
                                                }
                                                l733 = s_i32_0;
                                                l734 = l695;
                                                s_i32_1 = ops::i32_load(vm, 0, l563, 4u32)?;
                                                'blk_180: {
                                                    if ops::i64_lt_u(l734, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                        l735 = 1i32;
                                                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 39usize, l563, l734, host)?;
                                                        l736 = s_i32_0;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                                        l737 = s_i32_0;
                                                        ops::i32_store8(vm, 0, l737, 0u32, l735)?;
                                                        ops::i32_store8(vm, 0, l737, 1u32, l736)?;
                                                        s_i32_0 = l737;
                                                    } else {
                                                        l738 = 0i32;
                                                        l739 = 0i32;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                                        l740 = s_i32_0;
                                                        ops::i32_store8(vm, 0, l740, 0u32, l738)?;
                                                        ops::i32_store8(vm, 0, l740, 1u32, l739)?;
                                                        s_i32_0 = l740;
                                                    }
                                                }
                                                l741 = s_i32_0;
                                                s_i32_0 = ops::i32_load8_u(vm, 0, l741, 0u32)?;
                                                'blk_181: {
                                                    if s_i32_0 != 0 {
                                                        s_i32_0 = ops::i32_load8_u(vm, 0, l741, 1u32)?;
                                                        l742 = s_i32_0;
                                                        s_i32_0 = l742;
                                                    } else {
                                                        s_i32_0 = 1i32;
                                                    }
                                                }
                                                l743 = s_i32_0;
                                                'blk_182: {
                                                    if ops::i32_eqz(l733) != 0 {
                                                        s_i32_0 = ops::i32_eqz(l743);
                                                    } else {
                                                        s_i32_0 = 0i32;
                                                    }
                                                }
                                                'blk_183: {
                                                    if s_i32_0 != 0 {
                                                        l744 = l695;
                                                        l745 = 1i32;
                                                        s_i32_1 = ops::i32_load(vm, 0, l563, 4u32)?;
                                                        'blk_184: {
                                                            if ops::i64_lt_u(l744, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                                dispatch.call_p_i32_i64_i32_ret_void(vm, c_map, 40usize, l563, l744, l745, host)?;
                                                                l746 = 1i32;
                                                                l747 = 0i32;
                                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                                                l748 = s_i32_0;
                                                                ops::i32_store8(vm, 0, l748, 0u32, l746)?;
                                                                ops::i32_store8(vm, 0, l748, 1u32, l747)?;
                                                                s_i32_0 = l748;
                                                            } else {
                                                                l749 = 0i32;
                                                                l750 = 2i32;
                                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                                                l751 = s_i32_0;
                                                                ops::i32_store8(vm, 0, l751, 0u32, l749)?;
                                                                ops::i32_store8(vm, 0, l751, 1u32, l750)?;
                                                                s_i32_0 = l751;
                                                            }
                                                        }
                                                        l752 = s_i32_0;
                                                        s_i32_0 = ops::i32_load8_u(vm, 0, l752, 0u32)?;
                                                        'blk_185: {
                                                            if s_i32_0 != 0 {
                                                            } else {
                                                                s_i32_0 = ops::i32_load8_u(vm, 0, l752, 1u32)?;
                                                                l753 = s_i32_0;
                                                            }
                                                        }
                                                        dispatch.call_p_i32_i64_ret_void(vm, c_map, 41usize, l564, l695, host)?;
                                                    } else {
                                                    }
                                                }
                                            }
                                            l694 = ops::i32_add(l694, 1i32);
                                            continue 'blk_176;
                                            break 'blk_176;
                                        }
                                    }
                                } else {
                                }
                            }
                            continue 'blk_163;
                            break 'blk_163;
                        }
                    }
                } else {
                }
            }
            l524 = ops::i64_add(l524, 1i64);
            continue 'blk_145;
            break 'blk_145;
        }
    }
    s_i32_0 = dispatch.call_p_i64_i64_ret_i32(vm, c_map, 43usize, -1i64, l359, host)?;
    l754 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 34usize, 0i32, l359, host)?;
    l755 = s_i32_0;
    l756 = 0i64;
    'blk_186: {
        'blk_187: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l756, l359)) != 0 {
                break 'blk_186;
            }
            l757 = l358;
            l758 = l756;
            s_i32_1 = ops::i32_load(vm, 0, l757, 4u32)?;
            'blk_188: {
                if ops::i64_lt_u(l758, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    l759 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 37usize, l757, l758, host)?;
                    l760 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                    l761 = s_i32_0;
                    ops::i32_store8(vm, 0, l761, 0u32, l759)?;
                    ops::i32_store(vm, 0, l761, 4u32, l760)?;
                    s_i32_0 = l761;
                } else {
                    l762 = 0i32;
                    l763 = 0i32;
                    l764 = 0i32;
                    l765 = 0i32;
                    l766 = 0i32;
                    l767 = 0i32;
                    l768 = 0i32;
                    l769 = 0i64;
                    l770 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l771 = s_i32_0;
                    ops::i64_store(vm, 0, l771, 0u32, l769)?;
                    ops::i64_store(vm, 0, l771, 8u32, l770)?;
                    l772 = l771;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l773 = s_i32_0;
                    ops::i32_store(vm, 0, l773, 0u32, ops::i32_add(l773, 16i32))?;
                    ops::i32_store(vm, 0, l773, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l773, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l773, 12u32, 1i32)?;
                    l774 = l773;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l775 = s_i32_0;
                    ops::i32_store(vm, 0, l775, 0u32, ops::i32_add(l775, 16i32))?;
                    ops::i32_store(vm, 0, l775, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l775, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l775, 12u32, 1i32)?;
                    l776 = l775;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l777 = s_i32_0;
                    ops::i32_store(vm, 0, l777, 0u32, ops::i32_add(l777, 16i32))?;
                    ops::i32_store(vm, 0, l777, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l777, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l777, 12u32, 1i32)?;
                    l778 = l777;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l779 = s_i32_0;
                    ops::i32_store(vm, 0, l779, 0u32, ops::i32_add(l779, 16i32))?;
                    ops::i32_store(vm, 0, l779, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l779, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l779, 12u32, 1i32)?;
                    l780 = l779;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l781 = s_i32_0;
                    ops::i32_store(vm, 0, l781, 0u32, ops::i32_add(l781, 16i32))?;
                    ops::i32_store(vm, 0, l781, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l781, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l781, 12u32, 1i32)?;
                    l782 = l781;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l783 = s_i32_0;
                    ops::i32_store(vm, 0, l783, 0u32, ops::i32_add(l783, 16i32))?;
                    ops::i32_store(vm, 0, l783, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l783, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l783, 12u32, 1i32)?;
                    l784 = l783;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l785 = s_i32_0;
                    ops::i32_store(vm, 0, l785, 0u32, ops::i32_add(l785, 16i32))?;
                    ops::i32_store(vm, 0, l785, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l785, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l785, 12u32, 1i32)?;
                    l786 = l785;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l787 = s_i32_0;
                    ops::i32_store(vm, 0, l787, 0u32, ops::i32_add(l787, 16i32))?;
                    ops::i32_store(vm, 0, l787, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l787, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l787, 12u32, 1i32)?;
                    l788 = l787;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 44i32, host)?;
                    l789 = s_i32_0;
                    ops::i32_store8(vm, 0, l789, 0u32, l763)?;
                    ops::i32_store8(vm, 0, l789, 1u32, l764)?;
                    ops::i32_store8(vm, 0, l789, 2u32, l765)?;
                    ops::i32_store8(vm, 0, l789, 3u32, l766)?;
                    ops::i32_store8(vm, 0, l789, 4u32, l767)?;
                    ops::i32_store8(vm, 0, l789, 5u32, l768)?;
                    ops::i32_store(vm, 0, l789, 8u32, l772)?;
                    ops::i32_store(vm, 0, l789, 12u32, l774)?;
                    ops::i32_store(vm, 0, l789, 16u32, l776)?;
                    ops::i32_store(vm, 0, l789, 20u32, l778)?;
                    ops::i32_store(vm, 0, l789, 24u32, l780)?;
                    ops::i32_store(vm, 0, l789, 28u32, l782)?;
                    ops::i32_store(vm, 0, l789, 32u32, l784)?;
                    ops::i32_store(vm, 0, l789, 36u32, l786)?;
                    ops::i32_store(vm, 0, l789, 40u32, l788)?;
                    l790 = l789;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                    l791 = s_i32_0;
                    ops::i32_store8(vm, 0, l791, 0u32, l762)?;
                    ops::i32_store(vm, 0, l791, 4u32, l790)?;
                    s_i32_0 = l791;
                }
            }
            vm.deduct_1(host)?;
            l792 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l792, 0u32)?;
            'blk_189: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l792, 4u32)?;
                    l793 = s_i32_0;
                    s_i32_0 = l793;
                } else {
                    break 'blk_186;
                }
            }
            l794 = s_i32_0;
            l795 = l756;
            s_i32_1 = ops::i32_load(vm, 0, l366, 4u32)?;
            'blk_190: {
                if ops::i64_lt_u(l795, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    l796 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 39usize, l366, l795, host)?;
                    l797 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                    l798 = s_i32_0;
                    ops::i32_store8(vm, 0, l798, 0u32, l796)?;
                    ops::i32_store8(vm, 0, l798, 1u32, l797)?;
                    s_i32_0 = l798;
                } else {
                    l799 = 0i32;
                    l800 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                    l801 = s_i32_0;
                    ops::i32_store8(vm, 0, l801, 0u32, l799)?;
                    ops::i32_store8(vm, 0, l801, 1u32, l800)?;
                    s_i32_0 = l801;
                }
            }
            l802 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l802, 0u32)?;
            'blk_191: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load8_u(vm, 0, l802, 1u32)?;
                    l803 = s_i32_0;
                    s_i32_0 = l803;
                } else {
                    s_i32_0 = 1i32;
                }
            }
            l804 = s_i32_0;
            l805 = l756;
            s_i32_1 = ops::i32_load(vm, 0, l522, 4u32)?;
            'blk_192: {
                if ops::i64_lt_u(l805, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    l806 = 1i32;
                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 42usize, l522, l805, host)?;
                    l807 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l808 = s_i32_0;
                    ops::i32_store8(vm, 0, l808, 0u32, l806)?;
                    ops::i64_store(vm, 0, l808, 8u32, l807)?;
                    s_i32_0 = l808;
                } else {
                    l809 = 0i32;
                    l810 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l811 = s_i32_0;
                    ops::i32_store8(vm, 0, l811, 0u32, l809)?;
                    ops::i64_store(vm, 0, l811, 8u32, l810)?;
                    s_i32_0 = l811;
                }
            }
            l812 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l812, 0u32)?;
            'blk_193: {
                if s_i32_0 != 0 {
                    s_i64_0 = ops::i64_load(vm, 0, l812, 8u32)?;
                    l813 = s_i64_0;
                    s_i64_0 = l813;
                } else {
                    s_i64_0 = 0i64;
                }
            }
            l814 = s_i64_0;
            l815 = l756;
            s_i32_1 = ops::i32_load(vm, 0, l523, 4u32)?;
            'blk_194: {
                if ops::i64_lt_u(l815, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    l816 = 1i32;
                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 42usize, l523, l815, host)?;
                    l817 = s_i64_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l818 = s_i32_0;
                    ops::i32_store8(vm, 0, l818, 0u32, l816)?;
                    ops::i64_store(vm, 0, l818, 8u32, l817)?;
                    s_i32_0 = l818;
                } else {
                    l819 = 0i32;
                    l820 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l821 = s_i32_0;
                    ops::i32_store8(vm, 0, l821, 0u32, l819)?;
                    ops::i64_store(vm, 0, l821, 8u32, l820)?;
                    s_i32_0 = l821;
                }
            }
            l822 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l822, 0u32)?;
            'blk_195: {
                if s_i32_0 != 0 {
                    s_i64_0 = ops::i64_load(vm, 0, l822, 8u32)?;
                    l823 = s_i64_0;
                    s_i64_0 = l823;
                } else {
                    s_i64_0 = -1i64;
                }
            }
            l824 = s_i64_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l794, 5u32)?;
            'blk_196: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    'blk_197: {
                        if ops::i32_eqz(l804) != 0 {
                            'blk_198: {
                                if ops::i64_eq(l814, 1i64) != 0 {
                                    s_i32_0 = ops::i64_ne(l824, -1i64);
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
            'blk_199: {
                if s_i32_0 != 0 {
                    l825 = l358;
                    l826 = l824;
                    s_i32_1 = ops::i32_load(vm, 0, l825, 4u32)?;
                    'blk_200: {
                        if ops::i64_lt_u(l826, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                            l827 = 1i32;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 37usize, l825, l826, host)?;
                            l828 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                            l829 = s_i32_0;
                            ops::i32_store8(vm, 0, l829, 0u32, l827)?;
                            ops::i32_store(vm, 0, l829, 4u32, l828)?;
                            s_i32_0 = l829;
                        } else {
                            l830 = 0i32;
                            l831 = 0i32;
                            l832 = 0i32;
                            l833 = 0i32;
                            l834 = 0i32;
                            l835 = 0i32;
                            l836 = 0i32;
                            l837 = 0i64;
                            l838 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l839 = s_i32_0;
                            ops::i64_store(vm, 0, l839, 0u32, l837)?;
                            ops::i64_store(vm, 0, l839, 8u32, l838)?;
                            l840 = l839;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l841 = s_i32_0;
                            ops::i32_store(vm, 0, l841, 0u32, ops::i32_add(l841, 16i32))?;
                            ops::i32_store(vm, 0, l841, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l841, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l841, 12u32, 1i32)?;
                            l842 = l841;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l843 = s_i32_0;
                            ops::i32_store(vm, 0, l843, 0u32, ops::i32_add(l843, 16i32))?;
                            ops::i32_store(vm, 0, l843, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l843, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l843, 12u32, 1i32)?;
                            l844 = l843;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l845 = s_i32_0;
                            ops::i32_store(vm, 0, l845, 0u32, ops::i32_add(l845, 16i32))?;
                            ops::i32_store(vm, 0, l845, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l845, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l845, 12u32, 1i32)?;
                            l846 = l845;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l847 = s_i32_0;
                            ops::i32_store(vm, 0, l847, 0u32, ops::i32_add(l847, 16i32))?;
                            ops::i32_store(vm, 0, l847, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l847, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l847, 12u32, 1i32)?;
                            l848 = l847;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l849 = s_i32_0;
                            ops::i32_store(vm, 0, l849, 0u32, ops::i32_add(l849, 16i32))?;
                            ops::i32_store(vm, 0, l849, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l849, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l849, 12u32, 1i32)?;
                            vm.deduct_1(host)?;
                            l850 = l849;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l851 = s_i32_0;
                            ops::i32_store(vm, 0, l851, 0u32, ops::i32_add(l851, 16i32))?;
                            ops::i32_store(vm, 0, l851, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l851, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l851, 12u32, 1i32)?;
                            l852 = l851;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l853 = s_i32_0;
                            ops::i32_store(vm, 0, l853, 0u32, ops::i32_add(l853, 16i32))?;
                            ops::i32_store(vm, 0, l853, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l853, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l853, 12u32, 1i32)?;
                            l854 = l853;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l855 = s_i32_0;
                            ops::i32_store(vm, 0, l855, 0u32, ops::i32_add(l855, 16i32))?;
                            ops::i32_store(vm, 0, l855, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l855, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l855, 12u32, 1i32)?;
                            l856 = l855;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 44i32, host)?;
                            l857 = s_i32_0;
                            ops::i32_store8(vm, 0, l857, 0u32, l831)?;
                            ops::i32_store8(vm, 0, l857, 1u32, l832)?;
                            ops::i32_store8(vm, 0, l857, 2u32, l833)?;
                            ops::i32_store8(vm, 0, l857, 3u32, l834)?;
                            ops::i32_store8(vm, 0, l857, 4u32, l835)?;
                            ops::i32_store8(vm, 0, l857, 5u32, l836)?;
                            ops::i32_store(vm, 0, l857, 8u32, l840)?;
                            ops::i32_store(vm, 0, l857, 12u32, l842)?;
                            ops::i32_store(vm, 0, l857, 16u32, l844)?;
                            ops::i32_store(vm, 0, l857, 20u32, l846)?;
                            ops::i32_store(vm, 0, l857, 24u32, l848)?;
                            ops::i32_store(vm, 0, l857, 28u32, l850)?;
                            ops::i32_store(vm, 0, l857, 32u32, l852)?;
                            ops::i32_store(vm, 0, l857, 36u32, l854)?;
                            ops::i32_store(vm, 0, l857, 40u32, l856)?;
                            l858 = l857;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                            l859 = s_i32_0;
                            ops::i32_store8(vm, 0, l859, 0u32, l830)?;
                            ops::i32_store(vm, 0, l859, 4u32, l858)?;
                            s_i32_0 = l859;
                        }
                    }
                    l860 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l860, 0u32)?;
                    'blk_201: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l860, 4u32)?;
                            l861 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l861, 0u32)?;
                            s_i32_1 = ops::i32_load8_u(vm, 0, l794, 0u32)?;
                            s_i32_0 = ops::i32_eq(s_i32_0, s_i32_1);
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    l862 = s_i32_0;
                    'blk_202: {
                        if l862 != 0 {
                            l863 = l756;
                            l864 = l824;
                            s_i32_1 = ops::i32_load(vm, 0, l754, 4u32)?;
                            'blk_203: {
                                if ops::i64_lt_u(l863, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                    dispatch.call_p_i32_i64_i64_ret_void(vm, c_map, 44usize, l754, l863, l864, host)?;
                                    l865 = 1i32;
                                    l866 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                    l867 = s_i32_0;
                                    ops::i32_store8(vm, 0, l867, 0u32, l865)?;
                                    ops::i32_store8(vm, 0, l867, 1u32, l866)?;
                                    s_i32_0 = l867;
                                } else {
                                    l868 = 0i32;
                                    l869 = 2i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                    l870 = s_i32_0;
                                    ops::i32_store8(vm, 0, l870, 0u32, l868)?;
                                    ops::i32_store8(vm, 0, l870, 1u32, l869)?;
                                    s_i32_0 = l870;
                                }
                            }
                            l871 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l871, 0u32)?;
                            'blk_204: {
                                if s_i32_0 != 0 {
                                } else {
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l871, 1u32)?;
                                    l872 = s_i32_0;
                                }
                            }
                            l873 = l756;
                            l874 = 1i32;
                            s_i32_1 = ops::i32_load(vm, 0, l755, 4u32)?;
                            'blk_205: {
                                if ops::i64_lt_u(l873, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                    dispatch.call_p_i32_i64_i32_ret_void(vm, c_map, 40usize, l755, l873, l874, host)?;
                                    l875 = 1i32;
                                    l876 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                    l877 = s_i32_0;
                                    ops::i32_store8(vm, 0, l877, 0u32, l875)?;
                                    ops::i32_store8(vm, 0, l877, 1u32, l876)?;
                                    s_i32_0 = l877;
                                } else {
                                    l878 = 0i32;
                                    l879 = 2i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                    l880 = s_i32_0;
                                    ops::i32_store8(vm, 0, l880, 0u32, l878)?;
                                    ops::i32_store8(vm, 0, l880, 1u32, l879)?;
                                    s_i32_0 = l880;
                                }
                            }
                            l881 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l881, 0u32)?;
                            'blk_206: {
                                if s_i32_0 != 0 {
                                } else {
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l881, 1u32)?;
                                    l882 = s_i32_0;
                                }
                            }
                        } else {
                        }
                    }
                } else {
                }
            }
            l756 = ops::i64_add(l756, 1i64);
            continue 'blk_187;
            break 'blk_187;
        }
    }
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, l359, host)?;
    l883 = s_i32_0;
    l884 = 0i64;
    'blk_207: {
        'blk_208: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l884, l359)) != 0 {
                break 'blk_207;
            }
            l885 = l884;
            s_i32_1 = ops::i32_load(vm, 0, l755, 4u32)?;
            'blk_209: {
                if ops::i64_lt_u(l885, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    l886 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 39usize, l755, l885, host)?;
                    l887 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                    l888 = s_i32_0;
                    ops::i32_store8(vm, 0, l888, 0u32, l886)?;
                    ops::i32_store8(vm, 0, l888, 1u32, l887)?;
                    s_i32_0 = l888;
                } else {
                    l889 = 0i32;
                    l890 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                    l891 = s_i32_0;
                    ops::i32_store8(vm, 0, l891, 0u32, l889)?;
                    ops::i32_store8(vm, 0, l891, 1u32, l890)?;
                    s_i32_0 = l891;
                }
            }
            l892 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l892, 0u32)?;
            'blk_210: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load8_u(vm, 0, l892, 1u32)?;
                    l893 = s_i32_0;
                    s_i32_0 = l893;
                } else {
                    s_i32_0 = 1i32;
                }
            }
            l894 = s_i32_0;
            'blk_211: {
                if ops::i32_eqz(l894) != 0 {
                    l895 = l358;
                    l896 = l884;
                    s_i32_1 = ops::i32_load(vm, 0, l895, 4u32)?;
                    'blk_212: {
                        if ops::i64_lt_u(l896, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                            l897 = 1i32;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 37usize, l895, l896, host)?;
                            l898 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                            l899 = s_i32_0;
                            ops::i32_store8(vm, 0, l899, 0u32, l897)?;
                            ops::i32_store(vm, 0, l899, 4u32, l898)?;
                            s_i32_0 = l899;
                        } else {
                            l900 = 0i32;
                            l901 = 0i32;
                            l902 = 0i32;
                            l903 = 0i32;
                            l904 = 0i32;
                            l905 = 0i32;
                            l906 = 0i32;
                            l907 = 0i64;
                            l908 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l909 = s_i32_0;
                            ops::i64_store(vm, 0, l909, 0u32, l907)?;
                            ops::i64_store(vm, 0, l909, 8u32, l908)?;
                            l910 = l909;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l911 = s_i32_0;
                            ops::i32_store(vm, 0, l911, 0u32, ops::i32_add(l911, 16i32))?;
                            ops::i32_store(vm, 0, l911, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l911, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l911, 12u32, 1i32)?;
                            l912 = l911;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l913 = s_i32_0;
                            ops::i32_store(vm, 0, l913, 0u32, ops::i32_add(l913, 16i32))?;
                            ops::i32_store(vm, 0, l913, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l913, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l913, 12u32, 1i32)?;
                            l914 = l913;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l915 = s_i32_0;
                            ops::i32_store(vm, 0, l915, 0u32, ops::i32_add(l915, 16i32))?;
                            ops::i32_store(vm, 0, l915, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l915, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l915, 12u32, 1i32)?;
                            l916 = l915;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l917 = s_i32_0;
                            ops::i32_store(vm, 0, l917, 0u32, ops::i32_add(l917, 16i32))?;
                            ops::i32_store(vm, 0, l917, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l917, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l917, 12u32, 1i32)?;
                            l918 = l917;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l919 = s_i32_0;
                            ops::i32_store(vm, 0, l919, 0u32, ops::i32_add(l919, 16i32))?;
                            ops::i32_store(vm, 0, l919, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l919, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l919, 12u32, 1i32)?;
                            l920 = l919;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l921 = s_i32_0;
                            ops::i32_store(vm, 0, l921, 0u32, ops::i32_add(l921, 16i32))?;
                            ops::i32_store(vm, 0, l921, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l921, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l921, 12u32, 1i32)?;
                            l922 = l921;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l923 = s_i32_0;
                            ops::i32_store(vm, 0, l923, 0u32, ops::i32_add(l923, 16i32))?;
                            ops::i32_store(vm, 0, l923, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l923, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l923, 12u32, 1i32)?;
                            l924 = l923;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l925 = s_i32_0;
                            ops::i32_store(vm, 0, l925, 0u32, ops::i32_add(l925, 16i32))?;
                            ops::i32_store(vm, 0, l925, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l925, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l925, 12u32, 1i32)?;
                            l926 = l925;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 44i32, host)?;
                            l927 = s_i32_0;
                            ops::i32_store8(vm, 0, l927, 0u32, l901)?;
                            ops::i32_store8(vm, 0, l927, 1u32, l902)?;
                            ops::i32_store8(vm, 0, l927, 2u32, l903)?;
                            ops::i32_store8(vm, 0, l927, 3u32, l904)?;
                            ops::i32_store8(vm, 0, l927, 4u32, l905)?;
                            ops::i32_store8(vm, 0, l927, 5u32, l906)?;
                            ops::i32_store(vm, 0, l927, 8u32, l910)?;
                            vm.deduct_1(host)?;
                            ops::i32_store(vm, 0, l927, 12u32, l912)?;
                            ops::i32_store(vm, 0, l927, 16u32, l914)?;
                            ops::i32_store(vm, 0, l927, 20u32, l916)?;
                            ops::i32_store(vm, 0, l927, 24u32, l918)?;
                            ops::i32_store(vm, 0, l927, 28u32, l920)?;
                            ops::i32_store(vm, 0, l927, 32u32, l922)?;
                            ops::i32_store(vm, 0, l927, 36u32, l924)?;
                            ops::i32_store(vm, 0, l927, 40u32, l926)?;
                            l928 = l927;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                            l929 = s_i32_0;
                            ops::i32_store8(vm, 0, l929, 0u32, l900)?;
                            ops::i32_store(vm, 0, l929, 4u32, l928)?;
                            s_i32_0 = l929;
                        }
                    }
                    l930 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l930, 0u32)?;
                    'blk_213: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l930, 4u32)?;
                            l931 = s_i32_0;
                            s_i32_0 = l931;
                        } else {
                            break 'blk_207;
                        }
                    }
                    l932 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, 4i64, host)?;
                    l933 = s_i32_0;
                    l934 = 0i64;
                    'blk_214: {
                        'blk_215: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_eqz(ops::i64_lt_u(l934, l359)) != 0 {
                                break 'blk_214;
                            }
                            l935 = l934;
                            s_i32_1 = ops::i32_load(vm, 0, l754, 4u32)?;
                            'blk_216: {
                                if ops::i64_lt_u(l935, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                    l936 = 1i32;
                                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 42usize, l754, l935, host)?;
                                    l937 = s_i64_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l938 = s_i32_0;
                                    ops::i32_store8(vm, 0, l938, 0u32, l936)?;
                                    ops::i64_store(vm, 0, l938, 8u32, l937)?;
                                    s_i32_0 = l938;
                                } else {
                                    l939 = 0i32;
                                    l940 = 0i64;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l941 = s_i32_0;
                                    ops::i32_store8(vm, 0, l941, 0u32, l939)?;
                                    ops::i64_store(vm, 0, l941, 8u32, l940)?;
                                    s_i32_0 = l941;
                                }
                            }
                            l942 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l942, 0u32)?;
                            'blk_217: {
                                if s_i32_0 != 0 {
                                    s_i64_0 = ops::i64_load(vm, 0, l942, 8u32)?;
                                    l943 = s_i64_0;
                                    s_i64_0 = l943;
                                } else {
                                    s_i64_0 = -1i64;
                                }
                            }
                            l944 = s_i64_0;
                            'blk_218: {
                                if ops::i64_eq(l944, l884) != 0 {
                                    l945 = l358;
                                    l946 = l934;
                                    s_i32_1 = ops::i32_load(vm, 0, l945, 4u32)?;
                                    'blk_219: {
                                        if ops::i64_lt_u(l946, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                            l947 = 1i32;
                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 37usize, l945, l946, host)?;
                                            l948 = s_i32_0;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                            l949 = s_i32_0;
                                            ops::i32_store8(vm, 0, l949, 0u32, l947)?;
                                            ops::i32_store(vm, 0, l949, 4u32, l948)?;
                                            s_i32_0 = l949;
                                        } else {
                                            l950 = 0i32;
                                            l951 = 0i32;
                                            l952 = 0i32;
                                            l953 = 0i32;
                                            l954 = 0i32;
                                            l955 = 0i32;
                                            l956 = 0i32;
                                            l957 = 0i64;
                                            l958 = 0i64;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                            l959 = s_i32_0;
                                            ops::i64_store(vm, 0, l959, 0u32, l957)?;
                                            ops::i64_store(vm, 0, l959, 8u32, l958)?;
                                            l960 = l959;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                            l961 = s_i32_0;
                                            ops::i32_store(vm, 0, l961, 0u32, ops::i32_add(l961, 16i32))?;
                                            ops::i32_store(vm, 0, l961, 4u32, 0i32)?;
                                            ops::i32_store(vm, 0, l961, 8u32, 0i32)?;
                                            ops::i32_store(vm, 0, l961, 12u32, 1i32)?;
                                            l962 = l961;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                            l963 = s_i32_0;
                                            ops::i32_store(vm, 0, l963, 0u32, ops::i32_add(l963, 16i32))?;
                                            ops::i32_store(vm, 0, l963, 4u32, 0i32)?;
                                            ops::i32_store(vm, 0, l963, 8u32, 0i32)?;
                                            ops::i32_store(vm, 0, l963, 12u32, 1i32)?;
                                            l964 = l963;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                            l965 = s_i32_0;
                                            ops::i32_store(vm, 0, l965, 0u32, ops::i32_add(l965, 16i32))?;
                                            ops::i32_store(vm, 0, l965, 4u32, 0i32)?;
                                            ops::i32_store(vm, 0, l965, 8u32, 0i32)?;
                                            ops::i32_store(vm, 0, l965, 12u32, 1i32)?;
                                            l966 = l965;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                            l967 = s_i32_0;
                                            ops::i32_store(vm, 0, l967, 0u32, ops::i32_add(l967, 16i32))?;
                                            ops::i32_store(vm, 0, l967, 4u32, 0i32)?;
                                            ops::i32_store(vm, 0, l967, 8u32, 0i32)?;
                                            ops::i32_store(vm, 0, l967, 12u32, 1i32)?;
                                            l968 = l967;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                            l969 = s_i32_0;
                                            ops::i32_store(vm, 0, l969, 0u32, ops::i32_add(l969, 16i32))?;
                                            ops::i32_store(vm, 0, l969, 4u32, 0i32)?;
                                            ops::i32_store(vm, 0, l969, 8u32, 0i32)?;
                                            ops::i32_store(vm, 0, l969, 12u32, 1i32)?;
                                            l970 = l969;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                            l971 = s_i32_0;
                                            ops::i32_store(vm, 0, l971, 0u32, ops::i32_add(l971, 16i32))?;
                                            ops::i32_store(vm, 0, l971, 4u32, 0i32)?;
                                            ops::i32_store(vm, 0, l971, 8u32, 0i32)?;
                                            ops::i32_store(vm, 0, l971, 12u32, 1i32)?;
                                            l972 = l971;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                            l973 = s_i32_0;
                                            ops::i32_store(vm, 0, l973, 0u32, ops::i32_add(l973, 16i32))?;
                                            ops::i32_store(vm, 0, l973, 4u32, 0i32)?;
                                            ops::i32_store(vm, 0, l973, 8u32, 0i32)?;
                                            ops::i32_store(vm, 0, l973, 12u32, 1i32)?;
                                            l974 = l973;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                            l975 = s_i32_0;
                                            ops::i32_store(vm, 0, l975, 0u32, ops::i32_add(l975, 16i32))?;
                                            ops::i32_store(vm, 0, l975, 4u32, 0i32)?;
                                            ops::i32_store(vm, 0, l975, 8u32, 0i32)?;
                                            ops::i32_store(vm, 0, l975, 12u32, 1i32)?;
                                            l976 = l975;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 44i32, host)?;
                                            l977 = s_i32_0;
                                            ops::i32_store8(vm, 0, l977, 0u32, l951)?;
                                            ops::i32_store8(vm, 0, l977, 1u32, l952)?;
                                            ops::i32_store8(vm, 0, l977, 2u32, l953)?;
                                            ops::i32_store8(vm, 0, l977, 3u32, l954)?;
                                            ops::i32_store8(vm, 0, l977, 4u32, l955)?;
                                            ops::i32_store8(vm, 0, l977, 5u32, l956)?;
                                            vm.deduct_1(host)?;
                                            ops::i32_store(vm, 0, l977, 8u32, l960)?;
                                            ops::i32_store(vm, 0, l977, 12u32, l962)?;
                                            ops::i32_store(vm, 0, l977, 16u32, l964)?;
                                            ops::i32_store(vm, 0, l977, 20u32, l966)?;
                                            ops::i32_store(vm, 0, l977, 24u32, l968)?;
                                            ops::i32_store(vm, 0, l977, 28u32, l970)?;
                                            ops::i32_store(vm, 0, l977, 32u32, l972)?;
                                            ops::i32_store(vm, 0, l977, 36u32, l974)?;
                                            ops::i32_store(vm, 0, l977, 40u32, l976)?;
                                            l978 = l977;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                            l979 = s_i32_0;
                                            ops::i32_store8(vm, 0, l979, 0u32, l950)?;
                                            ops::i32_store(vm, 0, l979, 4u32, l978)?;
                                            s_i32_0 = l979;
                                        }
                                    }
                                    l980 = s_i32_0;
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l980, 0u32)?;
                                    'blk_220: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = ops::i32_load(vm, 0, l980, 4u32)?;
                                            l981 = s_i32_0;
                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l933, l981, host)?;
                                        } else {
                                        }
                                    }
                                } else {
                                }
                            }
                            l934 = ops::i64_add(l934, 1i64);
                            continue 'blk_215;
                            break 'blk_215;
                        }
                    }
                    s_i32_0 = ops::i32_load(vm, 0, l933, 4u32)?;
                    'blk_221: {
                        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l883, l932, host)?;
                        } else {
                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l933, host)?;
                            s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 45usize, l932, s_i32_2, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l883, s_i32_1, host)?;
                        }
                    }
                } else {
                }
            }
            l884 = ops::i64_add(l884, 1i64);
            continue 'blk_208;
            break 'blk_208;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l883, host)?;
    l982 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l982, 4u32)?;
    l983 = ops::i64_extend_i32_u(s_i32_0);
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 33usize, l982, host)?;
    l984 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, l983, host)?;
    l985 = s_i32_0;
    l986 = 0i64;
    'blk_222: {
        'blk_223: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l986, l983)) != 0 {
                break 'blk_222;
            }
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 34usize, 0i32, l983, host)?;
            l987 = s_i32_0;
            l988 = l986;
            l989 = 1i32;
            s_i32_1 = ops::i32_load(vm, 0, l987, 4u32)?;
            'blk_224: {
                if ops::i64_lt_u(l988, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    dispatch.call_p_i32_i64_i32_ret_void(vm, c_map, 40usize, l987, l988, l989, host)?;
                    l990 = 1i32;
                    l991 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                    l992 = s_i32_0;
                    ops::i32_store8(vm, 0, l992, 0u32, l990)?;
                    ops::i32_store8(vm, 0, l992, 1u32, l991)?;
                    s_i32_0 = l992;
                } else {
                    l993 = 0i32;
                    l994 = 2i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                    l995 = s_i32_0;
                    ops::i32_store8(vm, 0, l995, 0u32, l993)?;
                    ops::i32_store8(vm, 0, l995, 1u32, l994)?;
                    s_i32_0 = l995;
                }
            }
            l996 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l996, 0u32)?;
            'blk_225: {
                if s_i32_0 != 0 {
                } else {
                    s_i32_0 = ops::i32_load8_u(vm, 0, l996, 1u32)?;
                    l997 = s_i32_0;
                }
            }
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 35usize, 8i64, host)?;
            l998 = s_i32_0;
            dispatch.call_p_i32_i64_ret_void(vm, c_map, 41usize, l998, l986, host)?;
            l999 = 0i64;
            'blk_226: {
                'blk_227: loop {
                    vm.deduct_1(host)?;
                    s_i32_1 = ops::i32_load(vm, 0, l998, 4u32)?;
                    if ops::i32_eqz(ops::i64_lt_u(l999, ops::i64_extend_i32_u(s_i32_1))) != 0 {
                        break 'blk_226;
                    }
                    l1000 = l999;
                    s_i32_1 = ops::i32_load(vm, 0, l998, 4u32)?;
                    'blk_228: {
                        if ops::i64_lt_u(l1000, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                            l1001 = 1i32;
                            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 42usize, l998, l1000, host)?;
                            l1002 = s_i64_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l1003 = s_i32_0;
                            ops::i32_store8(vm, 0, l1003, 0u32, l1001)?;
                            ops::i64_store(vm, 0, l1003, 8u32, l1002)?;
                            s_i32_0 = l1003;
                        } else {
                            l1004 = 0i32;
                            l1005 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l1006 = s_i32_0;
                            ops::i32_store8(vm, 0, l1006, 0u32, l1004)?;
                            ops::i64_store(vm, 0, l1006, 8u32, l1005)?;
                            s_i32_0 = l1006;
                        }
                    }
                    l1007 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l1007, 0u32)?;
                    'blk_229: {
                        if s_i32_0 != 0 {
                            s_i64_0 = ops::i64_load(vm, 0, l1007, 8u32)?;
                            l1008 = s_i64_0;
                            s_i64_0 = l1008;
                        } else {
                            break 'blk_226;
                        }
                    }
                    l1009 = s_i64_0;
                    l999 = ops::i64_add(l999, 1i64);
                    l1010 = l984;
                    l1011 = l1009;
                    s_i32_1 = ops::i32_load(vm, 0, l1010, 4u32)?;
                    'blk_230: {
                        if ops::i64_lt_u(l1011, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                            l1012 = 1i32;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 37usize, l1010, l1011, host)?;
                            l1013 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                            l1014 = s_i32_0;
                            ops::i32_store8(vm, 0, l1014, 0u32, l1012)?;
                            ops::i32_store(vm, 0, l1014, 4u32, l1013)?;
                            s_i32_0 = l1014;
                        } else {
                            l1015 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l1016 = s_i32_0;
                            ops::i32_store(vm, 0, l1016, 0u32, ops::i32_add(l1016, 16i32))?;
                            ops::i32_store(vm, 0, l1016, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l1016, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l1016, 12u32, 1i32)?;
                            l1017 = l1016;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                            l1018 = s_i32_0;
                            ops::i32_store8(vm, 0, l1018, 0u32, l1015)?;
                            ops::i32_store(vm, 0, l1018, 4u32, l1017)?;
                            s_i32_0 = l1018;
                        }
                    }
                    l1019 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l1019, 0u32)?;
                    'blk_231: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l1019, 4u32)?;
                            l1020 = s_i32_0;
                            l1021 = l1020;
                            s_i32_0 = ops::i32_load(vm, 0, l1021, 0u32)?;
                            l1022 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l1021, 4u32)?;
                            l1023 = s_i32_0;
                            l1024 = 0i32;
                            'blk_232: {
                                'blk_233: loop {
                                    vm.deduct_1(host)?;
                                    if ops::i32_ge_u(l1024, l1023) != 0 {
                                        break 'blk_232;
                                    }
                                    s_i64_0 = ops::i64_load(vm, 0, ops::i32_add(l1022, ops::i32_mul(l1024, 8i32)), 0u32)?;
                                    l1025 = s_i64_0;
                                    'blk_234: {
                                        l1026 = l1025;
                                        s_i32_1 = ops::i32_load(vm, 0, l987, 4u32)?;
                                        'blk_235: {
                                            if ops::i64_lt_u(l1026, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                l1027 = 1i32;
                                                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 39usize, l987, l1026, host)?;
                                                l1028 = s_i32_0;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                                l1029 = s_i32_0;
                                                ops::i32_store8(vm, 0, l1029, 0u32, l1027)?;
                                                ops::i32_store8(vm, 0, l1029, 1u32, l1028)?;
                                                s_i32_0 = l1029;
                                            } else {
                                                l1030 = 0i32;
                                                l1031 = 0i32;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                                l1032 = s_i32_0;
                                                ops::i32_store8(vm, 0, l1032, 0u32, l1030)?;
                                                ops::i32_store8(vm, 0, l1032, 1u32, l1031)?;
                                                s_i32_0 = l1032;
                                            }
                                        }
                                        l1033 = s_i32_0;
                                        s_i32_0 = ops::i32_load8_u(vm, 0, l1033, 0u32)?;
                                        'blk_236: {
                                            if s_i32_0 != 0 {
                                                s_i32_0 = ops::i32_load8_u(vm, 0, l1033, 1u32)?;
                                                l1034 = s_i32_0;
                                                s_i32_0 = l1034;
                                            } else {
                                                s_i32_0 = 1i32;
                                            }
                                        }
                                        l1035 = s_i32_0;
                                        'blk_237: {
                                            if ops::i32_eqz(l1035) != 0 {
                                                l1036 = l1025;
                                                l1037 = 1i32;
                                                s_i32_1 = ops::i32_load(vm, 0, l987, 4u32)?;
                                                'blk_238: {
                                                    if ops::i64_lt_u(l1036, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                        dispatch.call_p_i32_i64_i32_ret_void(vm, c_map, 40usize, l987, l1036, l1037, host)?;
                                                        l1038 = 1i32;
                                                        l1039 = 0i32;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                                        l1040 = s_i32_0;
                                                        ops::i32_store8(vm, 0, l1040, 0u32, l1038)?;
                                                        ops::i32_store8(vm, 0, l1040, 1u32, l1039)?;
                                                        s_i32_0 = l1040;
                                                    } else {
                                                        l1041 = 0i32;
                                                        l1042 = 2i32;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                                        l1043 = s_i32_0;
                                                        ops::i32_store8(vm, 0, l1043, 0u32, l1041)?;
                                                        ops::i32_store8(vm, 0, l1043, 1u32, l1042)?;
                                                        s_i32_0 = l1043;
                                                    }
                                                }
                                                l1044 = s_i32_0;
                                                s_i32_0 = ops::i32_load8_u(vm, 0, l1044, 0u32)?;
                                                'blk_239: {
                                                    if s_i32_0 != 0 {
                                                    } else {
                                                        s_i32_0 = ops::i32_load8_u(vm, 0, l1044, 1u32)?;
                                                        l1045 = s_i32_0;
                                                    }
                                                }
                                                dispatch.call_p_i32_i64_ret_void(vm, c_map, 41usize, l998, l1025, host)?;
                                            } else {
                                            }
                                        }
                                    }
                                    l1024 = ops::i32_add(l1024, 1i32);
                                    continue 'blk_233;
                                    break 'blk_233;
                                }
                            }
                        } else {
                        }
                    }
                    continue 'blk_227;
                    break 'blk_227;
                }
            }
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l987, host)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l985, s_i32_1, host)?;
            l986 = ops::i64_add(l986, 1i64);
            continue 'blk_223;
            break 'blk_223;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l985, host)?;
    l1046 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 34usize, 0i32, l983, host)?;
    l1047 = s_i32_0;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, l983, host)?;
    l1048 = s_i32_0;
    l1049 = 0i64;
    'blk_240: {
        'blk_241: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l1049, l983)) != 0 {
                break 'blk_240;
            }
            l1050 = l1049;
            s_i32_1 = ops::i32_load(vm, 0, l1047, 4u32)?;
            'blk_242: {
                if ops::i64_lt_u(l1050, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    l1051 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 39usize, l1047, l1050, host)?;
                    l1052 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                    l1053 = s_i32_0;
                    ops::i32_store8(vm, 0, l1053, 0u32, l1051)?;
                    ops::i32_store8(vm, 0, l1053, 1u32, l1052)?;
                    s_i32_0 = l1053;
                } else {
                    l1054 = 0i32;
                    l1055 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                    l1056 = s_i32_0;
                    ops::i32_store8(vm, 0, l1056, 0u32, l1054)?;
                    ops::i32_store8(vm, 0, l1056, 1u32, l1055)?;
                    s_i32_0 = l1056;
                }
            }
            l1057 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l1057, 0u32)?;
            'blk_243: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load8_u(vm, 0, l1057, 1u32)?;
                    l1058 = s_i32_0;
                    s_i32_0 = l1058;
                } else {
                    s_i32_0 = 1i32;
                }
            }
            l1059 = s_i32_0;
            'blk_244: {
                if ops::i32_eqz(l1059) != 0 {
                    l1060 = l1046;
                    l1061 = l1049;
                    s_i32_1 = ops::i32_load(vm, 0, l1060, 4u32)?;
                    'blk_245: {
                        if ops::i64_lt_u(l1061, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                            l1062 = 1i32;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 37usize, l1060, l1061, host)?;
                            l1063 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                            l1064 = s_i32_0;
                            ops::i32_store8(vm, 0, l1064, 0u32, l1062)?;
                            ops::i32_store(vm, 0, l1064, 4u32, l1063)?;
                            s_i32_0 = l1064;
                        } else {
                            l1065 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l1066 = s_i32_0;
                            ops::i32_store(vm, 0, l1066, 0u32, ops::i32_add(l1066, 16i32))?;
                            ops::i32_store(vm, 0, l1066, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l1066, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l1066, 12u32, 1i32)?;
                            l1067 = l1066;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                            l1068 = s_i32_0;
                            ops::i32_store8(vm, 0, l1068, 0u32, l1065)?;
                            ops::i32_store(vm, 0, l1068, 4u32, l1067)?;
                            s_i32_0 = l1068;
                        }
                    }
                    l1069 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l1069, 0u32)?;
                    'blk_246: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l1069, 4u32)?;
                            l1070 = s_i32_0;
                            s_i32_0 = l1070;
                        } else {
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l1071 = s_i32_0;
                            ops::i32_store(vm, 0, l1071, 0u32, ops::i32_add(l1071, 16i32))?;
                            ops::i32_store(vm, 0, l1071, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l1071, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l1071, 12u32, 1i32)?;
                            s_i32_0 = l1071;
                        }
                    }
                    l1072 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 35usize, 4i64, host)?;
                    l1073 = s_i32_0;
                    l1074 = l1049;
                    'blk_247: {
                        'blk_248: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_eqz(ops::i64_lt_u(l1074, l983)) != 0 {
                                break 'blk_247;
                            }
                            l1075 = l1074;
                            s_i32_1 = ops::i32_load(vm, 0, l1047, 4u32)?;
                            'blk_249: {
                                if ops::i64_lt_u(l1075, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                    l1076 = 1i32;
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 39usize, l1047, l1075, host)?;
                                    l1077 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                    l1078 = s_i32_0;
                                    ops::i32_store8(vm, 0, l1078, 0u32, l1076)?;
                                    ops::i32_store8(vm, 0, l1078, 1u32, l1077)?;
                                    s_i32_0 = l1078;
                                } else {
                                    l1079 = 0i32;
                                    l1080 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                    l1081 = s_i32_0;
                                    ops::i32_store8(vm, 0, l1081, 0u32, l1079)?;
                                    ops::i32_store8(vm, 0, l1081, 1u32, l1080)?;
                                    s_i32_0 = l1081;
                                }
                            }
                            l1082 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l1082, 0u32)?;
                            'blk_250: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l1082, 1u32)?;
                                    l1083 = s_i32_0;
                                    s_i32_0 = l1083;
                                } else {
                                    s_i32_0 = 1i32;
                                }
                            }
                            l1084 = s_i32_0;
                            'blk_251: {
                                if ops::i32_eqz(l1084) != 0 {
                                    l1085 = l1072;
                                    l1086 = l1074;
                                    s_i32_1 = ops::i32_load(vm, 0, l1085, 4u32)?;
                                    'blk_252: {
                                        if ops::i64_lt_u(l1086, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                            l1087 = 1i32;
                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 46usize, l1085, l1086, host)?;
                                            l1088 = s_i32_0;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                            l1089 = s_i32_0;
                                            ops::i32_store8(vm, 0, l1089, 0u32, l1087)?;
                                            ops::i32_store8(vm, 0, l1089, 1u32, l1088)?;
                                            s_i32_0 = l1089;
                                        } else {
                                            l1090 = 0i32;
                                            l1091 = 0i32;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                            l1092 = s_i32_0;
                                            ops::i32_store8(vm, 0, l1092, 0u32, l1090)?;
                                            ops::i32_store8(vm, 0, l1092, 1u32, l1091)?;
                                            s_i32_0 = l1092;
                                        }
                                    }
                                    l1093 = s_i32_0;
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l1093, 0u32)?;
                                    'blk_253: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l1093, 1u32)?;
                                            l1094 = s_i32_0;
                                            s_i32_0 = l1094;
                                        } else {
                                            s_i32_0 = 0i32;
                                        }
                                    }
                                    l1095 = s_i32_0;
                                    l1096 = l1046;
                                    l1097 = l1074;
                                    s_i32_1 = ops::i32_load(vm, 0, l1096, 4u32)?;
                                    'blk_254: {
                                        if ops::i64_lt_u(l1097, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                            l1098 = 1i32;
                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 37usize, l1096, l1097, host)?;
                                            l1099 = s_i32_0;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                            l1100 = s_i32_0;
                                            ops::i32_store8(vm, 0, l1100, 0u32, l1098)?;
                                            ops::i32_store(vm, 0, l1100, 4u32, l1099)?;
                                            s_i32_0 = l1100;
                                        } else {
                                            l1101 = 0i32;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                            l1102 = s_i32_0;
                                            ops::i32_store(vm, 0, l1102, 0u32, ops::i32_add(l1102, 16i32))?;
                                            ops::i32_store(vm, 0, l1102, 4u32, 0i32)?;
                                            ops::i32_store(vm, 0, l1102, 8u32, 0i32)?;
                                            ops::i32_store(vm, 0, l1102, 12u32, 1i32)?;
                                            l1103 = l1102;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                            l1104 = s_i32_0;
                                            ops::i32_store8(vm, 0, l1104, 0u32, l1101)?;
                                            ops::i32_store(vm, 0, l1104, 4u32, l1103)?;
                                            s_i32_0 = l1104;
                                        }
                                    }
                                    l1105 = s_i32_0;
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l1105, 0u32)?;
                                    'blk_255: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = ops::i32_load(vm, 0, l1105, 4u32)?;
                                            l1106 = s_i32_0;
                                            s_i32_0 = l1106;
                                        } else {
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                            l1107 = s_i32_0;
                                            ops::i32_store(vm, 0, l1107, 0u32, ops::i32_add(l1107, 16i32))?;
                                            ops::i32_store(vm, 0, l1107, 4u32, 0i32)?;
                                            ops::i32_store(vm, 0, l1107, 8u32, 0i32)?;
                                            ops::i32_store(vm, 0, l1107, 12u32, 1i32)?;
                                            s_i32_0 = l1107;
                                        }
                                    }
                                    l1108 = s_i32_0;
                                    l1109 = l1108;
                                    l1110 = l1049;
                                    s_i32_1 = ops::i32_load(vm, 0, l1109, 4u32)?;
                                    'blk_256: {
                                        if ops::i64_lt_u(l1110, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                            l1111 = 1i32;
                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 46usize, l1109, l1110, host)?;
                                            l1112 = s_i32_0;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                            l1113 = s_i32_0;
                                            ops::i32_store8(vm, 0, l1113, 0u32, l1111)?;
                                            ops::i32_store8(vm, 0, l1113, 1u32, l1112)?;
                                            s_i32_0 = l1113;
                                        } else {
                                            l1114 = 0i32;
                                            l1115 = 0i32;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                            l1116 = s_i32_0;
                                            ops::i32_store8(vm, 0, l1116, 0u32, l1114)?;
                                            ops::i32_store8(vm, 0, l1116, 1u32, l1115)?;
                                            s_i32_0 = l1116;
                                        }
                                    }
                                    l1117 = s_i32_0;
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l1117, 0u32)?;
                                    'blk_257: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l1117, 1u32)?;
                                            l1118 = s_i32_0;
                                            s_i32_0 = l1118;
                                        } else {
                                            s_i32_0 = 0i32;
                                        }
                                    }
                                    l1119 = s_i32_0;
                                    'blk_258: {
                                        if l1095 != 0 {
                                            s_i32_0 = l1119;
                                        } else {
                                            s_i32_0 = 0i32;
                                        }
                                    }
                                    'blk_259: {
                                        if s_i32_0 != 0 {
                                            l1120 = l1074;
                                            l1121 = 1i32;
                                            s_i32_1 = ops::i32_load(vm, 0, l1047, 4u32)?;
                                            'blk_260: {
                                                if ops::i64_lt_u(l1120, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                    dispatch.call_p_i32_i64_i32_ret_void(vm, c_map, 40usize, l1047, l1120, l1121, host)?;
                                                    l1122 = 1i32;
                                                    l1123 = 0i32;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                                    l1124 = s_i32_0;
                                                    ops::i32_store8(vm, 0, l1124, 0u32, l1122)?;
                                                    ops::i32_store8(vm, 0, l1124, 1u32, l1123)?;
                                                    s_i32_0 = l1124;
                                                } else {
                                                    l1125 = 0i32;
                                                    l1126 = 2i32;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                                    l1127 = s_i32_0;
                                                    ops::i32_store8(vm, 0, l1127, 0u32, l1125)?;
                                                    ops::i32_store8(vm, 0, l1127, 1u32, l1126)?;
                                                    s_i32_0 = l1127;
                                                }
                                            }
                                            l1128 = s_i32_0;
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l1128, 0u32)?;
                                            'blk_261: {
                                                if s_i32_0 != 0 {
                                                } else {
                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l1128, 1u32)?;
                                                    l1129 = s_i32_0;
                                                }
                                            }
                                            dispatch.call_p_i32_i64_ret_void(vm, c_map, 41usize, l1073, l1074, host)?;
                                        } else {
                                        }
                                    }
                                } else {
                                }
                            }
                            l1074 = ops::i64_add(l1074, 1i64);
                            continue 'blk_248;
                            break 'blk_248;
                        }
                    }
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l1073, host)?;
                    l1130 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l1130, 4u32)?;
                    'blk_262: {
                        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 1i64) != 0 {
                            l1131 = l982;
                            l1132 = l1049;
                            s_i32_1 = ops::i32_load(vm, 0, l1131, 4u32)?;
                            'blk_263: {
                                if ops::i64_lt_u(l1132, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                    l1133 = 1i32;
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 37usize, l1131, l1132, host)?;
                                    l1134 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                    l1135 = s_i32_0;
                                    ops::i32_store8(vm, 0, l1135, 0u32, l1133)?;
                                    ops::i32_store(vm, 0, l1135, 4u32, l1134)?;
                                    s_i32_0 = l1135;
                                } else {
                                    l1136 = 0i32;
                                    l1137 = 0i32;
                                    l1138 = 0i32;
                                    l1139 = 0i32;
                                    l1140 = 0i32;
                                    l1141 = 0i32;
                                    l1142 = 0i32;
                                    l1143 = 0i64;
                                    l1144 = 0i64;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l1145 = s_i32_0;
                                    ops::i64_store(vm, 0, l1145, 0u32, l1143)?;
                                    ops::i64_store(vm, 0, l1145, 8u32, l1144)?;
                                    l1146 = l1145;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l1147 = s_i32_0;
                                    ops::i32_store(vm, 0, l1147, 0u32, ops::i32_add(l1147, 16i32))?;
                                    ops::i32_store(vm, 0, l1147, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l1147, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l1147, 12u32, 1i32)?;
                                    l1148 = l1147;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l1149 = s_i32_0;
                                    ops::i32_store(vm, 0, l1149, 0u32, ops::i32_add(l1149, 16i32))?;
                                    ops::i32_store(vm, 0, l1149, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l1149, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l1149, 12u32, 1i32)?;
                                    l1150 = l1149;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l1151 = s_i32_0;
                                    ops::i32_store(vm, 0, l1151, 0u32, ops::i32_add(l1151, 16i32))?;
                                    ops::i32_store(vm, 0, l1151, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l1151, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l1151, 12u32, 1i32)?;
                                    l1152 = l1151;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l1153 = s_i32_0;
                                    ops::i32_store(vm, 0, l1153, 0u32, ops::i32_add(l1153, 16i32))?;
                                    ops::i32_store(vm, 0, l1153, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l1153, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l1153, 12u32, 1i32)?;
                                    l1154 = l1153;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l1155 = s_i32_0;
                                    ops::i32_store(vm, 0, l1155, 0u32, ops::i32_add(l1155, 16i32))?;
                                    ops::i32_store(vm, 0, l1155, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l1155, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l1155, 12u32, 1i32)?;
                                    l1156 = l1155;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    vm.deduct_1(host)?;
                                    l1157 = s_i32_0;
                                    ops::i32_store(vm, 0, l1157, 0u32, ops::i32_add(l1157, 16i32))?;
                                    ops::i32_store(vm, 0, l1157, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l1157, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l1157, 12u32, 1i32)?;
                                    l1158 = l1157;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l1159 = s_i32_0;
                                    ops::i32_store(vm, 0, l1159, 0u32, ops::i32_add(l1159, 16i32))?;
                                    ops::i32_store(vm, 0, l1159, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l1159, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l1159, 12u32, 1i32)?;
                                    l1160 = l1159;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l1161 = s_i32_0;
                                    ops::i32_store(vm, 0, l1161, 0u32, ops::i32_add(l1161, 16i32))?;
                                    ops::i32_store(vm, 0, l1161, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l1161, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l1161, 12u32, 1i32)?;
                                    l1162 = l1161;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 44i32, host)?;
                                    l1163 = s_i32_0;
                                    ops::i32_store8(vm, 0, l1163, 0u32, l1137)?;
                                    ops::i32_store8(vm, 0, l1163, 1u32, l1138)?;
                                    ops::i32_store8(vm, 0, l1163, 2u32, l1139)?;
                                    ops::i32_store8(vm, 0, l1163, 3u32, l1140)?;
                                    ops::i32_store8(vm, 0, l1163, 4u32, l1141)?;
                                    ops::i32_store8(vm, 0, l1163, 5u32, l1142)?;
                                    ops::i32_store(vm, 0, l1163, 8u32, l1146)?;
                                    ops::i32_store(vm, 0, l1163, 12u32, l1148)?;
                                    ops::i32_store(vm, 0, l1163, 16u32, l1150)?;
                                    ops::i32_store(vm, 0, l1163, 20u32, l1152)?;
                                    ops::i32_store(vm, 0, l1163, 24u32, l1154)?;
                                    ops::i32_store(vm, 0, l1163, 28u32, l1156)?;
                                    ops::i32_store(vm, 0, l1163, 32u32, l1158)?;
                                    ops::i32_store(vm, 0, l1163, 36u32, l1160)?;
                                    ops::i32_store(vm, 0, l1163, 40u32, l1162)?;
                                    l1164 = l1163;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                    l1165 = s_i32_0;
                                    ops::i32_store8(vm, 0, l1165, 0u32, l1136)?;
                                    ops::i32_store(vm, 0, l1165, 4u32, l1164)?;
                                    s_i32_0 = l1165;
                                }
                            }
                            l1166 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l1166, 0u32)?;
                            'blk_264: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l1166, 4u32)?;
                                    l1167 = s_i32_0;
                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l1048, l1167, host)?;
                                } else {
                                }
                            }
                        } else {
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                            l1169 = s_i32_0;
                            ops::i32_store(vm, 0, l1169, 0u32, ops::i32_add(l1169, 16i32))?;
                            ops::i32_store(vm, 0, l1169, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l1169, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l1169, 12u32, 1i32)?;
                            l1168 = l1169;
                            l1170 = -1i64;
                            l1171 = -1i64;
                            l1172 = l1130;
                            s_i32_0 = ops::i32_load(vm, 0, l1172, 0u32)?;
                            l1173 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l1172, 4u32)?;
                            l1174 = s_i32_0;
                            l1175 = 0i32;
                            'blk_265: {
                                'blk_266: loop {
                                    vm.deduct_1(host)?;
                                    if ops::i32_ge_u(l1175, l1174) != 0 {
                                        break 'blk_265;
                                    }
                                    s_i64_0 = ops::i64_load(vm, 0, ops::i32_add(l1173, ops::i32_mul(l1175, 8i32)), 0u32)?;
                                    l1176 = s_i64_0;
                                    'blk_267: {
                                        l1177 = l982;
                                        l1178 = l1176;
                                        s_i32_1 = ops::i32_load(vm, 0, l1177, 4u32)?;
                                        'blk_268: {
                                            if ops::i64_lt_u(l1178, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                l1179 = 1i32;
                                                s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 37usize, l1177, l1178, host)?;
                                                l1180 = s_i32_0;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                                l1181 = s_i32_0;
                                                ops::i32_store8(vm, 0, l1181, 0u32, l1179)?;
                                                ops::i32_store(vm, 0, l1181, 4u32, l1180)?;
                                                s_i32_0 = l1181;
                                            } else {
                                                l1182 = 0i32;
                                                l1183 = 0i32;
                                                l1184 = 0i32;
                                                l1185 = 0i32;
                                                l1186 = 0i32;
                                                l1187 = 0i32;
                                                l1188 = 0i32;
                                                l1189 = 0i64;
                                                l1190 = 0i64;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                l1191 = s_i32_0;
                                                ops::i64_store(vm, 0, l1191, 0u32, l1189)?;
                                                ops::i64_store(vm, 0, l1191, 8u32, l1190)?;
                                                l1192 = l1191;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                l1193 = s_i32_0;
                                                ops::i32_store(vm, 0, l1193, 0u32, ops::i32_add(l1193, 16i32))?;
                                                ops::i32_store(vm, 0, l1193, 4u32, 0i32)?;
                                                ops::i32_store(vm, 0, l1193, 8u32, 0i32)?;
                                                ops::i32_store(vm, 0, l1193, 12u32, 1i32)?;
                                                l1194 = l1193;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                l1195 = s_i32_0;
                                                ops::i32_store(vm, 0, l1195, 0u32, ops::i32_add(l1195, 16i32))?;
                                                ops::i32_store(vm, 0, l1195, 4u32, 0i32)?;
                                                ops::i32_store(vm, 0, l1195, 8u32, 0i32)?;
                                                ops::i32_store(vm, 0, l1195, 12u32, 1i32)?;
                                                l1196 = l1195;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                l1197 = s_i32_0;
                                                ops::i32_store(vm, 0, l1197, 0u32, ops::i32_add(l1197, 16i32))?;
                                                ops::i32_store(vm, 0, l1197, 4u32, 0i32)?;
                                                ops::i32_store(vm, 0, l1197, 8u32, 0i32)?;
                                                ops::i32_store(vm, 0, l1197, 12u32, 1i32)?;
                                                l1198 = l1197;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                l1199 = s_i32_0;
                                                ops::i32_store(vm, 0, l1199, 0u32, ops::i32_add(l1199, 16i32))?;
                                                ops::i32_store(vm, 0, l1199, 4u32, 0i32)?;
                                                ops::i32_store(vm, 0, l1199, 8u32, 0i32)?;
                                                ops::i32_store(vm, 0, l1199, 12u32, 1i32)?;
                                                l1200 = l1199;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                l1201 = s_i32_0;
                                                ops::i32_store(vm, 0, l1201, 0u32, ops::i32_add(l1201, 16i32))?;
                                                ops::i32_store(vm, 0, l1201, 4u32, 0i32)?;
                                                ops::i32_store(vm, 0, l1201, 8u32, 0i32)?;
                                                ops::i32_store(vm, 0, l1201, 12u32, 1i32)?;
                                                l1202 = l1201;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                l1203 = s_i32_0;
                                                ops::i32_store(vm, 0, l1203, 0u32, ops::i32_add(l1203, 16i32))?;
                                                ops::i32_store(vm, 0, l1203, 4u32, 0i32)?;
                                                ops::i32_store(vm, 0, l1203, 8u32, 0i32)?;
                                                ops::i32_store(vm, 0, l1203, 12u32, 1i32)?;
                                                l1204 = l1203;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                l1205 = s_i32_0;
                                                ops::i32_store(vm, 0, l1205, 0u32, ops::i32_add(l1205, 16i32))?;
                                                ops::i32_store(vm, 0, l1205, 4u32, 0i32)?;
                                                ops::i32_store(vm, 0, l1205, 8u32, 0i32)?;
                                                ops::i32_store(vm, 0, l1205, 12u32, 1i32)?;
                                                l1206 = l1205;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                l1207 = s_i32_0;
                                                ops::i32_store(vm, 0, l1207, 0u32, ops::i32_add(l1207, 16i32))?;
                                                ops::i32_store(vm, 0, l1207, 4u32, 0i32)?;
                                                ops::i32_store(vm, 0, l1207, 8u32, 0i32)?;
                                                ops::i32_store(vm, 0, l1207, 12u32, 1i32)?;
                                                l1208 = l1207;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 44i32, host)?;
                                                l1209 = s_i32_0;
                                                ops::i32_store8(vm, 0, l1209, 0u32, l1183)?;
                                                ops::i32_store8(vm, 0, l1209, 1u32, l1184)?;
                                                ops::i32_store8(vm, 0, l1209, 2u32, l1185)?;
                                                ops::i32_store8(vm, 0, l1209, 3u32, l1186)?;
                                                ops::i32_store8(vm, 0, l1209, 4u32, l1187)?;
                                                ops::i32_store8(vm, 0, l1209, 5u32, l1188)?;
                                                ops::i32_store(vm, 0, l1209, 8u32, l1192)?;
                                                ops::i32_store(vm, 0, l1209, 12u32, l1194)?;
                                                ops::i32_store(vm, 0, l1209, 16u32, l1196)?;
                                                ops::i32_store(vm, 0, l1209, 20u32, l1198)?;
                                                ops::i32_store(vm, 0, l1209, 24u32, l1200)?;
                                                ops::i32_store(vm, 0, l1209, 28u32, l1202)?;
                                                ops::i32_store(vm, 0, l1209, 32u32, l1204)?;
                                                ops::i32_store(vm, 0, l1209, 36u32, l1206)?;
                                                ops::i32_store(vm, 0, l1209, 40u32, l1208)?;
                                                l1210 = l1209;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                                l1211 = s_i32_0;
                                                vm.deduct_1(host)?;
                                                ops::i32_store8(vm, 0, l1211, 0u32, l1182)?;
                                                ops::i32_store(vm, 0, l1211, 4u32, l1210)?;
                                                s_i32_0 = l1211;
                                            }
                                        }
                                        l1212 = s_i32_0;
                                        s_i32_0 = ops::i32_load8_u(vm, 0, l1212, 0u32)?;
                                        'blk_269: {
                                            if s_i32_0 != 0 {
                                                s_i32_0 = ops::i32_load(vm, 0, l1212, 4u32)?;
                                                l1213 = s_i32_0;
                                                s_i32_0 = ops::i32_load8_u(vm, 0, l1213, 4u32)?;
                                                'blk_270: {
                                                    if s_i32_0 != 0 {
                                                        s_i32_1 = ops::i32_load(vm, 0, l1213, 12u32)?;
                                                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 13usize, l1168, s_i32_1, host)?;
                                                        l1168 = s_i32_0;
                                                        'blk_271: {
                                                            if ops::i64_eq(l1170, -1i64) != 0 {
                                                                l1170 = l1176;
                                                            } else {
                                                            }
                                                        }
                                                    } else {
                                                    }
                                                }
                                                s_i32_0 = ops::i32_load8_u(vm, 0, l1213, 5u32)?;
                                                'blk_272: {
                                                    if s_i32_0 != 0 {
                                                        s_i32_0 = ops::i64_eq(l1171, -1i64);
                                                    } else {
                                                        s_i32_0 = 0i32;
                                                    }
                                                }
                                                'blk_273: {
                                                    if s_i32_0 != 0 {
                                                        l1171 = l1176;
                                                    } else {
                                                    }
                                                }
                                            } else {
                                            }
                                        }
                                    }
                                    l1175 = ops::i32_add(l1175, 1i32);
                                    continue 'blk_266;
                                    break 'blk_266;
                                }
                            }
                            s_i32_0 = ops::i32_load(vm, 0, l1168, 4u32)?;
                            'blk_274: {
                                if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 1i64) != 0 {
                                    l1214 = l1130;
                                    s_i32_0 = ops::i32_load(vm, 0, l1214, 0u32)?;
                                    l1215 = s_i32_0;
                                    s_i32_0 = ops::i32_load(vm, 0, l1214, 4u32)?;
                                    l1216 = s_i32_0;
                                    l1217 = 0i32;
                                    'blk_275: {
                                        'blk_276: loop {
                                            vm.deduct_1(host)?;
                                            if ops::i32_ge_u(l1217, l1216) != 0 {
                                                break 'blk_275;
                                            }
                                            s_i64_0 = ops::i64_load(vm, 0, ops::i32_add(l1215, ops::i32_mul(l1217, 8i32)), 0u32)?;
                                            l1218 = s_i64_0;
                                            'blk_277: {
                                                l1219 = l982;
                                                l1220 = l1218;
                                                s_i32_1 = ops::i32_load(vm, 0, l1219, 4u32)?;
                                                'blk_278: {
                                                    if ops::i64_lt_u(l1220, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                        l1221 = 1i32;
                                                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 37usize, l1219, l1220, host)?;
                                                        l1222 = s_i32_0;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                                        l1223 = s_i32_0;
                                                        ops::i32_store8(vm, 0, l1223, 0u32, l1221)?;
                                                        ops::i32_store(vm, 0, l1223, 4u32, l1222)?;
                                                        s_i32_0 = l1223;
                                                    } else {
                                                        l1224 = 0i32;
                                                        l1225 = 0i32;
                                                        l1226 = 0i32;
                                                        l1227 = 0i32;
                                                        l1228 = 0i32;
                                                        l1229 = 0i32;
                                                        l1230 = 0i32;
                                                        l1231 = 0i64;
                                                        l1232 = 0i64;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                        l1233 = s_i32_0;
                                                        ops::i64_store(vm, 0, l1233, 0u32, l1231)?;
                                                        ops::i64_store(vm, 0, l1233, 8u32, l1232)?;
                                                        l1234 = l1233;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                        l1235 = s_i32_0;
                                                        ops::i32_store(vm, 0, l1235, 0u32, ops::i32_add(l1235, 16i32))?;
                                                        ops::i32_store(vm, 0, l1235, 4u32, 0i32)?;
                                                        ops::i32_store(vm, 0, l1235, 8u32, 0i32)?;
                                                        ops::i32_store(vm, 0, l1235, 12u32, 1i32)?;
                                                        l1236 = l1235;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                        l1237 = s_i32_0;
                                                        ops::i32_store(vm, 0, l1237, 0u32, ops::i32_add(l1237, 16i32))?;
                                                        ops::i32_store(vm, 0, l1237, 4u32, 0i32)?;
                                                        ops::i32_store(vm, 0, l1237, 8u32, 0i32)?;
                                                        ops::i32_store(vm, 0, l1237, 12u32, 1i32)?;
                                                        l1238 = l1237;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                        l1239 = s_i32_0;
                                                        ops::i32_store(vm, 0, l1239, 0u32, ops::i32_add(l1239, 16i32))?;
                                                        ops::i32_store(vm, 0, l1239, 4u32, 0i32)?;
                                                        ops::i32_store(vm, 0, l1239, 8u32, 0i32)?;
                                                        ops::i32_store(vm, 0, l1239, 12u32, 1i32)?;
                                                        l1240 = l1239;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                        l1241 = s_i32_0;
                                                        ops::i32_store(vm, 0, l1241, 0u32, ops::i32_add(l1241, 16i32))?;
                                                        ops::i32_store(vm, 0, l1241, 4u32, 0i32)?;
                                                        ops::i32_store(vm, 0, l1241, 8u32, 0i32)?;
                                                        ops::i32_store(vm, 0, l1241, 12u32, 1i32)?;
                                                        l1242 = l1241;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                        l1243 = s_i32_0;
                                                        ops::i32_store(vm, 0, l1243, 0u32, ops::i32_add(l1243, 16i32))?;
                                                        ops::i32_store(vm, 0, l1243, 4u32, 0i32)?;
                                                        ops::i32_store(vm, 0, l1243, 8u32, 0i32)?;
                                                        ops::i32_store(vm, 0, l1243, 12u32, 1i32)?;
                                                        l1244 = l1243;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                        l1245 = s_i32_0;
                                                        ops::i32_store(vm, 0, l1245, 0u32, ops::i32_add(l1245, 16i32))?;
                                                        ops::i32_store(vm, 0, l1245, 4u32, 0i32)?;
                                                        ops::i32_store(vm, 0, l1245, 8u32, 0i32)?;
                                                        ops::i32_store(vm, 0, l1245, 12u32, 1i32)?;
                                                        l1246 = l1245;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                        l1247 = s_i32_0;
                                                        ops::i32_store(vm, 0, l1247, 0u32, ops::i32_add(l1247, 16i32))?;
                                                        ops::i32_store(vm, 0, l1247, 4u32, 0i32)?;
                                                        ops::i32_store(vm, 0, l1247, 8u32, 0i32)?;
                                                        ops::i32_store(vm, 0, l1247, 12u32, 1i32)?;
                                                        l1248 = l1247;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                        l1249 = s_i32_0;
                                                        ops::i32_store(vm, 0, l1249, 0u32, ops::i32_add(l1249, 16i32))?;
                                                        ops::i32_store(vm, 0, l1249, 4u32, 0i32)?;
                                                        ops::i32_store(vm, 0, l1249, 8u32, 0i32)?;
                                                        ops::i32_store(vm, 0, l1249, 12u32, 1i32)?;
                                                        l1250 = l1249;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 44i32, host)?;
                                                        l1251 = s_i32_0;
                                                        ops::i32_store8(vm, 0, l1251, 0u32, l1225)?;
                                                        ops::i32_store8(vm, 0, l1251, 1u32, l1226)?;
                                                        ops::i32_store8(vm, 0, l1251, 2u32, l1227)?;
                                                        ops::i32_store8(vm, 0, l1251, 3u32, l1228)?;
                                                        ops::i32_store8(vm, 0, l1251, 4u32, l1229)?;
                                                        ops::i32_store8(vm, 0, l1251, 5u32, l1230)?;
                                                        ops::i32_store(vm, 0, l1251, 8u32, l1234)?;
                                                        ops::i32_store(vm, 0, l1251, 12u32, l1236)?;
                                                        ops::i32_store(vm, 0, l1251, 16u32, l1238)?;
                                                        ops::i32_store(vm, 0, l1251, 20u32, l1240)?;
                                                        ops::i32_store(vm, 0, l1251, 24u32, l1242)?;
                                                        ops::i32_store(vm, 0, l1251, 28u32, l1244)?;
                                                        ops::i32_store(vm, 0, l1251, 32u32, l1246)?;
                                                        ops::i32_store(vm, 0, l1251, 36u32, l1248)?;
                                                        ops::i32_store(vm, 0, l1251, 40u32, l1250)?;
                                                        l1252 = l1251;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                                        l1253 = s_i32_0;
                                                        vm.deduct_1(host)?;
                                                        ops::i32_store8(vm, 0, l1253, 0u32, l1224)?;
                                                        ops::i32_store(vm, 0, l1253, 4u32, l1252)?;
                                                        s_i32_0 = l1253;
                                                    }
                                                }
                                                l1254 = s_i32_0;
                                                s_i32_0 = ops::i32_load8_u(vm, 0, l1254, 0u32)?;
                                                'blk_279: {
                                                    if s_i32_0 != 0 {
                                                        s_i32_0 = ops::i32_load(vm, 0, l1254, 4u32)?;
                                                        l1255 = s_i32_0;
                                                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l1048, l1255, host)?;
                                                    } else {
                                                    }
                                                }
                                            }
                                            l1217 = ops::i32_add(l1217, 1i32);
                                            continue 'blk_276;
                                            break 'blk_276;
                                        }
                                    }
                                } else {
                                    'blk_280: {
                                        if ops::i64_eq(l1170, -1i64) != 0 {
                                            'blk_281: {
                                                if ops::i64_ne(l1171, -1i64) != 0 {
                                                    s_i64_0 = l1171;
                                                } else {
                                                    s_i64_0 = l1049;
                                                }
                                            }
                                            l1170 = s_i64_0;
                                        } else {
                                        }
                                    }
                                    l1256 = l982;
                                    l1257 = l1170;
                                    s_i32_1 = ops::i32_load(vm, 0, l1256, 4u32)?;
                                    'blk_282: {
                                        if ops::i64_lt_u(l1257, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                            l1258 = 1i32;
                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 37usize, l1256, l1257, host)?;
                                            l1259 = s_i32_0;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                            l1260 = s_i32_0;
                                            ops::i32_store8(vm, 0, l1260, 0u32, l1258)?;
                                            ops::i32_store(vm, 0, l1260, 4u32, l1259)?;
                                            s_i32_0 = l1260;
                                        } else {
                                            l1261 = 0i32;
                                            l1262 = 0i32;
                                            l1263 = 0i32;
                                            l1264 = 0i32;
                                            l1265 = 0i32;
                                            l1266 = 0i32;
                                            l1267 = 0i32;
                                            l1268 = 0i64;
                                            l1269 = 0i64;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                            l1270 = s_i32_0;
                                            ops::i64_store(vm, 0, l1270, 0u32, l1268)?;
                                            ops::i64_store(vm, 0, l1270, 8u32, l1269)?;
                                            l1271 = l1270;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                            l1272 = s_i32_0;
                                            ops::i32_store(vm, 0, l1272, 0u32, ops::i32_add(l1272, 16i32))?;
                                            ops::i32_store(vm, 0, l1272, 4u32, 0i32)?;
                                            ops::i32_store(vm, 0, l1272, 8u32, 0i32)?;
                                            ops::i32_store(vm, 0, l1272, 12u32, 1i32)?;
                                            l1273 = l1272;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                            l1274 = s_i32_0;
                                            ops::i32_store(vm, 0, l1274, 0u32, ops::i32_add(l1274, 16i32))?;
                                            ops::i32_store(vm, 0, l1274, 4u32, 0i32)?;
                                            ops::i32_store(vm, 0, l1274, 8u32, 0i32)?;
                                            ops::i32_store(vm, 0, l1274, 12u32, 1i32)?;
                                            l1275 = l1274;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                            l1276 = s_i32_0;
                                            ops::i32_store(vm, 0, l1276, 0u32, ops::i32_add(l1276, 16i32))?;
                                            vm.deduct_1(host)?;
                                            ops::i32_store(vm, 0, l1276, 4u32, 0i32)?;
                                            ops::i32_store(vm, 0, l1276, 8u32, 0i32)?;
                                            ops::i32_store(vm, 0, l1276, 12u32, 1i32)?;
                                            l1277 = l1276;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                            l1278 = s_i32_0;
                                            ops::i32_store(vm, 0, l1278, 0u32, ops::i32_add(l1278, 16i32))?;
                                            ops::i32_store(vm, 0, l1278, 4u32, 0i32)?;
                                            ops::i32_store(vm, 0, l1278, 8u32, 0i32)?;
                                            ops::i32_store(vm, 0, l1278, 12u32, 1i32)?;
                                            l1279 = l1278;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                            l1280 = s_i32_0;
                                            ops::i32_store(vm, 0, l1280, 0u32, ops::i32_add(l1280, 16i32))?;
                                            ops::i32_store(vm, 0, l1280, 4u32, 0i32)?;
                                            ops::i32_store(vm, 0, l1280, 8u32, 0i32)?;
                                            ops::i32_store(vm, 0, l1280, 12u32, 1i32)?;
                                            l1281 = l1280;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                            l1282 = s_i32_0;
                                            ops::i32_store(vm, 0, l1282, 0u32, ops::i32_add(l1282, 16i32))?;
                                            ops::i32_store(vm, 0, l1282, 4u32, 0i32)?;
                                            ops::i32_store(vm, 0, l1282, 8u32, 0i32)?;
                                            ops::i32_store(vm, 0, l1282, 12u32, 1i32)?;
                                            l1283 = l1282;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                            l1284 = s_i32_0;
                                            ops::i32_store(vm, 0, l1284, 0u32, ops::i32_add(l1284, 16i32))?;
                                            ops::i32_store(vm, 0, l1284, 4u32, 0i32)?;
                                            ops::i32_store(vm, 0, l1284, 8u32, 0i32)?;
                                            ops::i32_store(vm, 0, l1284, 12u32, 1i32)?;
                                            l1285 = l1284;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                            l1286 = s_i32_0;
                                            ops::i32_store(vm, 0, l1286, 0u32, ops::i32_add(l1286, 16i32))?;
                                            ops::i32_store(vm, 0, l1286, 4u32, 0i32)?;
                                            ops::i32_store(vm, 0, l1286, 8u32, 0i32)?;
                                            ops::i32_store(vm, 0, l1286, 12u32, 1i32)?;
                                            l1287 = l1286;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 44i32, host)?;
                                            l1288 = s_i32_0;
                                            ops::i32_store8(vm, 0, l1288, 0u32, l1262)?;
                                            ops::i32_store8(vm, 0, l1288, 1u32, l1263)?;
                                            ops::i32_store8(vm, 0, l1288, 2u32, l1264)?;
                                            ops::i32_store8(vm, 0, l1288, 3u32, l1265)?;
                                            ops::i32_store8(vm, 0, l1288, 4u32, l1266)?;
                                            ops::i32_store8(vm, 0, l1288, 5u32, l1267)?;
                                            ops::i32_store(vm, 0, l1288, 8u32, l1271)?;
                                            ops::i32_store(vm, 0, l1288, 12u32, l1273)?;
                                            ops::i32_store(vm, 0, l1288, 16u32, l1275)?;
                                            ops::i32_store(vm, 0, l1288, 20u32, l1277)?;
                                            ops::i32_store(vm, 0, l1288, 24u32, l1279)?;
                                            ops::i32_store(vm, 0, l1288, 28u32, l1281)?;
                                            ops::i32_store(vm, 0, l1288, 32u32, l1283)?;
                                            ops::i32_store(vm, 0, l1288, 36u32, l1285)?;
                                            ops::i32_store(vm, 0, l1288, 40u32, l1287)?;
                                            l1289 = l1288;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                            l1290 = s_i32_0;
                                            ops::i32_store8(vm, 0, l1290, 0u32, l1261)?;
                                            ops::i32_store(vm, 0, l1290, 4u32, l1289)?;
                                            s_i32_0 = l1290;
                                        }
                                    }
                                    l1291 = s_i32_0;
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l1291, 0u32)?;
                                    'blk_283: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = ops::i32_load(vm, 0, l1291, 4u32)?;
                                            l1292 = s_i32_0;
                                            s_i32_0 = ops::i32_load(vm, 0, l1130, 4u32)?;
                                            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, ops::i64_extend_i32_u(s_i32_0), host)?;
                                            l1293 = s_i32_0;
                                            l1294 = l1130;
                                            s_i32_0 = ops::i32_load(vm, 0, l1294, 0u32)?;
                                            l1295 = s_i32_0;
                                            s_i32_0 = ops::i32_load(vm, 0, l1294, 4u32)?;
                                            l1296 = s_i32_0;
                                            l1297 = 0i32;
                                            'blk_284: {
                                                'blk_285: loop {
                                                    vm.deduct_1(host)?;
                                                    if ops::i32_ge_u(l1297, l1296) != 0 {
                                                        break 'blk_284;
                                                    }
                                                    s_i64_0 = ops::i64_load(vm, 0, ops::i32_add(l1295, ops::i32_mul(l1297, 8i32)), 0u32)?;
                                                    l1298 = s_i64_0;
                                                    'blk_286: {
                                                        'blk_287: {
                                                            if ops::i64_ne(l1298, l1170) != 0 {
                                                                l1299 = l982;
                                                                l1300 = l1298;
                                                                s_i32_1 = ops::i32_load(vm, 0, l1299, 4u32)?;
                                                                'blk_288: {
                                                                    if ops::i64_lt_u(l1300, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                                        l1301 = 1i32;
                                                                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 37usize, l1299, l1300, host)?;
                                                                        l1302 = s_i32_0;
                                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                                                        l1303 = s_i32_0;
                                                                        ops::i32_store8(vm, 0, l1303, 0u32, l1301)?;
                                                                        ops::i32_store(vm, 0, l1303, 4u32, l1302)?;
                                                                        s_i32_0 = l1303;
                                                                    } else {
                                                                        l1304 = 0i32;
                                                                        l1305 = 0i32;
                                                                        l1306 = 0i32;
                                                                        l1307 = 0i32;
                                                                        l1308 = 0i32;
                                                                        l1309 = 0i32;
                                                                        l1310 = 0i32;
                                                                        l1311 = 0i64;
                                                                        l1312 = 0i64;
                                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                                        l1313 = s_i32_0;
                                                                        ops::i64_store(vm, 0, l1313, 0u32, l1311)?;
                                                                        ops::i64_store(vm, 0, l1313, 8u32, l1312)?;
                                                                        l1314 = l1313;
                                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                                        l1315 = s_i32_0;
                                                                        ops::i32_store(vm, 0, l1315, 0u32, ops::i32_add(l1315, 16i32))?;
                                                                        ops::i32_store(vm, 0, l1315, 4u32, 0i32)?;
                                                                        ops::i32_store(vm, 0, l1315, 8u32, 0i32)?;
                                                                        ops::i32_store(vm, 0, l1315, 12u32, 1i32)?;
                                                                        l1316 = l1315;
                                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                                        l1317 = s_i32_0;
                                                                        ops::i32_store(vm, 0, l1317, 0u32, ops::i32_add(l1317, 16i32))?;
                                                                        ops::i32_store(vm, 0, l1317, 4u32, 0i32)?;
                                                                        ops::i32_store(vm, 0, l1317, 8u32, 0i32)?;
                                                                        ops::i32_store(vm, 0, l1317, 12u32, 1i32)?;
                                                                        l1318 = l1317;
                                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                                        l1319 = s_i32_0;
                                                                        ops::i32_store(vm, 0, l1319, 0u32, ops::i32_add(l1319, 16i32))?;
                                                                        ops::i32_store(vm, 0, l1319, 4u32, 0i32)?;
                                                                        ops::i32_store(vm, 0, l1319, 8u32, 0i32)?;
                                                                        ops::i32_store(vm, 0, l1319, 12u32, 1i32)?;
                                                                        l1320 = l1319;
                                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                                        l1321 = s_i32_0;
                                                                        ops::i32_store(vm, 0, l1321, 0u32, ops::i32_add(l1321, 16i32))?;
                                                                        ops::i32_store(vm, 0, l1321, 4u32, 0i32)?;
                                                                        ops::i32_store(vm, 0, l1321, 8u32, 0i32)?;
                                                                        ops::i32_store(vm, 0, l1321, 12u32, 1i32)?;
                                                                        l1322 = l1321;
                                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                                        l1323 = s_i32_0;
                                                                        ops::i32_store(vm, 0, l1323, 0u32, ops::i32_add(l1323, 16i32))?;
                                                                        ops::i32_store(vm, 0, l1323, 4u32, 0i32)?;
                                                                        ops::i32_store(vm, 0, l1323, 8u32, 0i32)?;
                                                                        ops::i32_store(vm, 0, l1323, 12u32, 1i32)?;
                                                                        l1324 = l1323;
                                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                                        l1325 = s_i32_0;
                                                                        ops::i32_store(vm, 0, l1325, 0u32, ops::i32_add(l1325, 16i32))?;
                                                                        ops::i32_store(vm, 0, l1325, 4u32, 0i32)?;
                                                                        ops::i32_store(vm, 0, l1325, 8u32, 0i32)?;
                                                                        ops::i32_store(vm, 0, l1325, 12u32, 1i32)?;
                                                                        l1326 = l1325;
                                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                                        l1327 = s_i32_0;
                                                                        ops::i32_store(vm, 0, l1327, 0u32, ops::i32_add(l1327, 16i32))?;
                                                                        ops::i32_store(vm, 0, l1327, 4u32, 0i32)?;
                                                                        ops::i32_store(vm, 0, l1327, 8u32, 0i32)?;
                                                                        ops::i32_store(vm, 0, l1327, 12u32, 1i32)?;
                                                                        l1328 = l1327;
                                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                                        l1329 = s_i32_0;
                                                                        ops::i32_store(vm, 0, l1329, 0u32, ops::i32_add(l1329, 16i32))?;
                                                                        ops::i32_store(vm, 0, l1329, 4u32, 0i32)?;
                                                                        ops::i32_store(vm, 0, l1329, 8u32, 0i32)?;
                                                                        ops::i32_store(vm, 0, l1329, 12u32, 1i32)?;
                                                                        l1330 = l1329;
                                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 44i32, host)?;
                                                                        l1331 = s_i32_0;
                                                                        ops::i32_store8(vm, 0, l1331, 0u32, l1305)?;
                                                                        ops::i32_store8(vm, 0, l1331, 1u32, l1306)?;
                                                                        ops::i32_store8(vm, 0, l1331, 2u32, l1307)?;
                                                                        ops::i32_store8(vm, 0, l1331, 3u32, l1308)?;
                                                                        ops::i32_store8(vm, 0, l1331, 4u32, l1309)?;
                                                                        ops::i32_store8(vm, 0, l1331, 5u32, l1310)?;
                                                                        ops::i32_store(vm, 0, l1331, 8u32, l1314)?;
                                                                        ops::i32_store(vm, 0, l1331, 12u32, l1316)?;
                                                                        ops::i32_store(vm, 0, l1331, 16u32, l1318)?;
                                                                        ops::i32_store(vm, 0, l1331, 20u32, l1320)?;
                                                                        ops::i32_store(vm, 0, l1331, 24u32, l1322)?;
                                                                        ops::i32_store(vm, 0, l1331, 28u32, l1324)?;
                                                                        ops::i32_store(vm, 0, l1331, 32u32, l1326)?;
                                                                        ops::i32_store(vm, 0, l1331, 36u32, l1328)?;
                                                                        ops::i32_store(vm, 0, l1331, 40u32, l1330)?;
                                                                        vm.deduct_1(host)?;
                                                                        l1332 = l1331;
                                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                                                        l1333 = s_i32_0;
                                                                        ops::i32_store8(vm, 0, l1333, 0u32, l1304)?;
                                                                        ops::i32_store(vm, 0, l1333, 4u32, l1332)?;
                                                                        s_i32_0 = l1333;
                                                                    }
                                                                }
                                                                l1334 = s_i32_0;
                                                                s_i32_0 = ops::i32_load8_u(vm, 0, l1334, 0u32)?;
                                                                'blk_289: {
                                                                    if s_i32_0 != 0 {
                                                                        s_i32_0 = ops::i32_load(vm, 0, l1334, 4u32)?;
                                                                        l1335 = s_i32_0;
                                                                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l1293, l1335, host)?;
                                                                    } else {
                                                                    }
                                                                }
                                                            } else {
                                                            }
                                                        }
                                                    }
                                                    l1297 = ops::i32_add(l1297, 1i32);
                                                    continue 'blk_285;
                                                    break 'blk_285;
                                                }
                                            }
                                            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l1293, host)?;
                                            s_i32_1 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 45usize, l1292, s_i32_2, host)?;
                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l1048, s_i32_1, host)?;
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
            l1049 = ops::i64_add(l1049, 1i64);
            continue 'blk_241;
            break 'blk_241;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l1048, host)?;
    l1336 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l1338 = s_i32_0;
    ops::i32_store(vm, 0, l1338, 0u32, ops::i32_add(l1338, 16i32))?;
    ops::i32_store(vm, 0, l1338, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l1338, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l1338, 12u32, 1i32)?;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l1338, 64i64, host)?;
    l1337 = s_i32_0;
    l1339 = l9;
    s_i32_0 = ops::i32_load(vm, 0, l1339, 0u32)?;
    l1340 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l1339, 4u32)?;
    l1341 = s_i32_0;
    l1342 = 0i32;
    'blk_290: {
        'blk_291: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l1342, l1341) != 0 {
                break 'blk_290;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l1340, ops::i32_mul(l1342, 4i32)), 0u32)?;
            l1343 = s_i32_0;
            'blk_292: {
                s_i32_0 = ops::i32_load(vm, 0, l1343, 28u32)?;
                l1344 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l1344, 4u32)?;
                'blk_293: {
                    if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 8i64) != 0 {
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                        l1346 = s_i32_0;
                        ops::i32_store(vm, 0, l1346, 0u32, ops::i32_add(l1346, 16i32))?;
                        ops::i32_store(vm, 0, l1346, 4u32, 0i32)?;
                        ops::i32_store(vm, 0, l1346, 8u32, 0i32)?;
                        ops::i32_store(vm, 0, l1346, 12u32, 1i32)?;
                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l1346, 64i64, host)?;
                        l1345 = s_i32_0;
                        l1347 = l1344;
                        s_i32_0 = ops::i32_load(vm, 0, l1347, 0u32)?;
                        l1348 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l1347, 4u32)?;
                        l1349 = s_i32_0;
                        l1350 = 0i32;
                        'blk_294: {
                            'blk_295: loop {
                                vm.deduct_1(host)?;
                                if ops::i32_ge_u(l1350, l1349) != 0 {
                                    break 'blk_294;
                                }
                                s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l1348, ops::i32_mul(l1350, 4i32)), 0u32)?;
                                l1351 = s_i32_0;
                                'blk_296: {
                                    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 5usize, l1351, host)?;
                                    l1352 = s_i64_0;
                                    l1353 = l1352;
                                    s_i32_1 = ops::i32_load(vm, 0, l1345, 4u32)?;
                                    'blk_297: {
                                        if ops::i64_lt_u(l1353, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                            l1354 = 1i32;
                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l1345, l1353, host)?;
                                            l1355 = s_i32_0;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                            l1356 = s_i32_0;
                                            ops::i32_store8(vm, 0, l1356, 0u32, l1354)?;
                                            ops::i32_store(vm, 0, l1356, 4u32, l1355)?;
                                            s_i32_0 = l1356;
                                        } else {
                                            l1357 = 0i32;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                            l1358 = s_i32_0;
                                            ops::i32_store(vm, 0, l1358, 0u32, ops::i32_add(l1358, 16i32))?;
                                            ops::i32_store(vm, 0, l1358, 4u32, 0i32)?;
                                            ops::i32_store(vm, 0, l1358, 8u32, 0i32)?;
                                            ops::i32_store(vm, 0, l1358, 12u32, 1i32)?;
                                            l1359 = l1358;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                            l1360 = s_i32_0;
                                            ops::i32_store8(vm, 0, l1360, 0u32, l1357)?;
                                            ops::i32_store(vm, 0, l1360, 4u32, l1359)?;
                                            s_i32_0 = l1360;
                                        }
                                    }
                                    l1361 = s_i32_0;
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l1361, 0u32)?;
                                    'blk_298: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = ops::i32_load(vm, 0, l1361, 4u32)?;
                                            l1362 = s_i32_0;
                                            s_i32_0 = l1362;
                                        } else {
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                            l1363 = s_i32_0;
                                            ops::i32_store(vm, 0, l1363, 0u32, ops::i32_add(l1363, 16i32))?;
                                            ops::i32_store(vm, 0, l1363, 4u32, 0i32)?;
                                            ops::i32_store(vm, 0, l1363, 8u32, 0i32)?;
                                            ops::i32_store(vm, 0, l1363, 12u32, 1i32)?;
                                            s_i32_0 = l1363;
                                        }
                                    }
                                    l1364 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l1364, l1351, host)?;
                                    'blk_299: {
                                        if ops::i32_eqz(s_i32_0) != 0 {
                                            s_i32_0 = ops::i32_load(vm, 0, l1364, 4u32)?;
                                            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, ops::i64_add(ops::i64_extend_i32_u(s_i32_0), 1i64), host)?;
                                            l1365 = s_i32_0;
                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l1365, l1364, host)?;
                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l1365, l1351, host)?;
                                            l1366 = l1352;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l1365, host)?;
                                            l1367 = s_i32_0;
                                            s_i32_1 = ops::i32_load(vm, 0, l1345, 4u32)?;
                                            'blk_300: {
                                                if ops::i64_lt_u(l1366, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                    dispatch.call_p_i32_i64_i32_ret_void(vm, c_map, 11usize, l1345, l1366, l1367, host)?;
                                                    l1368 = 1i32;
                                                    l1369 = 0i32;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                                    l1370 = s_i32_0;
                                                    ops::i32_store8(vm, 0, l1370, 0u32, l1368)?;
                                                    ops::i32_store8(vm, 0, l1370, 1u32, l1369)?;
                                                    s_i32_0 = l1370;
                                                } else {
                                                    l1371 = 0i32;
                                                    l1372 = 2i32;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                                    l1373 = s_i32_0;
                                                    ops::i32_store8(vm, 0, l1373, 0u32, l1371)?;
                                                    ops::i32_store8(vm, 0, l1373, 1u32, l1372)?;
                                                    s_i32_0 = l1373;
                                                }
                                            }
                                            l1374 = s_i32_0;
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l1374, 0u32)?;
                                            'blk_301: {
                                                if s_i32_0 != 0 {
                                                } else {
                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l1374, 1u32)?;
                                                    l1375 = s_i32_0;
                                                }
                                            }
                                        } else {
                                        }
                                    }
                                }
                                l1350 = ops::i32_add(l1350, 1i32);
                                continue 'blk_295;
                                break 'blk_295;
                            }
                        }
                        s_i32_0 = ops::i32_load(vm, 0, l1343, 32u32)?;
                        l1376 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l1376, 0u32)?;
                        l1377 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l1376, 4u32)?;
                        l1378 = s_i32_0;
                        l1379 = 0i32;
                        'blk_302: {
                            'blk_303: loop {
                                vm.deduct_1(host)?;
                                if ops::i32_ge_u(l1379, l1378) != 0 {
                                    break 'blk_302;
                                }
                                s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l1377, ops::i32_mul(l1379, 4i32)), 0u32)?;
                                l1380 = s_i32_0;
                                'blk_304: {
                                    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 5usize, l1380, host)?;
                                    l1381 = s_i64_0;
                                    s_i32_1 = ops::i32_load(vm, 0, l1345, 4u32)?;
                                    'blk_305: {
                                        if ops::i64_lt_u(l1381, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                            l1382 = 1i32;
                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l1345, l1381, host)?;
                                            l1383 = s_i32_0;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                            l1384 = s_i32_0;
                                            ops::i32_store8(vm, 0, l1384, 0u32, l1382)?;
                                            ops::i32_store(vm, 0, l1384, 4u32, l1383)?;
                                            s_i32_0 = l1384;
                                        } else {
                                            l1385 = 0i32;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                            l1386 = s_i32_0;
                                            ops::i32_store(vm, 0, l1386, 0u32, ops::i32_add(l1386, 16i32))?;
                                            ops::i32_store(vm, 0, l1386, 4u32, 0i32)?;
                                            ops::i32_store(vm, 0, l1386, 8u32, 0i32)?;
                                            ops::i32_store(vm, 0, l1386, 12u32, 1i32)?;
                                            l1387 = l1386;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                            l1388 = s_i32_0;
                                            ops::i32_store8(vm, 0, l1388, 0u32, l1385)?;
                                            ops::i32_store(vm, 0, l1388, 4u32, l1387)?;
                                            s_i32_0 = l1388;
                                        }
                                    }
                                    l1389 = s_i32_0;
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l1389, 0u32)?;
                                    'blk_306: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = ops::i32_load(vm, 0, l1389, 4u32)?;
                                            l1390 = s_i32_0;
                                            s_i32_0 = l1390;
                                        } else {
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                            l1391 = s_i32_0;
                                            ops::i32_store(vm, 0, l1391, 0u32, ops::i32_add(l1391, 16i32))?;
                                            ops::i32_store(vm, 0, l1391, 4u32, 0i32)?;
                                            ops::i32_store(vm, 0, l1391, 8u32, 0i32)?;
                                            ops::i32_store(vm, 0, l1391, 12u32, 1i32)?;
                                            s_i32_0 = l1391;
                                        }
                                    }
                                    l1392 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l1392, l1380, host)?;
                                    'blk_307: {
                                        if ops::i32_eqz(s_i32_0) != 0 {
                                            s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 5usize, l1380, host)?;
                                            l1393 = s_i64_0;
                                            l1394 = l1393;
                                            s_i32_1 = ops::i32_load(vm, 0, l1337, 4u32)?;
                                            'blk_308: {
                                                if ops::i64_lt_u(l1394, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                    l1395 = 1i32;
                                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l1337, l1394, host)?;
                                                    l1396 = s_i32_0;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                                    l1397 = s_i32_0;
                                                    ops::i32_store8(vm, 0, l1397, 0u32, l1395)?;
                                                    ops::i32_store(vm, 0, l1397, 4u32, l1396)?;
                                                    s_i32_0 = l1397;
                                                } else {
                                                    l1398 = 0i32;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                    l1399 = s_i32_0;
                                                    ops::i32_store(vm, 0, l1399, 0u32, ops::i32_add(l1399, 16i32))?;
                                                    ops::i32_store(vm, 0, l1399, 4u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l1399, 8u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l1399, 12u32, 1i32)?;
                                                    l1400 = l1399;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                                    l1401 = s_i32_0;
                                                    ops::i32_store8(vm, 0, l1401, 0u32, l1398)?;
                                                    ops::i32_store(vm, 0, l1401, 4u32, l1400)?;
                                                    s_i32_0 = l1401;
                                                }
                                            }
                                            l1402 = s_i32_0;
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l1402, 0u32)?;
                                            'blk_309: {
                                                if s_i32_0 != 0 {
                                                    s_i32_0 = ops::i32_load(vm, 0, l1402, 4u32)?;
                                                    l1403 = s_i32_0;
                                                    s_i32_0 = l1403;
                                                } else {
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                    l1404 = s_i32_0;
                                                    ops::i32_store(vm, 0, l1404, 0u32, ops::i32_add(l1404, 16i32))?;
                                                    ops::i32_store(vm, 0, l1404, 4u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l1404, 8u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l1404, 12u32, 1i32)?;
                                                    s_i32_0 = l1404;
                                                }
                                            }
                                            l1405 = s_i32_0;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l1405, l1380, host)?;
                                            'blk_310: {
                                                if ops::i32_eqz(s_i32_0) != 0 {
                                                    s_i32_0 = ops::i32_load(vm, 0, l1405, 4u32)?;
                                                    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, ops::i64_add(ops::i64_extend_i32_u(s_i32_0), 1i64), host)?;
                                                    l1406 = s_i32_0;
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l1406, l1405, host)?;
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l1406, l1380, host)?;
                                                    l1407 = l1393;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l1406, host)?;
                                                    l1408 = s_i32_0;
                                                    s_i32_1 = ops::i32_load(vm, 0, l1337, 4u32)?;
                                                    'blk_311: {
                                                        if ops::i64_lt_u(l1407, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                            dispatch.call_p_i32_i64_i32_ret_void(vm, c_map, 11usize, l1337, l1407, l1408, host)?;
                                                            l1409 = 1i32;
                                                            l1410 = 0i32;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                                            l1411 = s_i32_0;
                                                            ops::i32_store8(vm, 0, l1411, 0u32, l1409)?;
                                                            ops::i32_store8(vm, 0, l1411, 1u32, l1410)?;
                                                            s_i32_0 = l1411;
                                                        } else {
                                                            l1412 = 0i32;
                                                            l1413 = 2i32;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                                            l1414 = s_i32_0;
                                                            ops::i32_store8(vm, 0, l1414, 0u32, l1412)?;
                                                            ops::i32_store8(vm, 0, l1414, 1u32, l1413)?;
                                                            s_i32_0 = l1414;
                                                        }
                                                    }
                                                    l1415 = s_i32_0;
                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l1415, 0u32)?;
                                                    'blk_312: {
                                                        if s_i32_0 != 0 {
                                                        } else {
                                                            s_i32_0 = ops::i32_load8_u(vm, 0, l1415, 1u32)?;
                                                            l1416 = s_i32_0;
                                                        }
                                                    }
                                                } else {
                                                }
                                            }
                                        } else {
                                        }
                                    }
                                }
                                l1379 = ops::i32_add(l1379, 1i32);
                                continue 'blk_303;
                                break 'blk_303;
                            }
                        }
                    } else {
                        s_i32_0 = ops::i32_load(vm, 0, l1343, 32u32)?;
                        l1417 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l1417, 0u32)?;
                        l1418 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l1417, 4u32)?;
                        l1419 = s_i32_0;
                        l1420 = 0i32;
                        'blk_313: {
                            'blk_314: loop {
                                vm.deduct_1(host)?;
                                if ops::i32_ge_u(l1420, l1419) != 0 {
                                    break 'blk_313;
                                }
                                s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l1418, ops::i32_mul(l1420, 4i32)), 0u32)?;
                                l1421 = s_i32_0;
                                'blk_315: {
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l1344, l1421, host)?;
                                    'blk_316: {
                                        if ops::i32_eqz(s_i32_0) != 0 {
                                            s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 5usize, l1421, host)?;
                                            l1422 = s_i64_0;
                                            l1423 = l1422;
                                            s_i32_1 = ops::i32_load(vm, 0, l1337, 4u32)?;
                                            'blk_317: {
                                                if ops::i64_lt_u(l1423, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                    l1424 = 1i32;
                                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l1337, l1423, host)?;
                                                    l1425 = s_i32_0;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                                    l1426 = s_i32_0;
                                                    ops::i32_store8(vm, 0, l1426, 0u32, l1424)?;
                                                    ops::i32_store(vm, 0, l1426, 4u32, l1425)?;
                                                    s_i32_0 = l1426;
                                                } else {
                                                    l1427 = 0i32;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                    l1428 = s_i32_0;
                                                    ops::i32_store(vm, 0, l1428, 0u32, ops::i32_add(l1428, 16i32))?;
                                                    ops::i32_store(vm, 0, l1428, 4u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l1428, 8u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l1428, 12u32, 1i32)?;
                                                    l1429 = l1428;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                                    l1430 = s_i32_0;
                                                    ops::i32_store8(vm, 0, l1430, 0u32, l1427)?;
                                                    ops::i32_store(vm, 0, l1430, 4u32, l1429)?;
                                                    s_i32_0 = l1430;
                                                }
                                            }
                                            l1431 = s_i32_0;
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l1431, 0u32)?;
                                            'blk_318: {
                                                if s_i32_0 != 0 {
                                                    s_i32_0 = ops::i32_load(vm, 0, l1431, 4u32)?;
                                                    l1432 = s_i32_0;
                                                    s_i32_0 = l1432;
                                                } else {
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                    l1433 = s_i32_0;
                                                    ops::i32_store(vm, 0, l1433, 0u32, ops::i32_add(l1433, 16i32))?;
                                                    ops::i32_store(vm, 0, l1433, 4u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l1433, 8u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l1433, 12u32, 1i32)?;
                                                    s_i32_0 = l1433;
                                                }
                                            }
                                            l1434 = s_i32_0;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l1434, l1421, host)?;
                                            'blk_319: {
                                                if ops::i32_eqz(s_i32_0) != 0 {
                                                    s_i32_0 = ops::i32_load(vm, 0, l1434, 4u32)?;
                                                    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, ops::i64_add(ops::i64_extend_i32_u(s_i32_0), 1i64), host)?;
                                                    l1435 = s_i32_0;
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l1435, l1434, host)?;
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l1435, l1421, host)?;
                                                    l1436 = l1422;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l1435, host)?;
                                                    l1437 = s_i32_0;
                                                    s_i32_1 = ops::i32_load(vm, 0, l1337, 4u32)?;
                                                    'blk_320: {
                                                        if ops::i64_lt_u(l1436, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                            dispatch.call_p_i32_i64_i32_ret_void(vm, c_map, 11usize, l1337, l1436, l1437, host)?;
                                                            l1438 = 1i32;
                                                            l1439 = 0i32;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                                            l1440 = s_i32_0;
                                                            ops::i32_store8(vm, 0, l1440, 0u32, l1438)?;
                                                            ops::i32_store8(vm, 0, l1440, 1u32, l1439)?;
                                                            s_i32_0 = l1440;
                                                        } else {
                                                            l1441 = 0i32;
                                                            l1442 = 2i32;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                                            l1443 = s_i32_0;
                                                            ops::i32_store8(vm, 0, l1443, 0u32, l1441)?;
                                                            ops::i32_store8(vm, 0, l1443, 1u32, l1442)?;
                                                            s_i32_0 = l1443;
                                                        }
                                                    }
                                                    l1444 = s_i32_0;
                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l1444, 0u32)?;
                                                    'blk_321: {
                                                        if s_i32_0 != 0 {
                                                        } else {
                                                            s_i32_0 = ops::i32_load8_u(vm, 0, l1444, 1u32)?;
                                                            l1445 = s_i32_0;
                                                        }
                                                    }
                                                } else {
                                                }
                                            }
                                        } else {
                                        }
                                    }
                                }
                                l1420 = ops::i32_add(l1420, 1i32);
                                continue 'blk_314;
                                break 'blk_314;
                            }
                        }
                    }
                }
            }
            l1342 = ops::i32_add(l1342, 1i32);
            continue 'blk_291;
            break 'blk_291;
        }
    }
    l1446 = l1336;
    s_i32_0 = ops::i32_load(vm, 0, l1446, 0u32)?;
    l1447 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l1446, 4u32)?;
    l1448 = s_i32_0;
    l1449 = 0i32;
    'blk_322: {
        'blk_323: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l1449, l1448) != 0 {
                break 'blk_322;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l1447, ops::i32_mul(l1449, 4i32)), 0u32)?;
            l1450 = s_i32_0;
            'blk_324: {
                s_i32_0 = ops::i32_load(vm, 0, l1450, 28u32)?;
                l1451 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l1451, 4u32)?;
                'blk_325: {
                    if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 8i64) != 0 {
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                        l1453 = s_i32_0;
                        ops::i32_store(vm, 0, l1453, 0u32, ops::i32_add(l1453, 16i32))?;
                        ops::i32_store(vm, 0, l1453, 4u32, 0i32)?;
                        ops::i32_store(vm, 0, l1453, 8u32, 0i32)?;
                        ops::i32_store(vm, 0, l1453, 12u32, 1i32)?;
                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 4usize, l1453, 64i64, host)?;
                        l1452 = s_i32_0;
                        l1454 = l1451;
                        s_i32_0 = ops::i32_load(vm, 0, l1454, 0u32)?;
                        l1455 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l1454, 4u32)?;
                        l1456 = s_i32_0;
                        l1457 = 0i32;
                        'blk_326: {
                            'blk_327: loop {
                                vm.deduct_1(host)?;
                                if ops::i32_ge_u(l1457, l1456) != 0 {
                                    break 'blk_326;
                                }
                                s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l1455, ops::i32_mul(l1457, 4i32)), 0u32)?;
                                l1458 = s_i32_0;
                                'blk_328: {
                                    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 5usize, l1458, host)?;
                                    l1459 = s_i64_0;
                                    l1460 = l1459;
                                    s_i32_1 = ops::i32_load(vm, 0, l1452, 4u32)?;
                                    'blk_329: {
                                        if ops::i64_lt_u(l1460, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                            l1461 = 1i32;
                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l1452, l1460, host)?;
                                            l1462 = s_i32_0;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                            l1463 = s_i32_0;
                                            ops::i32_store8(vm, 0, l1463, 0u32, l1461)?;
                                            ops::i32_store(vm, 0, l1463, 4u32, l1462)?;
                                            s_i32_0 = l1463;
                                        } else {
                                            l1464 = 0i32;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                            l1465 = s_i32_0;
                                            ops::i32_store(vm, 0, l1465, 0u32, ops::i32_add(l1465, 16i32))?;
                                            ops::i32_store(vm, 0, l1465, 4u32, 0i32)?;
                                            ops::i32_store(vm, 0, l1465, 8u32, 0i32)?;
                                            ops::i32_store(vm, 0, l1465, 12u32, 1i32)?;
                                            l1466 = l1465;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                            l1467 = s_i32_0;
                                            ops::i32_store8(vm, 0, l1467, 0u32, l1464)?;
                                            ops::i32_store(vm, 0, l1467, 4u32, l1466)?;
                                            s_i32_0 = l1467;
                                        }
                                    }
                                    l1468 = s_i32_0;
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l1468, 0u32)?;
                                    'blk_330: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = ops::i32_load(vm, 0, l1468, 4u32)?;
                                            l1469 = s_i32_0;
                                            s_i32_0 = l1469;
                                        } else {
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                            l1470 = s_i32_0;
                                            ops::i32_store(vm, 0, l1470, 0u32, ops::i32_add(l1470, 16i32))?;
                                            ops::i32_store(vm, 0, l1470, 4u32, 0i32)?;
                                            ops::i32_store(vm, 0, l1470, 8u32, 0i32)?;
                                            ops::i32_store(vm, 0, l1470, 12u32, 1i32)?;
                                            s_i32_0 = l1470;
                                        }
                                    }
                                    l1471 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l1471, l1458, host)?;
                                    'blk_331: {
                                        if ops::i32_eqz(s_i32_0) != 0 {
                                            s_i32_0 = ops::i32_load(vm, 0, l1471, 4u32)?;
                                            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, ops::i64_add(ops::i64_extend_i32_u(s_i32_0), 1i64), host)?;
                                            l1472 = s_i32_0;
                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l1472, l1471, host)?;
                                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l1472, l1458, host)?;
                                            l1473 = l1459;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l1472, host)?;
                                            l1474 = s_i32_0;
                                            s_i32_1 = ops::i32_load(vm, 0, l1452, 4u32)?;
                                            'blk_332: {
                                                if ops::i64_lt_u(l1473, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                    dispatch.call_p_i32_i64_i32_ret_void(vm, c_map, 11usize, l1452, l1473, l1474, host)?;
                                                    l1475 = 1i32;
                                                    l1476 = 0i32;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                                    l1477 = s_i32_0;
                                                    ops::i32_store8(vm, 0, l1477, 0u32, l1475)?;
                                                    ops::i32_store8(vm, 0, l1477, 1u32, l1476)?;
                                                    s_i32_0 = l1477;
                                                } else {
                                                    l1478 = 0i32;
                                                    l1479 = 2i32;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                                    l1480 = s_i32_0;
                                                    ops::i32_store8(vm, 0, l1480, 0u32, l1478)?;
                                                    ops::i32_store8(vm, 0, l1480, 1u32, l1479)?;
                                                    s_i32_0 = l1480;
                                                }
                                            }
                                            l1481 = s_i32_0;
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l1481, 0u32)?;
                                            'blk_333: {
                                                if s_i32_0 != 0 {
                                                } else {
                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l1481, 1u32)?;
                                                    l1482 = s_i32_0;
                                                }
                                            }
                                        } else {
                                        }
                                    }
                                }
                                l1457 = ops::i32_add(l1457, 1i32);
                                continue 'blk_327;
                                break 'blk_327;
                            }
                        }
                        s_i32_0 = ops::i32_load(vm, 0, l1450, 32u32)?;
                        l1483 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l1483, 0u32)?;
                        l1484 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l1483, 4u32)?;
                        l1485 = s_i32_0;
                        l1486 = 0i32;
                        'blk_334: {
                            'blk_335: loop {
                                vm.deduct_1(host)?;
                                if ops::i32_ge_u(l1486, l1485) != 0 {
                                    break 'blk_334;
                                }
                                s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l1484, ops::i32_mul(l1486, 4i32)), 0u32)?;
                                l1487 = s_i32_0;
                                'blk_336: {
                                    s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 5usize, l1487, host)?;
                                    l1488 = s_i64_0;
                                    s_i32_1 = ops::i32_load(vm, 0, l1452, 4u32)?;
                                    'blk_337: {
                                        if ops::i64_lt_u(l1488, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                            l1489 = 1i32;
                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l1452, l1488, host)?;
                                            l1490 = s_i32_0;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                            l1491 = s_i32_0;
                                            ops::i32_store8(vm, 0, l1491, 0u32, l1489)?;
                                            ops::i32_store(vm, 0, l1491, 4u32, l1490)?;
                                            s_i32_0 = l1491;
                                        } else {
                                            l1492 = 0i32;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                            l1493 = s_i32_0;
                                            ops::i32_store(vm, 0, l1493, 0u32, ops::i32_add(l1493, 16i32))?;
                                            ops::i32_store(vm, 0, l1493, 4u32, 0i32)?;
                                            ops::i32_store(vm, 0, l1493, 8u32, 0i32)?;
                                            ops::i32_store(vm, 0, l1493, 12u32, 1i32)?;
                                            l1494 = l1493;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                            l1495 = s_i32_0;
                                            ops::i32_store8(vm, 0, l1495, 0u32, l1492)?;
                                            ops::i32_store(vm, 0, l1495, 4u32, l1494)?;
                                            s_i32_0 = l1495;
                                        }
                                    }
                                    l1496 = s_i32_0;
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l1496, 0u32)?;
                                    'blk_338: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = ops::i32_load(vm, 0, l1496, 4u32)?;
                                            l1497 = s_i32_0;
                                            s_i32_0 = l1497;
                                        } else {
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                            l1498 = s_i32_0;
                                            ops::i32_store(vm, 0, l1498, 0u32, ops::i32_add(l1498, 16i32))?;
                                            ops::i32_store(vm, 0, l1498, 4u32, 0i32)?;
                                            ops::i32_store(vm, 0, l1498, 8u32, 0i32)?;
                                            ops::i32_store(vm, 0, l1498, 12u32, 1i32)?;
                                            s_i32_0 = l1498;
                                        }
                                    }
                                    l1499 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l1499, l1487, host)?;
                                    'blk_339: {
                                        if ops::i32_eqz(s_i32_0) != 0 {
                                            s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 5usize, l1487, host)?;
                                            l1500 = s_i64_0;
                                            l1501 = l1500;
                                            s_i32_1 = ops::i32_load(vm, 0, l1337, 4u32)?;
                                            'blk_340: {
                                                if ops::i64_lt_u(l1501, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                    l1502 = 1i32;
                                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l1337, l1501, host)?;
                                                    l1503 = s_i32_0;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                                    l1504 = s_i32_0;
                                                    ops::i32_store8(vm, 0, l1504, 0u32, l1502)?;
                                                    ops::i32_store(vm, 0, l1504, 4u32, l1503)?;
                                                    s_i32_0 = l1504;
                                                } else {
                                                    l1505 = 0i32;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                    l1506 = s_i32_0;
                                                    ops::i32_store(vm, 0, l1506, 0u32, ops::i32_add(l1506, 16i32))?;
                                                    ops::i32_store(vm, 0, l1506, 4u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l1506, 8u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l1506, 12u32, 1i32)?;
                                                    l1507 = l1506;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                                    l1508 = s_i32_0;
                                                    ops::i32_store8(vm, 0, l1508, 0u32, l1505)?;
                                                    ops::i32_store(vm, 0, l1508, 4u32, l1507)?;
                                                    s_i32_0 = l1508;
                                                }
                                            }
                                            l1509 = s_i32_0;
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l1509, 0u32)?;
                                            'blk_341: {
                                                if s_i32_0 != 0 {
                                                    s_i32_0 = ops::i32_load(vm, 0, l1509, 4u32)?;
                                                    l1510 = s_i32_0;
                                                    s_i32_0 = l1510;
                                                } else {
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                    l1511 = s_i32_0;
                                                    ops::i32_store(vm, 0, l1511, 0u32, ops::i32_add(l1511, 16i32))?;
                                                    ops::i32_store(vm, 0, l1511, 4u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l1511, 8u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l1511, 12u32, 1i32)?;
                                                    s_i32_0 = l1511;
                                                }
                                            }
                                            l1512 = s_i32_0;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l1512, l1487, host)?;
                                            'blk_342: {
                                                if ops::i32_eqz(s_i32_0) != 0 {
                                                    s_i32_0 = ops::i32_load(vm, 0, l1512, 4u32)?;
                                                    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, ops::i64_add(ops::i64_extend_i32_u(s_i32_0), 1i64), host)?;
                                                    l1513 = s_i32_0;
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l1513, l1512, host)?;
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l1513, l1487, host)?;
                                                    l1514 = l1500;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l1513, host)?;
                                                    l1515 = s_i32_0;
                                                    s_i32_1 = ops::i32_load(vm, 0, l1337, 4u32)?;
                                                    'blk_343: {
                                                        if ops::i64_lt_u(l1514, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                            dispatch.call_p_i32_i64_i32_ret_void(vm, c_map, 11usize, l1337, l1514, l1515, host)?;
                                                            l1516 = 1i32;
                                                            l1517 = 0i32;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                                            l1518 = s_i32_0;
                                                            ops::i32_store8(vm, 0, l1518, 0u32, l1516)?;
                                                            ops::i32_store8(vm, 0, l1518, 1u32, l1517)?;
                                                            s_i32_0 = l1518;
                                                        } else {
                                                            l1519 = 0i32;
                                                            l1520 = 2i32;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                                            l1521 = s_i32_0;
                                                            ops::i32_store8(vm, 0, l1521, 0u32, l1519)?;
                                                            ops::i32_store8(vm, 0, l1521, 1u32, l1520)?;
                                                            s_i32_0 = l1521;
                                                        }
                                                    }
                                                    l1522 = s_i32_0;
                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l1522, 0u32)?;
                                                    'blk_344: {
                                                        if s_i32_0 != 0 {
                                                        } else {
                                                            s_i32_0 = ops::i32_load8_u(vm, 0, l1522, 1u32)?;
                                                            l1523 = s_i32_0;
                                                        }
                                                    }
                                                } else {
                                                }
                                            }
                                        } else {
                                        }
                                    }
                                }
                                l1486 = ops::i32_add(l1486, 1i32);
                                continue 'blk_335;
                                break 'blk_335;
                            }
                        }
                    } else {
                        s_i32_0 = ops::i32_load(vm, 0, l1450, 32u32)?;
                        l1524 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l1524, 0u32)?;
                        l1525 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l1524, 4u32)?;
                        l1526 = s_i32_0;
                        l1527 = 0i32;
                        'blk_345: {
                            'blk_346: loop {
                                vm.deduct_1(host)?;
                                if ops::i32_ge_u(l1527, l1526) != 0 {
                                    break 'blk_345;
                                }
                                s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l1525, ops::i32_mul(l1527, 4i32)), 0u32)?;
                                l1528 = s_i32_0;
                                'blk_347: {
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l1451, l1528, host)?;
                                    'blk_348: {
                                        if ops::i32_eqz(s_i32_0) != 0 {
                                            s_i64_0 = dispatch.call_p_i32_ret_i64(vm, c_map, 5usize, l1528, host)?;
                                            l1529 = s_i64_0;
                                            l1530 = l1529;
                                            s_i32_1 = ops::i32_load(vm, 0, l1337, 4u32)?;
                                            'blk_349: {
                                                if ops::i64_lt_u(l1530, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                    l1531 = 1i32;
                                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 6usize, l1337, l1530, host)?;
                                                    l1532 = s_i32_0;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                                    l1533 = s_i32_0;
                                                    ops::i32_store8(vm, 0, l1533, 0u32, l1531)?;
                                                    ops::i32_store(vm, 0, l1533, 4u32, l1532)?;
                                                    s_i32_0 = l1533;
                                                } else {
                                                    l1534 = 0i32;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                    l1535 = s_i32_0;
                                                    ops::i32_store(vm, 0, l1535, 0u32, ops::i32_add(l1535, 16i32))?;
                                                    ops::i32_store(vm, 0, l1535, 4u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l1535, 8u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l1535, 12u32, 1i32)?;
                                                    l1536 = l1535;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                                    l1537 = s_i32_0;
                                                    ops::i32_store8(vm, 0, l1537, 0u32, l1534)?;
                                                    ops::i32_store(vm, 0, l1537, 4u32, l1536)?;
                                                    s_i32_0 = l1537;
                                                }
                                            }
                                            l1538 = s_i32_0;
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l1538, 0u32)?;
                                            'blk_350: {
                                                if s_i32_0 != 0 {
                                                    s_i32_0 = ops::i32_load(vm, 0, l1538, 4u32)?;
                                                    l1539 = s_i32_0;
                                                    s_i32_0 = l1539;
                                                } else {
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                                    l1540 = s_i32_0;
                                                    ops::i32_store(vm, 0, l1540, 0u32, ops::i32_add(l1540, 16i32))?;
                                                    ops::i32_store(vm, 0, l1540, 4u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l1540, 8u32, 0i32)?;
                                                    ops::i32_store(vm, 0, l1540, 12u32, 1i32)?;
                                                    s_i32_0 = l1540;
                                                }
                                            }
                                            l1541 = s_i32_0;
                                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l1541, l1528, host)?;
                                            'blk_351: {
                                                if ops::i32_eqz(s_i32_0) != 0 {
                                                    s_i32_0 = ops::i32_load(vm, 0, l1541, 4u32)?;
                                                    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, ops::i64_add(ops::i64_extend_i32_u(s_i32_0), 1i64), host)?;
                                                    l1542 = s_i32_0;
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l1542, l1541, host)?;
                                                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l1542, l1528, host)?;
                                                    l1543 = l1529;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l1542, host)?;
                                                    l1544 = s_i32_0;
                                                    s_i32_1 = ops::i32_load(vm, 0, l1337, 4u32)?;
                                                    'blk_352: {
                                                        if ops::i64_lt_u(l1543, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                            dispatch.call_p_i32_i64_i32_ret_void(vm, c_map, 11usize, l1337, l1543, l1544, host)?;
                                                            l1545 = 1i32;
                                                            l1546 = 0i32;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                                            l1547 = s_i32_0;
                                                            ops::i32_store8(vm, 0, l1547, 0u32, l1545)?;
                                                            ops::i32_store8(vm, 0, l1547, 1u32, l1546)?;
                                                            s_i32_0 = l1547;
                                                        } else {
                                                            l1548 = 0i32;
                                                            l1549 = 2i32;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                                            l1550 = s_i32_0;
                                                            ops::i32_store8(vm, 0, l1550, 0u32, l1548)?;
                                                            ops::i32_store8(vm, 0, l1550, 1u32, l1549)?;
                                                            s_i32_0 = l1550;
                                                        }
                                                    }
                                                    l1551 = s_i32_0;
                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l1551, 0u32)?;
                                                    'blk_353: {
                                                        if s_i32_0 != 0 {
                                                        } else {
                                                            s_i32_0 = ops::i32_load8_u(vm, 0, l1551, 1u32)?;
                                                            l1552 = s_i32_0;
                                                        }
                                                    }
                                                } else {
                                                }
                                            }
                                        } else {
                                        }
                                    }
                                }
                                l1527 = ops::i32_add(l1527, 1i32);
                                continue 'blk_346;
                                break 'blk_346;
                            }
                        }
                    }
                }
            }
            l1449 = ops::i32_add(l1449, 1i32);
            continue 'blk_323;
            break 'blk_323;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l1337, host)?;
    l1553 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l1336, 4u32)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, ops::i64_extend_i32_u(s_i32_0), host)?;
    l1554 = s_i32_0;
    l1555 = l1336;
    s_i32_0 = ops::i32_load(vm, 0, l1555, 0u32)?;
    l1556 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l1555, 4u32)?;
    l1557 = s_i32_0;
    l1558 = 0i32;
    'blk_354: {
        'blk_355: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l1558, l1557) != 0 {
                break 'blk_354;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l1556, ops::i32_mul(l1558, 4i32)), 0u32)?;
            l1559 = s_i32_0;
            'blk_356: {
                s_i32_0 = ops::i32_load(vm, 0, l1559, 24u32)?;
                s_i32_1 = ops::i32_load(vm, 0, l1559, 12u32)?;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 47usize, s_i32_0, s_i32_1, host)?;
                l1560 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l1559, 36u32)?;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 48usize, s_i32_0, l1553, host)?;
                l1561 = s_i32_0;
                s_i32_0 = ops::i32_load8_u(vm, 0, l1559, 0u32)?;
                s_i32_2 = ops::i32_load(vm, 0, l1559, 16u32)?;
                s_i32_0 = dispatch.call_p_i32_i32_i32_i32_i32_ret_i32(vm, c_map, 49usize, s_i32_0, 1i32, s_i32_2, l1560, l1561, host)?;
                l1562 = s_i32_0;
                l1563 = l1559;
                l1564 = l1560;
                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 44i32, host)?;
                l1565 = s_i32_1;
                vm.memory_copy(0, 0, l1565, l1563, 44i32, host)?;
                ops::i32_store(vm, 0, l1565, 24u32, l1564)?;
                l1566 = l1565;
                l1567 = l1562;
                s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 44i32, host)?;
                l1568 = s_i32_1;
                vm.memory_copy(0, 0, l1568, l1566, 44i32, host)?;
                ops::i32_store(vm, 0, l1568, 40u32, l1567)?;
                dispatch.call_p_i32_i32_ret_void(vm, c_map, 9usize, l1554, l1568, host)?;
            }
            l1558 = ops::i32_add(l1558, 1i32);
            continue 'blk_355;
            break 'blk_355;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l1554, host)?;
    l1569 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l1569, 4u32)?;
    l1570 = ops::i64_extend_i32_u(s_i32_0);
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 33usize, l1569, host)?;
    l1571 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 34usize, 0i32, l1570, host)?;
    l1572 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 3usize, ops::i64_add(ops::i64_extend_i32_u(s_i32_0), 1024i64), host)?;
    l1573 = s_i32_0;
    l1574 = 0i64;
    'blk_357: {
        'blk_358: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l1574, l1570)) != 0 {
                break 'blk_357;
            }
            l1575 = -1i64;
            l1576 = 0i64;
            'blk_359: {
                'blk_360: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_eqz(ops::i64_lt_u(l1576, l1570)) != 0 {
                        break 'blk_359;
                    }
                    l1577 = l1576;
                    s_i32_1 = ops::i32_load(vm, 0, l1572, 4u32)?;
                    'blk_361: {
                        if ops::i64_lt_u(l1577, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                            l1578 = 1i32;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 39usize, l1572, l1577, host)?;
                            l1579 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                            l1580 = s_i32_0;
                            ops::i32_store8(vm, 0, l1580, 0u32, l1578)?;
                            ops::i32_store8(vm, 0, l1580, 1u32, l1579)?;
                            s_i32_0 = l1580;
                        } else {
                            l1581 = 0i32;
                            l1582 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                            l1583 = s_i32_0;
                            ops::i32_store8(vm, 0, l1583, 0u32, l1581)?;
                            ops::i32_store8(vm, 0, l1583, 1u32, l1582)?;
                            s_i32_0 = l1583;
                        }
                    }
                    l1584 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l1584, 0u32)?;
                    'blk_362: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load8_u(vm, 0, l1584, 1u32)?;
                            l1585 = s_i32_0;
                            s_i32_0 = l1585;
                        } else {
                            s_i32_0 = 1i32;
                        }
                    }
                    l1586 = s_i32_0;
                    'blk_363: {
                        if ops::i32_eqz(l1586) != 0 {
                            l1587 = 1i32;
                            l1588 = l1571;
                            l1589 = l1576;
                            s_i32_1 = ops::i32_load(vm, 0, l1588, 4u32)?;
                            'blk_364: {
                                if ops::i64_lt_u(l1589, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                    l1590 = 1i32;
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 37usize, l1588, l1589, host)?;
                                    l1591 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                    l1592 = s_i32_0;
                                    ops::i32_store8(vm, 0, l1592, 0u32, l1590)?;
                                    ops::i32_store(vm, 0, l1592, 4u32, l1591)?;
                                    s_i32_0 = l1592;
                                } else {
                                    l1593 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                    l1594 = s_i32_0;
                                    ops::i32_store(vm, 0, l1594, 0u32, ops::i32_add(l1594, 16i32))?;
                                    ops::i32_store(vm, 0, l1594, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l1594, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l1594, 12u32, 1i32)?;
                                    l1595 = l1594;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                    l1596 = s_i32_0;
                                    ops::i32_store8(vm, 0, l1596, 0u32, l1593)?;
                                    ops::i32_store(vm, 0, l1596, 4u32, l1595)?;
                                    s_i32_0 = l1596;
                                }
                            }
                            l1597 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l1597, 0u32)?;
                            'blk_365: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load(vm, 0, l1597, 4u32)?;
                                    l1598 = s_i32_0;
                                    l1599 = l1598;
                                    s_i32_0 = ops::i32_load(vm, 0, l1599, 0u32)?;
                                    l1600 = s_i32_0;
                                    s_i32_0 = ops::i32_load(vm, 0, l1599, 4u32)?;
                                    l1601 = s_i32_0;
                                    l1602 = 0i32;
                                    'blk_366: {
                                        'blk_367: loop {
                                            vm.deduct_1(host)?;
                                            if ops::i32_ge_u(l1602, l1601) != 0 {
                                                break 'blk_366;
                                            }
                                            s_i64_0 = ops::i64_load(vm, 0, ops::i32_add(l1600, ops::i32_mul(l1602, 8i32)), 0u32)?;
                                            l1603 = s_i64_0;
                                            'blk_368: {
                                                l1604 = l1603;
                                                s_i32_1 = ops::i32_load(vm, 0, l1572, 4u32)?;
                                                'blk_369: {
                                                    if ops::i64_lt_u(l1604, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                                        l1605 = 1i32;
                                                        s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 39usize, l1572, l1604, host)?;
                                                        l1606 = s_i32_0;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                                        l1607 = s_i32_0;
                                                        ops::i32_store8(vm, 0, l1607, 0u32, l1605)?;
                                                        ops::i32_store8(vm, 0, l1607, 1u32, l1606)?;
                                                        s_i32_0 = l1607;
                                                    } else {
                                                        l1608 = 0i32;
                                                        l1609 = 0i32;
                                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                                        l1610 = s_i32_0;
                                                        ops::i32_store8(vm, 0, l1610, 0u32, l1608)?;
                                                        ops::i32_store8(vm, 0, l1610, 1u32, l1609)?;
                                                        s_i32_0 = l1610;
                                                    }
                                                }
                                                l1611 = s_i32_0;
                                                s_i32_0 = ops::i32_load8_u(vm, 0, l1611, 0u32)?;
                                                'blk_370: {
                                                    if s_i32_0 != 0 {
                                                        s_i32_0 = ops::i32_load8_u(vm, 0, l1611, 1u32)?;
                                                        l1612 = s_i32_0;
                                                        s_i32_0 = l1612;
                                                    } else {
                                                        s_i32_0 = 1i32;
                                                    }
                                                }
                                                l1613 = s_i32_0;
                                                'blk_371: {
                                                    if ops::i32_eqz(l1613) != 0 {
                                                        l1587 = 0i32;
                                                        break 'blk_366;
                                                    } else {
                                                    }
                                                }
                                            }
                                            l1602 = ops::i32_add(l1602, 1i32);
                                            continue 'blk_367;
                                            break 'blk_367;
                                        }
                                    }
                                } else {
                                }
                            }
                            'blk_372: {
                                if l1587 != 0 {
                                    l1575 = l1576;
                                    break 'blk_359;
                                } else {
                                }
                            }
                        } else {
                        }
                    }
                    l1576 = ops::i64_add(l1576, 1i64);
                    continue 'blk_360;
                    break 'blk_360;
                }
            }
            'blk_373: {
                if ops::i64_eq(l1575, -1i64) != 0 {
                    l1614 = 0i64;
                    'blk_374: {
                        'blk_375: loop {
                            vm.deduct_1(host)?;
                            if ops::i32_eqz(ops::i64_lt_u(l1614, l1570)) != 0 {
                                break 'blk_374;
                            }
                            l1615 = l1614;
                            s_i32_1 = ops::i32_load(vm, 0, l1572, 4u32)?;
                            'blk_376: {
                                if ops::i64_lt_u(l1615, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                    l1616 = 1i32;
                                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 39usize, l1572, l1615, host)?;
                                    l1617 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                    l1618 = s_i32_0;
                                    ops::i32_store8(vm, 0, l1618, 0u32, l1616)?;
                                    ops::i32_store8(vm, 0, l1618, 1u32, l1617)?;
                                    s_i32_0 = l1618;
                                } else {
                                    l1619 = 0i32;
                                    l1620 = 0i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                    l1621 = s_i32_0;
                                    ops::i32_store8(vm, 0, l1621, 0u32, l1619)?;
                                    ops::i32_store8(vm, 0, l1621, 1u32, l1620)?;
                                    s_i32_0 = l1621;
                                }
                            }
                            l1622 = s_i32_0;
                            s_i32_0 = ops::i32_load8_u(vm, 0, l1622, 0u32)?;
                            'blk_377: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l1622, 1u32)?;
                                    l1623 = s_i32_0;
                                    s_i32_0 = l1623;
                                } else {
                                    s_i32_0 = 1i32;
                                }
                            }
                            l1624 = s_i32_0;
                            'blk_378: {
                                if ops::i32_eqz(l1624) != 0 {
                                    l1625 = l1569;
                                    l1626 = l1614;
                                    s_i32_1 = ops::i32_load(vm, 0, l1625, 4u32)?;
                                    'blk_379: {
                                        if ops::i64_lt_u(l1626, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                            l1627 = 1i32;
                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 37usize, l1625, l1626, host)?;
                                            l1628 = s_i32_0;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                            l1629 = s_i32_0;
                                            ops::i32_store8(vm, 0, l1629, 0u32, l1627)?;
                                            ops::i32_store(vm, 0, l1629, 4u32, l1628)?;
                                            s_i32_0 = l1629;
                                        } else {
                                            l1630 = 0i32;
                                            l1631 = 0i32;
                                            l1632 = 0i32;
                                            l1633 = 0i32;
                                            l1634 = 0i32;
                                            l1635 = 0i32;
                                            l1636 = 0i32;
                                            l1637 = 0i64;
                                            l1638 = 0i64;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                            l1639 = s_i32_0;
                                            ops::i64_store(vm, 0, l1639, 0u32, l1637)?;
                                            ops::i64_store(vm, 0, l1639, 8u32, l1638)?;
                                            l1640 = l1639;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                            l1641 = s_i32_0;
                                            ops::i32_store(vm, 0, l1641, 0u32, ops::i32_add(l1641, 16i32))?;
                                            ops::i32_store(vm, 0, l1641, 4u32, 0i32)?;
                                            ops::i32_store(vm, 0, l1641, 8u32, 0i32)?;
                                            ops::i32_store(vm, 0, l1641, 12u32, 1i32)?;
                                            l1642 = l1641;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                            l1643 = s_i32_0;
                                            ops::i32_store(vm, 0, l1643, 0u32, ops::i32_add(l1643, 16i32))?;
                                            ops::i32_store(vm, 0, l1643, 4u32, 0i32)?;
                                            ops::i32_store(vm, 0, l1643, 8u32, 0i32)?;
                                            ops::i32_store(vm, 0, l1643, 12u32, 1i32)?;
                                            l1644 = l1643;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                            l1645 = s_i32_0;
                                            ops::i32_store(vm, 0, l1645, 0u32, ops::i32_add(l1645, 16i32))?;
                                            ops::i32_store(vm, 0, l1645, 4u32, 0i32)?;
                                            ops::i32_store(vm, 0, l1645, 8u32, 0i32)?;
                                            ops::i32_store(vm, 0, l1645, 12u32, 1i32)?;
                                            l1646 = l1645;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                            l1647 = s_i32_0;
                                            ops::i32_store(vm, 0, l1647, 0u32, ops::i32_add(l1647, 16i32))?;
                                            ops::i32_store(vm, 0, l1647, 4u32, 0i32)?;
                                            ops::i32_store(vm, 0, l1647, 8u32, 0i32)?;
                                            ops::i32_store(vm, 0, l1647, 12u32, 1i32)?;
                                            l1648 = l1647;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                            l1649 = s_i32_0;
                                            ops::i32_store(vm, 0, l1649, 0u32, ops::i32_add(l1649, 16i32))?;
                                            ops::i32_store(vm, 0, l1649, 4u32, 0i32)?;
                                            ops::i32_store(vm, 0, l1649, 8u32, 0i32)?;
                                            ops::i32_store(vm, 0, l1649, 12u32, 1i32)?;
                                            l1650 = l1649;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                            l1651 = s_i32_0;
                                            ops::i32_store(vm, 0, l1651, 0u32, ops::i32_add(l1651, 16i32))?;
                                            ops::i32_store(vm, 0, l1651, 4u32, 0i32)?;
                                            ops::i32_store(vm, 0, l1651, 8u32, 0i32)?;
                                            ops::i32_store(vm, 0, l1651, 12u32, 1i32)?;
                                            l1652 = l1651;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                            l1653 = s_i32_0;
                                            ops::i32_store(vm, 0, l1653, 0u32, ops::i32_add(l1653, 16i32))?;
                                            ops::i32_store(vm, 0, l1653, 4u32, 0i32)?;
                                            ops::i32_store(vm, 0, l1653, 8u32, 0i32)?;
                                            ops::i32_store(vm, 0, l1653, 12u32, 1i32)?;
                                            l1654 = l1653;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                                            l1655 = s_i32_0;
                                            ops::i32_store(vm, 0, l1655, 0u32, ops::i32_add(l1655, 16i32))?;
                                            ops::i32_store(vm, 0, l1655, 4u32, 0i32)?;
                                            ops::i32_store(vm, 0, l1655, 8u32, 0i32)?;
                                            ops::i32_store(vm, 0, l1655, 12u32, 1i32)?;
                                            l1656 = l1655;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 44i32, host)?;
                                            l1657 = s_i32_0;
                                            ops::i32_store8(vm, 0, l1657, 0u32, l1631)?;
                                            ops::i32_store8(vm, 0, l1657, 1u32, l1632)?;
                                            ops::i32_store8(vm, 0, l1657, 2u32, l1633)?;
                                            ops::i32_store8(vm, 0, l1657, 3u32, l1634)?;
                                            ops::i32_store8(vm, 0, l1657, 4u32, l1635)?;
                                            ops::i32_store8(vm, 0, l1657, 5u32, l1636)?;
                                            ops::i32_store(vm, 0, l1657, 8u32, l1640)?;
                                            vm.deduct_1(host)?;
                                            ops::i32_store(vm, 0, l1657, 12u32, l1642)?;
                                            ops::i32_store(vm, 0, l1657, 16u32, l1644)?;
                                            ops::i32_store(vm, 0, l1657, 20u32, l1646)?;
                                            ops::i32_store(vm, 0, l1657, 24u32, l1648)?;
                                            ops::i32_store(vm, 0, l1657, 28u32, l1650)?;
                                            ops::i32_store(vm, 0, l1657, 32u32, l1652)?;
                                            ops::i32_store(vm, 0, l1657, 36u32, l1654)?;
                                            ops::i32_store(vm, 0, l1657, 40u32, l1656)?;
                                            l1658 = l1657;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                                            l1659 = s_i32_0;
                                            ops::i32_store8(vm, 0, l1659, 0u32, l1630)?;
                                            ops::i32_store(vm, 0, l1659, 4u32, l1658)?;
                                            s_i32_0 = l1659;
                                        }
                                    }
                                    l1660 = s_i32_0;
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l1660, 0u32)?;
                                    'blk_380: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = ops::i32_load(vm, 0, l1660, 4u32)?;
                                            l1661 = s_i32_0;
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l1661, 0u32)?;
                                            s_i32_0 = ops::i32_eqz(s_i32_0);
                                        } else {
                                            s_i32_0 = 0i32;
                                        }
                                    }
                                    l1662 = s_i32_0;
                                    'blk_381: {
                                        if l1662 != 0 {
                                            l1575 = l1614;
                                            break 'blk_374;
                                        } else {
                                        }
                                    }
                                } else {
                                }
                            }
                            l1614 = ops::i64_add(l1614, 1i64);
                            continue 'blk_375;
                            break 'blk_375;
                        }
                    }
                    'blk_382: {
                        if ops::i64_eq(l1575, -1i64) != 0 {
                            l1663 = 0i64;
                            'blk_383: {
                                'blk_384: loop {
                                    vm.deduct_1(host)?;
                                    if ops::i32_eqz(ops::i64_lt_u(l1663, l1570)) != 0 {
                                        break 'blk_383;
                                    }
                                    l1664 = l1663;
                                    s_i32_1 = ops::i32_load(vm, 0, l1572, 4u32)?;
                                    'blk_385: {
                                        if ops::i64_lt_u(l1664, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                                            l1665 = 1i32;
                                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 39usize, l1572, l1664, host)?;
                                            l1666 = s_i32_0;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                            l1667 = s_i32_0;
                                            ops::i32_store8(vm, 0, l1667, 0u32, l1665)?;
                                            ops::i32_store8(vm, 0, l1667, 1u32, l1666)?;
                                            s_i32_0 = l1667;
                                        } else {
                                            l1668 = 0i32;
                                            l1669 = 0i32;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                                            l1670 = s_i32_0;
                                            ops::i32_store8(vm, 0, l1670, 0u32, l1668)?;
                                            ops::i32_store8(vm, 0, l1670, 1u32, l1669)?;
                                            s_i32_0 = l1670;
                                        }
                                    }
                                    l1671 = s_i32_0;
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l1671, 0u32)?;
                                    'blk_386: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l1671, 1u32)?;
                                            l1672 = s_i32_0;
                                            s_i32_0 = l1672;
                                        } else {
                                            s_i32_0 = 1i32;
                                        }
                                    }
                                    l1673 = s_i32_0;
                                    'blk_387: {
                                        if ops::i32_eqz(l1673) != 0 {
                                            l1575 = l1663;
                                            break 'blk_383;
                                        } else {
                                        }
                                    }
                                    l1663 = ops::i64_add(l1663, 1i64);
                                    continue 'blk_384;
                                    break 'blk_384;
                                }
                            }
                        } else {
                        }
                    }
                } else {
                }
            }
            'blk_388: {
                if ops::i64_eq(l1575, -1i64) != 0 {
                    break 'blk_357;
                } else {
                }
            }
            l1674 = l1575;
            l1675 = 1i32;
            s_i32_1 = ops::i32_load(vm, 0, l1572, 4u32)?;
            'blk_389: {
                if ops::i64_lt_u(l1674, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    dispatch.call_p_i32_i64_i32_ret_void(vm, c_map, 40usize, l1572, l1674, l1675, host)?;
                    l1676 = 1i32;
                    l1677 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                    l1678 = s_i32_0;
                    ops::i32_store8(vm, 0, l1678, 0u32, l1676)?;
                    ops::i32_store8(vm, 0, l1678, 1u32, l1677)?;
                    s_i32_0 = l1678;
                } else {
                    l1679 = 0i32;
                    l1680 = 2i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 4i32, host)?;
                    l1681 = s_i32_0;
                    ops::i32_store8(vm, 0, l1681, 0u32, l1679)?;
                    ops::i32_store8(vm, 0, l1681, 1u32, l1680)?;
                    s_i32_0 = l1681;
                }
            }
            l1682 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l1682, 0u32)?;
            'blk_390: {
                if s_i32_0 != 0 {
                } else {
                    s_i32_0 = ops::i32_load8_u(vm, 0, l1682, 1u32)?;
                    l1683 = s_i32_0;
                }
            }
            l1684 = l1569;
            l1685 = l1575;
            s_i32_1 = ops::i32_load(vm, 0, l1684, 4u32)?;
            'blk_391: {
                if ops::i64_lt_u(l1685, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    l1686 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 37usize, l1684, l1685, host)?;
                    l1687 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                    l1688 = s_i32_0;
                    ops::i32_store8(vm, 0, l1688, 0u32, l1686)?;
                    ops::i32_store(vm, 0, l1688, 4u32, l1687)?;
                    s_i32_0 = l1688;
                } else {
                    l1689 = 0i32;
                    l1690 = 0i32;
                    l1691 = 0i32;
                    l1692 = 0i32;
                    l1693 = 0i32;
                    l1694 = 0i32;
                    l1695 = 0i32;
                    l1696 = 0i64;
                    l1697 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l1698 = s_i32_0;
                    ops::i64_store(vm, 0, l1698, 0u32, l1696)?;
                    ops::i64_store(vm, 0, l1698, 8u32, l1697)?;
                    l1699 = l1698;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l1700 = s_i32_0;
                    ops::i32_store(vm, 0, l1700, 0u32, ops::i32_add(l1700, 16i32))?;
                    ops::i32_store(vm, 0, l1700, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l1700, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l1700, 12u32, 1i32)?;
                    l1701 = l1700;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l1702 = s_i32_0;
                    ops::i32_store(vm, 0, l1702, 0u32, ops::i32_add(l1702, 16i32))?;
                    ops::i32_store(vm, 0, l1702, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l1702, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l1702, 12u32, 1i32)?;
                    l1703 = l1702;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l1704 = s_i32_0;
                    ops::i32_store(vm, 0, l1704, 0u32, ops::i32_add(l1704, 16i32))?;
                    ops::i32_store(vm, 0, l1704, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l1704, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l1704, 12u32, 1i32)?;
                    l1705 = l1704;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l1706 = s_i32_0;
                    ops::i32_store(vm, 0, l1706, 0u32, ops::i32_add(l1706, 16i32))?;
                    ops::i32_store(vm, 0, l1706, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l1706, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l1706, 12u32, 1i32)?;
                    l1707 = l1706;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l1708 = s_i32_0;
                    ops::i32_store(vm, 0, l1708, 0u32, ops::i32_add(l1708, 16i32))?;
                    ops::i32_store(vm, 0, l1708, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l1708, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l1708, 12u32, 1i32)?;
                    l1709 = l1708;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l1710 = s_i32_0;
                    ops::i32_store(vm, 0, l1710, 0u32, ops::i32_add(l1710, 16i32))?;
                    ops::i32_store(vm, 0, l1710, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l1710, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l1710, 12u32, 1i32)?;
                    l1711 = l1710;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l1712 = s_i32_0;
                    ops::i32_store(vm, 0, l1712, 0u32, ops::i32_add(l1712, 16i32))?;
                    ops::i32_store(vm, 0, l1712, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l1712, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l1712, 12u32, 1i32)?;
                    l1713 = l1712;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l1714 = s_i32_0;
                    ops::i32_store(vm, 0, l1714, 0u32, ops::i32_add(l1714, 16i32))?;
                    ops::i32_store(vm, 0, l1714, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l1714, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l1714, 12u32, 1i32)?;
                    l1715 = l1714;
                    vm.deduct_1(host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 44i32, host)?;
                    l1716 = s_i32_0;
                    ops::i32_store8(vm, 0, l1716, 0u32, l1690)?;
                    ops::i32_store8(vm, 0, l1716, 1u32, l1691)?;
                    ops::i32_store8(vm, 0, l1716, 2u32, l1692)?;
                    ops::i32_store8(vm, 0, l1716, 3u32, l1693)?;
                    ops::i32_store8(vm, 0, l1716, 4u32, l1694)?;
                    ops::i32_store8(vm, 0, l1716, 5u32, l1695)?;
                    ops::i32_store(vm, 0, l1716, 8u32, l1699)?;
                    ops::i32_store(vm, 0, l1716, 12u32, l1701)?;
                    ops::i32_store(vm, 0, l1716, 16u32, l1703)?;
                    ops::i32_store(vm, 0, l1716, 20u32, l1705)?;
                    ops::i32_store(vm, 0, l1716, 24u32, l1707)?;
                    ops::i32_store(vm, 0, l1716, 28u32, l1709)?;
                    ops::i32_store(vm, 0, l1716, 32u32, l1711)?;
                    ops::i32_store(vm, 0, l1716, 36u32, l1713)?;
                    ops::i32_store(vm, 0, l1716, 40u32, l1715)?;
                    l1717 = l1716;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                    l1718 = s_i32_0;
                    ops::i32_store8(vm, 0, l1718, 0u32, l1689)?;
                    ops::i32_store(vm, 0, l1718, 4u32, l1717)?;
                    s_i32_0 = l1718;
                }
            }
            l1719 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l1719, 0u32)?;
            'blk_392: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l1719, 4u32)?;
                    l1720 = s_i32_0;
                    s_i32_1 = ops::i32_load(vm, 0, l1720, 40u32)?;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l1573, s_i32_1, host)?;
                } else {
                }
            }
            l1574 = ops::i64_add(l1574, 1i64);
            continue 'blk_358;
            break 'blk_358;
        }
    }
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 8usize, l1573, l1, host)?;
    l1721 = l10;
    l1722 = 1i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l1573, host)?;
    l1723 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
    l1724 = s_i32_0;
    ops::i32_store(vm, 0, l1724, 0u32, l1721)?;
    ops::i32_store8(vm, 0, l1724, 4u32, l1722)?;
    ops::i32_store(vm, 0, l1724, 8u32, l1723)?;
    l1725 = l1724;
    return Ok(l1725);
    }

    #[inline(never)]
    pub fn f_f5831a29d2f0_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i64 = 0i64;
    let mut l3: i32 = 0i32;
    let mut l4: i64 = 0i64;
    let mut l5: i64 = 0i64;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i64 = 0i64;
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
    let mut l21: i64 = 0i64;
    let mut l22: i64 = 0i64;
    let mut l23: i32 = 0i32;
    let mut l24: i64 = 0i64;
    let mut l25: i64 = 0i64;
    let mut l26: i32 = 0i32;
    let mut l27: i32 = 0i32;
    let mut l28: i64 = 0i64;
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
    let mut l54: i64 = 0i64;
    let mut l55: i64 = 0i64;
    let mut l56: i32 = 0i32;
    let mut l57: i32 = 0i32;
    let mut l58: i32 = 0i32;
    let mut l59: i64 = 0i64;
    let mut l60: i64 = 0i64;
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
    let mut l84: i32 = 0i32;
    let mut l85: i32 = 0i32;
    let mut l86: i64 = 0i64;
    let mut l87: i64 = 0i64;
    let mut l88: i32 = 0i32;
    let mut l89: i32 = 0i32;
    let mut l90: i32 = 0i32;
    let mut l91: i64 = 0i64;
    let mut l92: i64 = 0i64;
    let mut l93: i32 = 0i32;
    let mut l94: i64 = 0i64;
    let mut l95: i64 = 0i64;
    let mut l96: i32 = 0i32;
    let mut l97: i64 = 0i64;
    let mut l98: i64 = 0i64;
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
    let mut l112: i64 = 0i64;
    let mut l113: i64 = 0i64;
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
    let mut l134: i64 = 0i64;
    let mut l135: i32 = 0i32;
    let mut l136: i32 = 0i32;
    let mut l137: i32 = 0i32;
    let mut l138: i32 = 0i32;
    let mut l139: i64 = 0i64;
    let mut l140: i64 = 0i64;
    let mut l141: i32 = 0i32;
    let mut l142: i32 = 0i32;
    let mut l143: i32 = 0i32;
    let mut l144: i32 = 0i32;
    let mut l145: i32 = 0i32;
    let mut l146: i32 = 0i32;
    let mut l147: i32 = 0i32;
    let mut l148: i64 = 0i64;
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
    let mut l162: i32 = 0i32;
    let mut l163: i32 = 0i32;
    let mut l164: i32 = 0i32;
    let mut l165: i32 = 0i32;
    let mut l166: i32 = 0i32;
    let mut l167: i32 = 0i32;
    let mut l168: i32 = 0i32;
    let mut l169: i64 = 0i64;
    let mut l170: i64 = 0i64;
    let mut l171: i32 = 0i32;
    let mut l172: i32 = 0i32;
    let mut l173: i64 = 0i64;
    let mut l174: i64 = 0i64;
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
    let mut l245: i32 = 0i32;
    let mut l246: i32 = 0i32;
    let mut l247: i32 = 0i32;
    let mut l248: i64 = 0i64;
    let mut l249: i64 = 0i64;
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
    let mut l265: i64 = 0i64;
    let mut l266: i64 = 0i64;
    let mut l267: i32 = 0i32;
    let mut l268: i32 = 0i32;
    let mut l269: i32 = 0i32;
    let mut l270: i32 = 0i32;
    let mut l271: i32 = 0i32;
    let mut l272: i32 = 0i32;
    let mut l273: i32 = 0i32;
    let mut l274: i32 = 0i32;
    let mut l275: i32 = 0i32;
    let mut l276: i32 = 0i32;
    let mut l277: i32 = 0i32;
    let mut l278: i32 = 0i32;
    let mut l279: i32 = 0i32;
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
    let mut l366: i32 = 0i32;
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
    let mut l380: i32 = 0i32;
    let mut l381: i32 = 0i32;
    let mut l382: i32 = 0i32;
    let mut l383: i32 = 0i32;
    let mut l384: i32 = 0i32;
    let mut l385: i32 = 0i32;
    let mut l386: i32 = 0i32;
    let mut l387: i32 = 0i32;
    let mut l388: i32 = 0i32;
    let mut l389: i32 = 0i32;
    let mut l390: i64 = 0i64;
    let mut l391: i64 = 0i64;
    let mut l392: i64 = 0i64;
    let mut l393: i32 = 0i32;
    let mut l394: i64 = 0i64;
    let mut l395: i64 = 0i64;
    let mut l396: i32 = 0i32;
    let mut l397: i64 = 0i64;
    let mut l398: i64 = 0i64;
    let mut l399: i32 = 0i32;
    let mut l400: i64 = 0i64;
    let mut l401: i64 = 0i64;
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i64_1: i64 = 0i64;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    let mut s_i32_4: i32 = 0i32;
    let mut s_i32_6: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_unit_ret_i32(vm, c_map, 1usize, host)?;
    l1 = s_i32_0;
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 2usize, l0, 0i64, host)?;
    l2 = s_i64_0;
    s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
    'blk_1: {
        if ops::i64_ge_u(l2, ops::i64_extend_i32_u(s_i32_1)) != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 54i32, host)?;
            l3 = s_i32_0;
            ops::i32_store(vm, 0, l3, 0u32, ops::i32_add(l3, 16i32))?;
            ops::i32_store(vm, 0, l3, 4u32, 38i32)?;
            ops::i32_store(vm, 0, l3, 8u32, 38i32)?;
            ops::i32_store(vm, 0, l3, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l3, 16u32, 8017287467666271557i64)?;
            ops::i64_store(vm, 0, l3, 24u32, 6008721594768520814i64)?;
            ops::i64_store(vm, 0, l3, 32u32, 6300347206925382260i64)?;
            ops::i64_store(vm, 0, l3, 40u32, 8031728383256523617i64)?;
            ops::i32_store8(vm, 0, l3, 48u32, 99i32)?;
            ops::i32_store8(vm, 0, l3, 49u32, 97i32)?;
            ops::i32_store8(vm, 0, l3, 50u32, 116i32)?;
            ops::i32_store8(vm, 0, l3, 51u32, 105i32)?;
            ops::i32_store8(vm, 0, l3, 52u32, 111i32)?;
            ops::i32_store8(vm, 0, l3, 53u32, 110i32)?;
            let __t0 = l3;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 4usize, __t0);
        } else {
        }
    }
    l4 = 1114112i64;
    l5 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l6 = s_i32_2;
    ops::i64_store(vm, 0, l6, 0u32, l4)?;
    ops::i64_store(vm, 0, l6, 8u32, l5)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 5usize, l0, l2, l6, host)?;
    l7 = s_i32_0;
    l8 = 1116720i64;
    l9 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l10 = s_i32_2;
    ops::i64_store(vm, 0, l10, 0u32, l8)?;
    ops::i64_store(vm, 0, l10, 8u32, l9)?;
    s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 6usize, l1, l7, l10, host)?;
    l11 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l11, 0u32)?;
    l1 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l11, 4u32)?;
    'blk_2: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l12 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l13 = s_i32_0;
            ops::i32_store(vm, 0, l13, 0u32, ops::i32_add(l13, 16i32))?;
            ops::i32_store(vm, 0, l13, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l13, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l13, 12u32, 1i32)?;
            l14 = l13;
            s_i32_0 = ops::i32_load(vm, 0, l11, 8u32)?;
            l15 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l16 = s_i32_0;
            ops::i32_store(vm, 0, l16, 0u32, l12)?;
            ops::i32_store(vm, 0, l16, 4u32, l14)?;
            ops::i32_store(vm, 0, l16, 8u32, l15)?;
            l17 = l16;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l17));
        } else {
        }
    }
    s_i32_0 = ops::i32_load8_u(vm, 0, l11, 5u32)?;
    'blk_3: {
        if ops::i32_eqz(s_i32_0) != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 66i32, host)?;
            l18 = s_i32_0;
            ops::i32_store(vm, 0, l18, 0u32, ops::i32_add(l18, 16i32))?;
            ops::i32_store(vm, 0, l18, 4u32, 50i32)?;
            ops::i32_store(vm, 0, l18, 8u32, 50i32)?;
            ops::i32_store(vm, 0, l18, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l18, 16u32, 4932693271981748035i64)?;
            ops::i64_store(vm, 0, l18, 24u32, 6081951220957991779i64)?;
            ops::i64_store(vm, 0, l18, 32u32, 7017488298832648047i64)?;
            ops::i64_store(vm, 0, l18, 40u32, 2338621054691339372i64)?;
            ops::i64_store(vm, 0, l18, 48u32, 7599578554797876578i64)?;
            ops::i64_store(vm, 0, l18, 56u32, 3905219437600467060i64)?;
            ops::i32_store8(vm, 0, l18, 64u32, 48i32)?;
            ops::i32_store8(vm, 0, l18, 65u32, 56i32)?;
            let __t1 = l18;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 4usize, __t1);
        } else {
        }
    }
    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 2usize, l0, ops::i64_add(l2, 1i64), host)?;
    l2 = s_i64_0;
    s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
    'blk_4: {
        if ops::i64_ge_u(l2, ops::i64_extend_i32_u(s_i32_1)) != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 66i32, host)?;
            l19 = s_i32_0;
            ops::i32_store(vm, 0, l19, 0u32, ops::i32_add(l19, 16i32))?;
            ops::i32_store(vm, 0, l19, 4u32, 50i32)?;
            ops::i32_store(vm, 0, l19, 8u32, 50i32)?;
            ops::i32_store(vm, 0, l19, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l19, 16u32, 4932693271981748035i64)?;
            ops::i64_store(vm, 0, l19, 24u32, 6081951220957991779i64)?;
            ops::i64_store(vm, 0, l19, 32u32, 7309940799635019631i64)?;
            ops::i64_store(vm, 0, l19, 40u32, 6998720700482155889i64)?;
            ops::i64_store(vm, 0, l19, 48u32, 7453010373645654816i64)?;
            ops::i64_store(vm, 0, l19, 56u32, 7308626857453232221i64)?;
            ops::i32_store8(vm, 0, l19, 64u32, 110i32)?;
            ops::i32_store8(vm, 0, l19, 65u32, 116i32)?;
            let __t2 = l19;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 4usize, __t2);
        } else {
        }
    }
    l20 = 0i32;
    l21 = 1114112i64;
    l22 = 0i64;
    vm.deduct_1(host)?;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l23 = s_i32_2;
    ops::i64_store(vm, 0, l23, 0u32, l21)?;
    ops::i64_store(vm, 0, l23, 8u32, l22)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 5usize, l0, l2, l23, host)?;
    l24 = 1114370i64;
    l25 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l26 = s_i32_1;
    ops::i64_store(vm, 0, l26, 0u32, l24)?;
    ops::i64_store(vm, 0, l26, 8u32, l25)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, l26, host)?;
    'blk_5: {
        if s_i32_0 != 0 {
            l20 = 1i32;
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 2usize, l0, ops::i64_add(l2, 1i64), host)?;
            l2 = s_i64_0;
        } else {
        }
    }
    l27 = l0;
    l28 = l2;
    l29 = 1114112i64;
    l30 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l31 = s_i32_2;
    ops::i64_store(vm, 0, l31, 0u32, l29)?;
    ops::i64_store(vm, 0, l31, 8u32, l30)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 5usize, l0, l2, l31, host)?;
    l32 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l32, host)?;
    'blk_6: {
        if s_i32_0 != 0 {
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l32, host)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 10usize, l1, s_i32_1, host)?;
            l33 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l33, 0u32)?;
            l1 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l33, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, s_i32_0, 2i32, host)?;
            'blk_7: {
                if s_i32_0 != 0 {
                    l34 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l35 = s_i32_0;
                    ops::i32_store(vm, 0, l35, 0u32, ops::i32_add(l35, 16i32))?;
                    ops::i32_store(vm, 0, l35, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l35, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l35, 12u32, 1i32)?;
                    l36 = l35;
                    s_i32_0 = ops::i32_load(vm, 0, l33, 8u32)?;
                    l37 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                    l38 = s_i32_0;
                    ops::i32_store(vm, 0, l38, 0u32, l34)?;
                    ops::i32_store(vm, 0, l38, 4u32, l36)?;
                    ops::i32_store(vm, 0, l38, 8u32, l37)?;
                    l39 = l38;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l39));
                } else {
                }
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, l33, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, s_i32_0, 1i32, host)?;
            'blk_8: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l33, 8u32)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 12usize, s_i32_0, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_9: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l33, 8u32)?;
                    l27 = s_i32_0;
                    l28 = 0i64;
                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 2usize, l0, ops::i64_add(l2, 1i64), host)?;
                    l2 = s_i64_0;
                } else {
                }
            }
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 13usize, l27, l28, host)?;
    l40 = s_i32_0;
    l42 = l40;
    s_i32_0 = ops::i32_load(vm, 0, l42, 0u32)?;
    'blk_10: {
        if ops::i32_eq(s_i32_0, 0i32) != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l42, 4u32)?;
            l43 = s_i32_0;
            'blk_11: {
                if ops::i64_eq(l28, 0i64) != 0 {
                } else {
                    s_i64_1 = ops::i64_load(vm, 0, l43, 8u32)?;
                    s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 2usize, l0, s_i64_1, host)?;
                    l2 = s_i64_0;
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l43, 0u32)?;
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l42, 8u32)?;
            l44 = s_i32_0;
            l45 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l46 = s_i32_0;
            ops::i32_store(vm, 0, l46, 0u32, ops::i32_add(l46, 16i32))?;
            ops::i32_store(vm, 0, l46, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l46, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l46, 12u32, 1i32)?;
            l47 = l46;
            l48 = l44;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l49 = s_i32_0;
            ops::i32_store(vm, 0, l49, 0u32, l45)?;
            ops::i32_store(vm, 0, l49, 4u32, l47)?;
            ops::i32_store(vm, 0, l49, 8u32, l48)?;
            l50 = l49;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l50));
        }
    }
    l41 = s_i32_0;
    'blk_12: {
        if l20 != 0 {
            s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
            'blk_13: {
                if ops::i64_ge_u(l2, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    l51 = 1114112i64;
                    l52 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l53 = s_i32_2;
                    ops::i64_store(vm, 0, l53, 0u32, l51)?;
                    ops::i64_store(vm, 0, l53, 8u32, l52)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 5usize, l0, l2, l53, host)?;
                    l54 = 1114371i64;
                    l55 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l56 = s_i32_1;
                    ops::i64_store(vm, 0, l56, 0u32, l54)?;
                    ops::i64_store(vm, 0, l56, 8u32, l55)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, l56, host)?;
                    s_i32_0 = ops::i32_eqz(s_i32_0);
                }
            }
            'blk_14: {
                if s_i32_0 != 0 {
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 84i32, host)?;
                    l57 = s_i32_0;
                    ops::i32_store(vm, 0, l57, 0u32, ops::i32_add(l57, 16i32))?;
                    ops::i32_store(vm, 0, l57, 4u32, 68i32)?;
                    ops::i32_store(vm, 0, l57, 8u32, 68i32)?;
                    ops::i32_store(vm, 0, l57, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l57, 16u32, 7234315298837589589i64)?;
                    ops::i64_store(vm, 0, l57, 24u32, 3330470413848495136i64)?;
                    ops::i64_store(vm, 0, l57, 32u32, 2321945572294214702i64)?;
                    vm.deduct_1(host)?;
                    ops::i64_store(vm, 0, l57, 40u32, 7310579615589884272i64)?;
                    ops::i64_store(vm, 0, l57, 48u32, 7593478464387358834i64)?;
                    ops::i64_store(vm, 0, l57, 56u32, 4836987397590902126i64)?;
                    ops::i64_store(vm, 0, l57, 64u32, 7152970142848544367i64)?;
                    ops::i64_store(vm, 0, l57, 72u32, 8022150560166868051i64)?;
                    ops::i32_store8(vm, 0, l57, 80u32, 87i32)?;
                    ops::i32_store8(vm, 0, l57, 81u32, 97i32)?;
                    ops::i32_store8(vm, 0, l57, 82u32, 115i32)?;
                    ops::i32_store8(vm, 0, l57, 83u32, 109i32)?;
                    let __t3 = l57;
                    return dispatch.tail_step_p_i32_ret_i32(c_map, 4usize, __t3);
                } else {
                }
            }
            s_i64_0 = dispatch.call_p_i32_i64_ret_i64(vm, c_map, 2usize, l0, ops::i64_add(l2, 1i64), host)?;
            l2 = s_i64_0;
        } else {
        }
    }
    s_i32_1 = ops::i32_load(vm, 0, l0, 4u32)?;
    'blk_15: {
        if ops::i64_ne(l2, ops::i64_extend_i32_u(s_i32_1)) != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 88i32, host)?;
            l58 = s_i32_0;
            ops::i32_store(vm, 0, l58, 0u32, ops::i32_add(l58, 16i32))?;
            ops::i32_store(vm, 0, l58, 4u32, 72i32)?;
            ops::i32_store(vm, 0, l58, 8u32, 72i32)?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l58, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l58, 16u32, 8386658464824651349i64)?;
            ops::i64_store(vm, 0, l58, 24u32, 7811882172853281893i64)?;
            ops::i64_store(vm, 0, l58, 32u32, 7308057364889300585i64)?;
            ops::i64_store(vm, 0, l58, 40u32, 8243122676036563822i64)?;
            ops::i64_store(vm, 0, l58, 48u32, 8390880615077987104i64)?;
            ops::i64_store(vm, 0, l58, 56u32, 7453010373643559748i64)?;
            ops::i64_store(vm, 0, l58, 64u32, 6566368599027969876i64)?;
            ops::i64_store(vm, 0, l58, 72u32, 2332133905960957043i64)?;
            ops::i64_store(vm, 0, l58, 80u32, 8389754676633367137i64)?;
            let __t4 = l58;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 4usize, __t4);
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l41, 4u32)?;
    'blk_16: {
        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 1i64) != 0 {
            l59 = 1114112i64;
            l60 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l61 = s_i32_2;
            vm.deduct_1(host)?;
            ops::i64_store(vm, 0, l61, 0u32, l59)?;
            ops::i64_store(vm, 0, l61, 8u32, l60)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 5usize, l41, 0i64, l61, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, s_i32_0, host)?;
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_17: {
        if s_i32_0 != 0 {
            l62 = 1114112i64;
            l63 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            vm.deduct_1(host)?;
            l64 = s_i32_2;
            ops::i64_store(vm, 0, l64, 0u32, l62)?;
            ops::i64_store(vm, 0, l64, 8u32, l63)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 5usize, l41, 0i64, l64, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, s_i32_0, host)?;
            l65 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 14usize, l1, l65, host)?;
            l66 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l66, 0u32)?;
            l1 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l66, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, s_i32_0, 2i32, host)?;
            'blk_18: {
                if s_i32_0 != 0 {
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
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l72));
                } else {
                }
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, l66, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, s_i32_0, 1i32, host)?;
            'blk_19: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l66, 8u32)?;
                    l73 = s_i32_0;
                    s_i32_2 = vm.get_mapped_i32(g_map, 0usize)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 5usize, l73, 0i64, s_i32_2, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, s_i32_0, host)?;
                    l74 = s_i32_0;
                    'blk_20: {
                        if ops::i32_ge_u(l74, 584i32) != 0 {
                            s_i32_0 = ops::i32_le_u(l74, 593i32);
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    'blk_21: {
                        if s_i32_0 != 0 {
                            s_i32_0 = 1i32;
                        } else {
                            'blk_22: {
                                if ops::i32_eq(l74, 610i32) != 0 {
                                    s_i32_0 = 1i32;
                                } else {
                                    'blk_23: {
                                        if ops::i32_eq(l74, 627i32) != 0 {
                                            s_i32_0 = 1i32;
                                        } else {
                                            'blk_24: {
                                                if ops::i32_eq(l74, 638i32) != 0 {
                                                    s_i32_0 = 1i32;
                                                } else {
                                                    'blk_25: {
                                                        if ops::i32_eq(l74, 645i32) != 0 {
                                                            s_i32_0 = 1i32;
                                                        } else {
                                                            s_i32_0 = ops::i32_eq(l74, 646i32);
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
                    l75 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l73, 4u32)?;
                    'blk_26: {
                        if ops::i64_gt_u(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                            'blk_27: {
                                if ops::i32_eqz(l75) != 0 {
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 16usize, l73, host)?;
                                    s_i32_0 = ops::i32_eqz(s_i32_0);
                                } else {
                                    s_i32_0 = 0i32;
                                }
                            }
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    'blk_28: {
                        if s_i32_0 != 0 {
                            l41 = l73;
                        } else {
                        }
                    }
                } else {
                }
            }
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 17usize, l41, host)?;
    'blk_29: {
        if s_i32_0 != 0 {
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l76 = s_i32_2;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l76, 0u32, ops::i32_add(l76, 16i32))?;
            ops::i32_store(vm, 0, l76, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l76, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l76, 12u32, 1i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 18usize, l1, l41, l76, host)?;
            l77 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l77, 0u32)?;
            l1 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l77, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, s_i32_0, 2i32, host)?;
            'blk_30: {
                if s_i32_0 != 0 {
                    l78 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l79 = s_i32_0;
                    ops::i32_store(vm, 0, l79, 0u32, ops::i32_add(l79, 16i32))?;
                    ops::i32_store(vm, 0, l79, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l79, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l79, 12u32, 1i32)?;
                    l80 = l79;
                    s_i32_0 = ops::i32_load(vm, 0, l77, 8u32)?;
                    l81 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                    l82 = s_i32_0;
                    ops::i32_store(vm, 0, l82, 0u32, l78)?;
                    ops::i32_store(vm, 0, l82, 4u32, l80)?;
                    ops::i32_store(vm, 0, l82, 8u32, l81)?;
                    l83 = l82;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l83));
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l77, 8u32)?;
            l41 = s_i32_0;
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 19usize, l41, host)?;
    l84 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l84, 4u32)?;
    vm.deduct_1(host)?;
    'blk_31: {
        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 83i32, host)?;
            l85 = s_i32_0;
            ops::i32_store(vm, 0, l85, 0u32, ops::i32_add(l85, 16i32))?;
            ops::i32_store(vm, 0, l85, 4u32, 67i32)?;
            ops::i32_store(vm, 0, l85, 8u32, 67i32)?;
            ops::i32_store(vm, 0, l85, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l85, 16u32, 4932693271981748035i64)?;
            ops::i64_store(vm, 0, l85, 24u32, 6081951220957991779i64)?;
            ops::i64_store(vm, 0, l85, 32u32, 7022273373436729199i64)?;
            ops::i64_store(vm, 0, l85, 40u32, 7165055622724282226i64)?;
            ops::i64_store(vm, 0, l85, 48u32, 8026294645344791925i64)?;
            ops::i64_store(vm, 0, l85, 56u32, 7935469461478405230i64)?;
            ops::i64_store(vm, 0, l85, 64u32, 8391722768137527407i64)?;
            ops::i64_store(vm, 0, l85, 72u32, 7741533966962549345i64)?;
            ops::i32_store8(vm, 0, l85, 80u32, 101i32)?;
            ops::i32_store8(vm, 0, l85, 81u32, 110i32)?;
            ops::i32_store8(vm, 0, l85, 82u32, 115i32)?;
            let __t5 = l85;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 4usize, __t5);
        } else {
        }
    }
    l86 = 1114112i64;
    l87 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l88 = s_i32_2;
    ops::i64_store(vm, 0, l88, 0u32, l86)?;
    ops::i64_store(vm, 0, l88, 8u32, l87)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 5usize, l84, 0i64, l88, host)?;
    l89 = s_i32_0;
    l91 = 1114753i64;
    l92 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l93 = s_i32_1;
    ops::i64_store(vm, 0, l93, 0u32, l91)?;
    ops::i64_store(vm, 0, l93, 8u32, l92)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l89, l93, host)?;
    l90 = s_i32_0;
    'blk_32: {
        if ops::i32_eqz(l90) != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 9usize, l89, host)?;
            l94 = 8589934592i64;
            l95 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l96 = s_i32_1;
            ops::i64_store(vm, 0, l96, 0u32, l94)?;
            ops::i64_store(vm, 0, l96, 8u32, l95)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 20usize, s_i32_0, l96, host)?;
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_33: {
        if s_i32_0 != 0 {
            l97 = 1114753i64;
            l98 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l99 = s_i32_2;
            ops::i64_store(vm, 0, l99, 0u32, l97)?;
            ops::i64_store(vm, 0, l99, 8u32, l98)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 6usize, l1, l89, l99, host)?;
            l100 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l100, 0u32)?;
            l1 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l100, 4u32)?;
            'blk_34: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l101 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l102 = s_i32_0;
                    ops::i32_store(vm, 0, l102, 0u32, ops::i32_add(l102, 16i32))?;
                    ops::i32_store(vm, 0, l102, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l102, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l102, 12u32, 1i32)?;
                    l103 = l102;
                    s_i32_0 = ops::i32_load(vm, 0, l100, 8u32)?;
                    l104 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                    l105 = s_i32_0;
                    ops::i32_store(vm, 0, l105, 0u32, l101)?;
                    ops::i32_store(vm, 0, l105, 4u32, l103)?;
                    ops::i32_store(vm, 0, l105, 8u32, l104)?;
                    l106 = l105;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l106));
                } else {
                }
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, l100, 5u32)?;
            l90 = s_i32_0;
        } else {
        }
    }
    'blk_35: {
        if l90 != 0 {
            s_i32_0 = ops::i32_load(vm, 0, l84, 4u32)?;
            s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 21usize, ops::i64_extend_i32_u(s_i32_0), host)?;
            l107 = s_i32_0;
            l108 = 1114753i64;
            l109 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l110 = s_i32_1;
            ops::i64_store(vm, 0, l110, 0u32, l108)?;
            ops::i64_store(vm, 0, l110, 8u32, l109)?;
            dispatch.call_p_i32_i32_ret_void(vm, c_map, 22usize, l107, l110, host)?;
            l111 = l84;
            l112 = 1i64;
            s_i32_0 = ops::i32_load(vm, 0, l84, 4u32)?;
            l113 = ops::i64_extend_i32_u(s_i32_0);
            'blk_36: {
                if ops::i64_le_u(l112, l113) != 0 {
                    s_i32_1 = ops::i32_load(vm, 0, l111, 4u32)?;
                    s_i32_0 = ops::i64_le_u(l113, ops::i64_extend_i32_u(s_i32_1));
                } else {
                    s_i32_0 = 0i32;
                }
            }
            'blk_37: {
                if s_i32_0 != 0 {
                    l114 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 23usize, l111, l112, l113, host)?;
                    l115 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                    l116 = s_i32_0;
                    ops::i32_store8(vm, 0, l116, 0u32, l114)?;
                    ops::i32_store(vm, 0, l116, 4u32, l115)?;
                    s_i32_0 = l116;
                } else {
                    l117 = 0i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l118 = s_i32_0;
                    ops::i32_store(vm, 0, l118, 0u32, ops::i32_add(l118, 16i32))?;
                    ops::i32_store(vm, 0, l118, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l118, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l118, 12u32, 1i32)?;
                    l119 = l118;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                    l120 = s_i32_0;
                    ops::i32_store8(vm, 0, l120, 0u32, l117)?;
                    ops::i32_store(vm, 0, l120, 4u32, l119)?;
                    s_i32_0 = l120;
                }
            }
            l121 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l121, 0u32)?;
            'blk_38: {
                if s_i32_0 != 0 {
                    vm.deduct_1(host)?;
                    s_i32_0 = ops::i32_load(vm, 0, l121, 4u32)?;
                    l122 = s_i32_0;
                    dispatch.call_p_i32_i32_ret_void(vm, c_map, 24usize, l107, l122, host)?;
                } else {
                }
            }
            vm.deduct_1(host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 25usize, l107, host)?;
            l123 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 26usize, l123, 0i64, host)?;
            l124 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l124, 0u32)?;
            'blk_39: {
                if ops::i32_eq(s_i32_0, 0i32) != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l124, 4u32)?;
                    l125 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 27usize, l1, host)?;
                    l126 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l126, 0u32)?;
                    l1 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l126, 4u32)?;
                    'blk_40: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l127 = 1i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l128 = s_i32_0;
                            ops::i32_store(vm, 0, l128, 0u32, ops::i32_add(l128, 16i32))?;
                            ops::i32_store(vm, 0, l128, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l128, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l128, 12u32, 1i32)?;
                            l129 = l128;
                            s_i32_0 = ops::i32_load(vm, 0, l126, 12u32)?;
                            l130 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                            l131 = s_i32_0;
                            ops::i32_store(vm, 0, l131, 0u32, l127)?;
                            ops::i32_store(vm, 0, l131, 4u32, l129)?;
                            ops::i32_store(vm, 0, l131, 8u32, l130)?;
                            l132 = l131;
                            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l132));
                        } else {
                        }
                    }
                    s_i32_0 = ops::i32_load(vm, 0, l126, 8u32)?;
                    l133 = s_i32_0;
                    l134 = 0i64;
                    s_i32_1 = ops::i32_load(vm, 0, l133, 4u32)?;
                    'blk_41: {
                        if ops::i64_lt_u(l134, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                            l135 = 1i32;
                            s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 28usize, l133, l134, host)?;
                            l136 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                            l137 = s_i32_0;
                            ops::i32_store8(vm, 0, l137, 0u32, l135)?;
                            ops::i32_store(vm, 0, l137, 4u32, l136)?;
                            s_i32_0 = l137;
                        } else {
                            l138 = 0i32;
                            l139 = 0i64;
                            l140 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l141 = s_i32_0;
                            ops::i64_store(vm, 0, l141, 0u32, l139)?;
                            ops::i64_store(vm, 0, l141, 8u32, l140)?;
                            l142 = l141;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                            l143 = s_i32_0;
                            ops::i32_store8(vm, 0, l143, 0u32, l138)?;
                            ops::i32_store(vm, 0, l143, 4u32, l142)?;
                            s_i32_0 = l143;
                        }
                    }
                    l144 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l144, 0u32)?;
                    'blk_42: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l144, 4u32)?;
                            l145 = s_i32_0;
                            s_i32_0 = ops::i32_load(vm, 0, l125, 0u32)?;
                            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 29usize, s_i32_0, l145, host)?;
                            'blk_43: {
                                if s_i32_0 != 0 {
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 85i32, host)?;
                                    l146 = s_i32_0;
                                    ops::i32_store(vm, 0, l146, 0u32, ops::i32_add(l146, 16i32))?;
                                    ops::i32_store(vm, 0, l146, 4u32, 69i32)?;
                                    ops::i32_store(vm, 0, l146, 8u32, 69i32)?;
                                    ops::i32_store(vm, 0, l146, 12u32, 1i32)?;
                                    ops::i64_store(vm, 0, l146, 16u32, 8026576111581163081i64)?;
                                    ops::i64_store(vm, 0, l146, 24u32, 4909051611330737507i64)?;
                                    ops::i64_store(vm, 0, l146, 32u32, 7597607967075475555i64)?;
                                    ops::i64_store(vm, 0, l146, 40u32, 7234299854336630894i64)?;
                                    ops::i64_store(vm, 0, l146, 48u32, 7311146993687011443i64)?;
                                    ops::i64_store(vm, 0, l146, 56u32, 2334102031857971232i64)?;
                                    ops::i64_store(vm, 0, l146, 64u32, 7431059667674167635i64)?;
                                    ops::i64_store(vm, 0, l146, 72u32, 7020675452145525106i64)?;
                                    ops::i32_store8(vm, 0, l146, 80u32, 112i32)?;
                                    ops::i32_store8(vm, 0, l146, 81u32, 115i32)?;
                                    ops::i32_store8(vm, 0, l146, 82u32, 104i32)?;
                                    ops::i32_store8(vm, 0, l146, 83u32, 111i32)?;
                                    ops::i32_store8(vm, 0, l146, 84u32, 116i32)?;
                                    let __t6 = l146;
                                    return dispatch.tail_step_p_i32_ret_i32(c_map, 4usize, __t6);
                                } else {
                                }
                            }
                        } else {
                        }
                    }
                    l147 = l84;
                    s_i64_0 = ops::i64_load(vm, 0, l125, 8u32)?;
                    l148 = s_i64_0;
                    s_i32_0 = ops::i32_load(vm, 0, l84, 4u32)?;
                    l149 = ops::i64_extend_i32_u(s_i32_0);
                    'blk_44: {
                        if ops::i64_le_u(l148, l149) != 0 {
                            s_i32_1 = ops::i32_load(vm, 0, l147, 4u32)?;
                            s_i32_0 = ops::i64_le_u(l149, ops::i64_extend_i32_u(s_i32_1));
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    'blk_45: {
                        if s_i32_0 != 0 {
                            l150 = 1i32;
                            s_i32_0 = dispatch.call_p_i32_i64_i64_ret_i32(vm, c_map, 23usize, l147, l148, l149, host)?;
                            l151 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                            l152 = s_i32_0;
                            ops::i32_store8(vm, 0, l152, 0u32, l150)?;
                            ops::i32_store(vm, 0, l152, 4u32, l151)?;
                            s_i32_0 = l152;
                        } else {
                            l153 = 0i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l154 = s_i32_0;
                            ops::i32_store(vm, 0, l154, 0u32, ops::i32_add(l154, 16i32))?;
                            ops::i32_store(vm, 0, l154, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l154, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l154, 12u32, 1i32)?;
                            l155 = l154;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 8i32, host)?;
                            l156 = s_i32_0;
                            ops::i32_store8(vm, 0, l156, 0u32, l153)?;
                            ops::i32_store(vm, 0, l156, 4u32, l155)?;
                            s_i32_0 = l156;
                        }
                    }
                    l157 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l157, 0u32)?;
                    'blk_46: {
                        if s_i32_0 != 0 {
                            s_i32_0 = ops::i32_load(vm, 0, l157, 4u32)?;
                            l158 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 19usize, l158, host)?;
                        } else {
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l159 = s_i32_0;
                            ops::i32_store(vm, 0, l159, 0u32, ops::i32_add(l159, 16i32))?;
                            ops::i32_store(vm, 0, l159, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l159, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l159, 12u32, 1i32)?;
                            s_i32_0 = l159;
                        }
                    }
                    l84 = s_i32_0;
                } else {
                    s_i32_0 = ops::i32_load(vm, 0, l124, 0u32)?;
                    'blk_47: {
                        if ops::i32_eq(s_i32_0, 1i32) != 0 {
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 75i32, host)?;
                            l160 = s_i32_0;
                            ops::i32_store(vm, 0, l160, 0u32, ops::i32_add(l160, 16i32))?;
                            ops::i32_store(vm, 0, l160, 4u32, 59i32)?;
                            ops::i32_store(vm, 0, l160, 8u32, 59i32)?;
                            ops::i32_store(vm, 0, l160, 12u32, 1i32)?;
                            ops::i64_store(vm, 0, l160, 16u32, 2334106421097295433i64)?;
                            ops::i64_store(vm, 0, l160, 24u32, 2334956330749617516i64)?;
                            ops::i64_store(vm, 0, l160, 32u32, 8315162648046563419i64)?;
                            ops::i64_store(vm, 0, l160, 40u32, 7957695015410037347i64)?;
                            ops::i64_store(vm, 0, l160, 48u32, 7306080439996325981i64)?;
                            ops::i64_store(vm, 0, l160, 56u32, 2338605601487156256i64)?;
                            ops::i64_store(vm, 0, l160, 64u32, 7887319652481655620i64)?;
                            ops::i32_store8(vm, 0, l160, 72u32, 101i32)?;
                            ops::i32_store8(vm, 0, l160, 73u32, 110i32)?;
                            ops::i32_store8(vm, 0, l160, 74u32, 116i32)?;
                            let __t7 = l160;
                            return dispatch.tail_step_p_i32_ret_i32(c_map, 4usize, __t7);
                        } else {
                            s_i32_0 = ops::i32_load(vm, 0, l124, 8u32)?;
                            l161 = s_i32_0;
                            l162 = 1i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l163 = s_i32_0;
                            ops::i32_store(vm, 0, l163, 0u32, ops::i32_add(l163, 16i32))?;
                            ops::i32_store(vm, 0, l163, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l163, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l163, 12u32, 1i32)?;
                            l164 = l163;
                            l165 = l161;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                            l166 = s_i32_0;
                            ops::i32_store(vm, 0, l166, 0u32, l162)?;
                            ops::i32_store(vm, 0, l166, 4u32, l164)?;
                            ops::i32_store(vm, 0, l166, 8u32, l165)?;
                            l167 = l166;
                            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l167));
                        }
                    }
                    return Err(WasmTrap::Unreachable);
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l84, 4u32)?;
            'blk_48: {
                if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 78i32, host)?;
                    l168 = s_i32_0;
                    vm.deduct_1(host)?;
                    ops::i32_store(vm, 0, l168, 0u32, ops::i32_add(l168, 16i32))?;
                    ops::i32_store(vm, 0, l168, 4u32, 62i32)?;
                    ops::i32_store(vm, 0, l168, 8u32, 62i32)?;
                    ops::i32_store(vm, 0, l168, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l168, 16u32, 4909051572709908820i64)?;
                    ops::i64_store(vm, 0, l168, 24u32, 7308626840223228003i64)?;
                    ops::i64_store(vm, 0, l168, 32u32, 7022359143660942446i64)?;
                    ops::i64_store(vm, 0, l168, 40u32, 8749489599638892137i64)?;
                    ops::i64_store(vm, 0, l168, 48u32, 7232620925712097568i64)?;
                    ops::i64_store(vm, 0, l168, 56u32, 7598822069473866597i64)?;
                    ops::i64_store(vm, 0, l168, 64u32, 7935452968665509487i64)?;
                    ops::i32_store8(vm, 0, l168, 72u32, 111i32)?;
                    ops::i32_store8(vm, 0, l168, 73u32, 32i32)?;
                    ops::i32_store8(vm, 0, l168, 74u32, 98i32)?;
                    ops::i32_store8(vm, 0, l168, 75u32, 111i32)?;
                    ops::i32_store8(vm, 0, l168, 76u32, 100i32)?;
                    ops::i32_store8(vm, 0, l168, 77u32, 121i32)?;
                    let __t8 = l168;
                    return dispatch.tail_step_p_i32_ret_i32(c_map, 4usize, __t8);
                } else {
                }
            }
        } else {
        }
    }
    l169 = 1114112i64;
    vm.deduct_1(host)?;
    l170 = 0i64;
    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l171 = s_i32_2;
    ops::i64_store(vm, 0, l171, 0u32, l169)?;
    ops::i64_store(vm, 0, l171, 8u32, l170)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 5usize, l84, 0i64, l171, host)?;
    l172 = s_i32_0;
    l173 = 1116039i64;
    l174 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l175 = s_i32_1;
    ops::i64_store(vm, 0, l175, 0u32, l173)?;
    ops::i64_store(vm, 0, l175, 8u32, l174)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, l172, l175, host)?;
    'blk_49: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 30usize, l84, host)?;
        }
    }
    'blk_50: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 31usize, l1, l84, host)?;
            l176 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l176, 4u32)?;
            'blk_51: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l177 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l178 = s_i32_0;
                    ops::i32_store(vm, 0, l178, 0u32, ops::i32_add(l178, 16i32))?;
                    ops::i32_store(vm, 0, l178, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l178, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l178, 12u32, 1i32)?;
                    l179 = l178;
                    s_i32_0 = ops::i32_load(vm, 0, l176, 8u32)?;
                    l180 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                    l181 = s_i32_0;
                    ops::i32_store(vm, 0, l181, 0u32, l177)?;
                    ops::i32_store(vm, 0, l181, 4u32, l179)?;
                    ops::i32_store(vm, 0, l181, 8u32, l180)?;
                    l182 = l181;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l182));
                } else {
                }
            }
            l183 = 0i32;
            s_i32_0 = ops::i32_load(vm, 0, l176, 8u32)?;
            l184 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l185 = s_i32_0;
            ops::i32_store(vm, 0, l185, 0u32, ops::i32_add(l185, 16i32))?;
            ops::i32_store(vm, 0, l185, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l185, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l185, 12u32, 1i32)?;
            l186 = l185;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l187 = s_i32_0;
            ops::i32_store(vm, 0, l187, 0u32, l183)?;
            ops::i32_store(vm, 0, l187, 4u32, l184)?;
            ops::i32_store(vm, 0, l187, 8u32, l186)?;
            l188 = l187;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l188));
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l84, 4u32)?;
    'blk_52: {
        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 1i64) != 0 {
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 32usize, l1, l172, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 33usize, s_i32_0, host)?;
            l189 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l189, 0u32)?;
            l1 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l189, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, s_i32_0, 2i32, host)?;
            'blk_53: {
                if s_i32_0 != 0 {
                    l190 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l191 = s_i32_0;
                    ops::i32_store(vm, 0, l191, 0u32, ops::i32_add(l191, 16i32))?;
                    ops::i32_store(vm, 0, l191, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l191, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l191, 12u32, 1i32)?;
                    l192 = l191;
                    s_i32_0 = ops::i32_load(vm, 0, l189, 8u32)?;
                    l193 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                    l194 = s_i32_0;
                    ops::i32_store(vm, 0, l194, 0u32, l190)?;
                    ops::i32_store(vm, 0, l194, 4u32, l192)?;
                    ops::i32_store(vm, 0, l194, 8u32, l193)?;
                    l195 = l194;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l195));
                } else {
                }
            }
            s_i32_0 = ops::i32_load8_u(vm, 0, l189, 4u32)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, s_i32_0, 1i32, host)?;
            'blk_54: {
                if s_i32_0 != 0 {
                    s_i32_1 = ops::i32_load(vm, 0, l189, 8u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 31usize, l1, s_i32_1, host)?;
                    l196 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l196, 4u32)?;
                    'blk_55: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l197 = 1i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l198 = s_i32_0;
                            ops::i32_store(vm, 0, l198, 0u32, ops::i32_add(l198, 16i32))?;
                            ops::i32_store(vm, 0, l198, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l198, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l198, 12u32, 1i32)?;
                            l199 = l198;
                            s_i32_0 = ops::i32_load(vm, 0, l196, 8u32)?;
                            l200 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                            l201 = s_i32_0;
                            ops::i32_store(vm, 0, l201, 0u32, l197)?;
                            ops::i32_store(vm, 0, l201, 4u32, l199)?;
                            ops::i32_store(vm, 0, l201, 8u32, l200)?;
                            l202 = l201;
                            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l202));
                        } else {
                        }
                    }
                    l203 = 0i32;
                    s_i32_0 = ops::i32_load(vm, 0, l196, 8u32)?;
                    l204 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l205 = s_i32_0;
                    ops::i32_store(vm, 0, l205, 0u32, ops::i32_add(l205, 16i32))?;
                    ops::i32_store(vm, 0, l205, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l205, 8u32, 0i32)?;
                    vm.deduct_1(host)?;
                    ops::i32_store(vm, 0, l205, 12u32, 1i32)?;
                    l206 = l205;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                    l207 = s_i32_0;
                    ops::i32_store(vm, 0, l207, 0u32, l203)?;
                    ops::i32_store(vm, 0, l207, 4u32, l204)?;
                    ops::i32_store(vm, 0, l207, 8u32, l206)?;
                    l208 = l207;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l208));
                } else {
                }
            }
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 34usize, l1, l172, host)?;
    l209 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l209, 0u32)?;
    l1 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l209, 4u32)?;
    'blk_56: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l210 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l211 = s_i32_0;
            ops::i32_store(vm, 0, l211, 0u32, ops::i32_add(l211, 16i32))?;
            ops::i32_store(vm, 0, l211, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l211, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l211, 12u32, 1i32)?;
            l212 = l211;
            s_i32_0 = ops::i32_load(vm, 0, l209, 12u32)?;
            l213 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l214 = s_i32_0;
            ops::i32_store(vm, 0, l214, 0u32, l210)?;
            ops::i32_store(vm, 0, l214, 4u32, l212)?;
            ops::i32_store(vm, 0, l214, 8u32, l213)?;
            l215 = l214;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l215));
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l209, 8u32)?;
    l216 = s_i32_0;
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 35usize, l216, s_i32_1, host)?;
    'blk_57: {
        if s_i32_0 != 0 {
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 31usize, l1, l84, host)?;
            l217 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l217, 4u32)?;
            'blk_58: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l218 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    vm.deduct_1(host)?;
                    l219 = s_i32_0;
                    ops::i32_store(vm, 0, l219, 0u32, ops::i32_add(l219, 16i32))?;
                    ops::i32_store(vm, 0, l219, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l219, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l219, 12u32, 1i32)?;
                    l220 = l219;
                    s_i32_0 = ops::i32_load(vm, 0, l217, 8u32)?;
                    l221 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                    l222 = s_i32_0;
                    ops::i32_store(vm, 0, l222, 0u32, l218)?;
                    ops::i32_store(vm, 0, l222, 4u32, l220)?;
                    ops::i32_store(vm, 0, l222, 8u32, l221)?;
                    l223 = l222;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l223));
                } else {
                }
            }
            l224 = 0i32;
            s_i32_0 = ops::i32_load(vm, 0, l217, 8u32)?;
            vm.deduct_1(host)?;
            l225 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l226 = s_i32_0;
            ops::i32_store(vm, 0, l226, 0u32, ops::i32_add(l226, 16i32))?;
            ops::i32_store(vm, 0, l226, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l226, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l226, 12u32, 1i32)?;
            l227 = l226;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l228 = s_i32_0;
            ops::i32_store(vm, 0, l228, 0u32, l224)?;
            ops::i32_store(vm, 0, l228, 4u32, l225)?;
            ops::i32_store(vm, 0, l228, 8u32, l227)?;
            l229 = l228;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l229));
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 27usize, l1, host)?;
    l230 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l230, 0u32)?;
    l1 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l230, 4u32)?;
    'blk_59: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l231 = 1i32;
            vm.deduct_1(host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l232 = s_i32_0;
            ops::i32_store(vm, 0, l232, 0u32, ops::i32_add(l232, 16i32))?;
            ops::i32_store(vm, 0, l232, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l232, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l232, 12u32, 1i32)?;
            l233 = l232;
            s_i32_0 = ops::i32_load(vm, 0, l230, 12u32)?;
            l234 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l235 = s_i32_0;
            ops::i32_store(vm, 0, l235, 0u32, l231)?;
            ops::i32_store(vm, 0, l235, 4u32, l233)?;
            ops::i32_store(vm, 0, l235, 8u32, l234)?;
            l236 = l235;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l236));
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l230, 8u32)?;
    vm.deduct_1(host)?;
    s_i32_0 = ops::i32_load(vm, 0, s_i32_0, 4u32)?;
    'blk_60: {
        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 80i32, host)?;
            l237 = s_i32_0;
            ops::i32_store(vm, 0, l237, 0u32, ops::i32_add(l237, 16i32))?;
            ops::i32_store(vm, 0, l237, 4u32, 64i32)?;
            ops::i32_store(vm, 0, l237, 8u32, 64i32)?;
            ops::i32_store(vm, 0, l237, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l237, 16u32, 4932693271981748035i64)?;
            ops::i64_store(vm, 0, l237, 24u32, 6081951220957991779i64)?;
            ops::i64_store(vm, 0, l237, 32u32, 7309940799635019631i64)?;
            ops::i64_store(vm, 0, l237, 40u32, 6998720700482155889i64)?;
            ops::i64_store(vm, 0, l237, 48u32, 8101242550510120480i64)?;
            ops::i64_store(vm, 0, l237, 56u32, 7310595060052031860i64)?;
            ops::i64_store(vm, 0, l237, 64u32, 2335239970625101933i64)?;
            ops::i64_store(vm, 0, l237, 72u32, 8390039475830484595i64)?;
            let __t9 = l237;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 4usize, __t9);
        } else {
        }
    }
    l238 = 0i32;
    l239 = l216;
    s_i32_0 = ops::i32_load(vm, 0, l239, 0u32)?;
    l240 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l239, 4u32)?;
    l241 = s_i32_0;
    l242 = 0i32;
    'blk_61: {
        'blk_62: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l242, l241) != 0 {
                break 'blk_61;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l240, ops::i32_mul(l242, 4i32)), 0u32)?;
            l243 = s_i32_0;
            'blk_63: {
                s_i32_1 = vm.get_mapped_i32(g_map, 2usize)?;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 36usize, l243, s_i32_1, host)?;
                'blk_64: {
                    if s_i32_0 != 0 {
                        l238 = 1i32;
                    } else {
                    }
                }
            }
            l242 = ops::i32_add(l242, 1i32);
            continue 'blk_62;
            break 'blk_62;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l245 = s_i32_0;
    ops::i32_store(vm, 0, l245, 0u32, ops::i32_add(l245, 16i32))?;
    ops::i32_store(vm, 0, l245, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l245, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l245, 12u32, 1i32)?;
    l244 = l245;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l247 = s_i32_0;
    ops::i32_store(vm, 0, l247, 0u32, ops::i32_add(l247, 16i32))?;
    ops::i32_store(vm, 0, l247, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l247, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l247, 12u32, 1i32)?;
    l246 = l247;
    'blk_65: {
        if l238 != 0 {
            l248 = 1116039i64;
            l249 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l250 = s_i32_2;
            ops::i64_store(vm, 0, l250, 0u32, l248)?;
            ops::i64_store(vm, 0, l250, 8u32, l249)?;
            s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 37usize, l1, l216, l250, host)?;
            l251 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l251, 0u32)?;
            l1 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l251, 4u32)?;
            'blk_66: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l252 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l253 = s_i32_0;
                    ops::i32_store(vm, 0, l253, 0u32, ops::i32_add(l253, 16i32))?;
                    ops::i32_store(vm, 0, l253, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l253, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l253, 12u32, 1i32)?;
                    l254 = l253;
                    s_i32_0 = ops::i32_load(vm, 0, l251, 12u32)?;
                    l255 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                    l256 = s_i32_0;
                    ops::i32_store(vm, 0, l256, 0u32, l252)?;
                    ops::i32_store(vm, 0, l256, 4u32, l254)?;
                    ops::i32_store(vm, 0, l256, 8u32, l255)?;
                    l257 = l256;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l257));
                } else {
                }
            }
            s_i32_0 = ops::i32_load(vm, 0, l251, 8u32)?;
            l244 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l244, 4u32)?;
            'blk_67: {
                if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 38usize, l1, host)?;
                    l258 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l258, 0u32)?;
                    l1 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l258, 4u32)?;
                    'blk_68: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l259 = 1i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l260 = s_i32_0;
                            ops::i32_store(vm, 0, l260, 0u32, ops::i32_add(l260, 16i32))?;
                            ops::i32_store(vm, 0, l260, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l260, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l260, 12u32, 1i32)?;
                            l261 = l260;
                            s_i32_0 = ops::i32_load(vm, 0, l258, 12u32)?;
                            l262 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                            l263 = s_i32_0;
                            ops::i32_store(vm, 0, l263, 0u32, l259)?;
                            ops::i32_store(vm, 0, l263, 4u32, l261)?;
                            ops::i32_store(vm, 0, l263, 8u32, l262)?;
                            l264 = l263;
                            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l264));
                        } else {
                        }
                    }
                    s_i32_0 = ops::i32_load(vm, 0, l258, 8u32)?;
                    l246 = s_i32_0;
                    l265 = 1116039i64;
                    l266 = 0i64;
                    s_i32_3 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l267 = s_i32_3;
                    ops::i64_store(vm, 0, l267, 0u32, l265)?;
                    ops::i64_store(vm, 0, l267, 8u32, l266)?;
                    s_i32_0 = dispatch.call_p_i32_i32_i32_i32_ret_i32(vm, c_map, 39usize, l1, l246, l216, l267, host)?;
                    l268 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l268, 0u32)?;
                    l1 = s_i32_0;
                    s_i32_0 = ops::i32_load8_u(vm, 0, l268, 4u32)?;
                    'blk_69: {
                        if ops::i32_eqz(s_i32_0) != 0 {
                            l269 = 1i32;
                            vm.deduct_1(host)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l270 = s_i32_0;
                            ops::i32_store(vm, 0, l270, 0u32, ops::i32_add(l270, 16i32))?;
                            ops::i32_store(vm, 0, l270, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l270, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l270, 12u32, 1i32)?;
                            l271 = l270;
                            s_i32_0 = ops::i32_load(vm, 0, l268, 12u32)?;
                            l272 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                            l273 = s_i32_0;
                            ops::i32_store(vm, 0, l273, 0u32, l269)?;
                            ops::i32_store(vm, 0, l273, 4u32, l271)?;
                            ops::i32_store(vm, 0, l273, 8u32, l272)?;
                            l274 = l273;
                            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l274));
                        } else {
                        }
                    }
                    s_i32_0 = ops::i32_load(vm, 0, l268, 8u32)?;
                    vm.deduct_1(host)?;
                    l244 = s_i32_0;
                } else {
                }
            }
        } else {
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l244, 4u32)?;
    'blk_70: {
        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
            s_i32_4 = vm.get_mapped_i32(g_map, 0usize)?;
            s_i32_6 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l275 = s_i32_6;
            ops::i32_store(vm, 0, l275, 0u32, ops::i32_add(l275, 16i32))?;
            ops::i32_store(vm, 0, l275, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l275, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l275, 12u32, 1i32)?;
            s_i32_0 = dispatch.call_p_i32_i32_i64_i32_i32_i64_i32_ret_i32(vm, c_map, 40usize, l1, l84, 0i64, 0i32, s_i32_4, 0i64, l275, host)?;
            l276 = s_i32_0;
            s_i32_0 = ops::i32_load(vm, 0, l276, 0u32)?;
            l1 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l276, 4u32)?;
            'blk_71: {
                if ops::i32_eqz(s_i32_0) != 0 {
                    l277 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l278 = s_i32_0;
                    ops::i32_store(vm, 0, l278, 0u32, ops::i32_add(l278, 16i32))?;
                    ops::i32_store(vm, 0, l278, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l278, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l278, 12u32, 1i32)?;
                    l279 = l278;
                    s_i32_0 = ops::i32_load(vm, 0, l276, 24u32)?;
                    l280 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                    l281 = s_i32_0;
                    ops::i32_store(vm, 0, l281, 0u32, l277)?;
                    ops::i32_store(vm, 0, l281, 4u32, l279)?;
                    ops::i32_store(vm, 0, l281, 8u32, l280)?;
                    l282 = l281;
                    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l282));
                } else {
                }
            }
            l283 = 0i32;
            vm.deduct_1(host)?;
            s_i32_0 = ops::i32_load(vm, 0, l276, 8u32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 41usize, s_i32_0, host)?;
            l284 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l285 = s_i32_0;
            ops::i32_store(vm, 0, l285, 0u32, ops::i32_add(l285, 16i32))?;
            ops::i32_store(vm, 0, l285, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l285, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l285, 12u32, 1i32)?;
            l286 = l285;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l287 = s_i32_0;
            ops::i32_store(vm, 0, l287, 0u32, l283)?;
            ops::i32_store(vm, 0, l287, 4u32, l284)?;
            ops::i32_store(vm, 0, l287, 8u32, l286)?;
            l288 = l287;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l288));
        } else {
        }
    }
    l289 = l84;
    l290 = l244;
    s_i32_0 = ops::i32_load(vm, 0, l290, 0u32)?;
    l291 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l290, 4u32)?;
    l292 = s_i32_0;
    l293 = 0i32;
    'blk_72: {
        'blk_73: loop {
            vm.deduct_1(host)?;
            if ops::i32_ge_u(l293, l292) != 0 {
                break 'blk_72;
            }
            s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l291, ops::i32_mul(l293, 4i32)), 0u32)?;
            l294 = s_i32_0;
            'blk_74: {
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 19usize, l289, host)?;
                l295 = s_i32_0;
                s_i32_2 = vm.get_mapped_i32(g_map, 0usize)?;
                s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 5usize, l295, 0i64, s_i32_2, host)?;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, s_i32_0, host)?;
                l296 = s_i32_0;
                s_i32_0 = ops::i32_load(vm, 0, l294, 12u32)?;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, s_i32_0, host)?;
                l297 = ops::i32_eq(s_i32_0, 1927i32);
                l298 = ops::i32_eq(l296, 2192i32);
                s_i32_0 = ops::i32_load(vm, 0, l294, 8u32)?;
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, s_i32_0, host)?;
                l299 = ops::i32_eq(s_i32_0, 2221i32);
                'blk_75: {
                    if ops::i32_eq(l296, 2221i32) != 0 {
                        s_i32_0 = 1i32;
                    } else {
                        s_i32_0 = ops::i32_eq(l296, 2192i32);
                    }
                }
                l300 = s_i32_0;
                l301 = l289;
                'blk_76: {
                    if l297 != 0 {
                        s_i32_0 = l298;
                    } else {
                        s_i32_0 = 0i32;
                    }
                }
                'blk_77: {
                    if s_i32_0 != 0 {
                        s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 42usize, l1, l289, 0i32, host)?;
                        l302 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l302, 0u32)?;
                        l1 = s_i32_0;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l302, 4u32)?;
                        'blk_78: {
                            if ops::i32_eqz(s_i32_0) != 0 {
                                l303 = 1i32;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                l304 = s_i32_0;
                                ops::i32_store(vm, 0, l304, 0u32, ops::i32_add(l304, 16i32))?;
                                ops::i32_store(vm, 0, l304, 4u32, 0i32)?;
                                ops::i32_store(vm, 0, l304, 8u32, 0i32)?;
                                ops::i32_store(vm, 0, l304, 12u32, 1i32)?;
                                l305 = l304;
                                s_i32_0 = ops::i32_load(vm, 0, l302, 8u32)?;
                                l306 = s_i32_0;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                                l307 = s_i32_0;
                                ops::i32_store(vm, 0, l307, 0u32, l303)?;
                                ops::i32_store(vm, 0, l307, 4u32, l305)?;
                                ops::i32_store(vm, 0, l307, 8u32, l306)?;
                                l308 = l307;
                                return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l308));
                            } else {
                            }
                        }
                        s_i32_1 = ops::i32_load(vm, 0, l302, 8u32)?;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 43usize, l1, s_i32_1, host)?;
                        l309 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l309, 0u32)?;
                        l1 = s_i32_0;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l309, 4u32)?;
                        'blk_79: {
                            if ops::i32_eqz(s_i32_0) != 0 {
                                l310 = 1i32;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                l311 = s_i32_0;
                                ops::i32_store(vm, 0, l311, 0u32, ops::i32_add(l311, 16i32))?;
                                ops::i32_store(vm, 0, l311, 4u32, 0i32)?;
                                ops::i32_store(vm, 0, l311, 8u32, 0i32)?;
                                ops::i32_store(vm, 0, l311, 12u32, 1i32)?;
                                l312 = l311;
                                s_i32_0 = ops::i32_load(vm, 0, l309, 8u32)?;
                                l313 = s_i32_0;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                                l314 = s_i32_0;
                                ops::i32_store(vm, 0, l314, 0u32, l310)?;
                                ops::i32_store(vm, 0, l314, 4u32, l312)?;
                                ops::i32_store(vm, 0, l314, 8u32, l313)?;
                                l315 = l314;
                                return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l315));
                            } else {
                            }
                        }
                        s_i32_0 = ops::i32_load(vm, 0, l309, 8u32)?;
                        l301 = s_i32_0;
                    } else {
                        'blk_80: {
                            if l299 != 0 {
                                s_i32_0 = l300;
                            } else {
                                s_i32_0 = 0i32;
                            }
                        }
                        'blk_81: {
                            if s_i32_0 != 0 {
                                s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 42usize, l1, l289, 1i32, host)?;
                                l316 = s_i32_0;
                                s_i32_0 = ops::i32_load(vm, 0, l316, 0u32)?;
                                l1 = s_i32_0;
                                s_i32_0 = ops::i32_load8_u(vm, 0, l316, 4u32)?;
                                'blk_82: {
                                    if ops::i32_eqz(s_i32_0) != 0 {
                                        l317 = 1i32;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                        l318 = s_i32_0;
                                        ops::i32_store(vm, 0, l318, 0u32, ops::i32_add(l318, 16i32))?;
                                        ops::i32_store(vm, 0, l318, 4u32, 0i32)?;
                                        ops::i32_store(vm, 0, l318, 8u32, 0i32)?;
                                        ops::i32_store(vm, 0, l318, 12u32, 1i32)?;
                                        l319 = l318;
                                        s_i32_0 = ops::i32_load(vm, 0, l316, 8u32)?;
                                        l320 = s_i32_0;
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                                        l321 = s_i32_0;
                                        ops::i32_store(vm, 0, l321, 0u32, l317)?;
                                        ops::i32_store(vm, 0, l321, 4u32, l319)?;
                                        ops::i32_store(vm, 0, l321, 8u32, l320)?;
                                        l322 = l321;
                                        return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l322));
                                    } else {
                                    }
                                }
                                s_i32_0 = ops::i32_load(vm, 0, l316, 8u32)?;
                                l301 = s_i32_0;
                            } else {
                            }
                        }
                    }
                }
                s_i32_0 = ops::i32_load8_u(vm, 0, l294, 18u32)?;
                s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, s_i32_0, 0i32, host)?;
                'blk_83: {
                    if s_i32_0 != 0 {
                        s_i32_0 = ops::i32_load8_u(vm, 0, l294, 19u32)?;
                        'blk_84: {
                            if s_i32_0 != 0 {
                                s_i32_1 = ops::i32_load(vm, 0, l294, 24u32)?;
                                s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 44usize, l1, s_i32_1, l301, host)?;
                            } else {
                                s_i32_1 = ops::i32_load(vm, 0, l294, 20u32)?;
                                s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 45usize, l1, s_i32_1, l301, host)?;
                            }
                        }
                        l323 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l323, 0u32)?;
                        l1 = s_i32_0;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l323, 4u32)?;
                        'blk_85: {
                            if ops::i32_eqz(s_i32_0) != 0 {
                                l324 = 1i32;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                l325 = s_i32_0;
                                ops::i32_store(vm, 0, l325, 0u32, ops::i32_add(l325, 16i32))?;
                                ops::i32_store(vm, 0, l325, 4u32, 0i32)?;
                                ops::i32_store(vm, 0, l325, 8u32, 0i32)?;
                                ops::i32_store(vm, 0, l325, 12u32, 1i32)?;
                                l326 = l325;
                                s_i32_0 = ops::i32_load(vm, 0, l323, 8u32)?;
                                l327 = s_i32_0;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                                l328 = s_i32_0;
                                ops::i32_store(vm, 0, l328, 0u32, l324)?;
                                ops::i32_store(vm, 0, l328, 4u32, l326)?;
                                ops::i32_store(vm, 0, l328, 8u32, l327)?;
                                l329 = l328;
                                return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l329));
                            } else {
                            }
                        }
                        s_i32_0 = ops::i32_load(vm, 0, l323, 8u32)?;
                        l289 = s_i32_0;
                    } else {
                        l330 = 0i32;
                        l331 = 0i32;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                        l333 = s_i32_0;
                        ops::i32_store(vm, 0, l333, 0u32, ops::i32_add(l333, 16i32))?;
                        ops::i32_store(vm, 0, l333, 4u32, 0i32)?;
                        ops::i32_store(vm, 0, l333, 8u32, 0i32)?;
                        ops::i32_store(vm, 0, l333, 12u32, 1i32)?;
                        l332 = l333;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                        l335 = s_i32_0;
                        ops::i32_store(vm, 0, l335, 0u32, ops::i32_add(l335, 16i32))?;
                        ops::i32_store(vm, 0, l335, 4u32, 0i32)?;
                        ops::i32_store(vm, 0, l335, 8u32, 0i32)?;
                        ops::i32_store(vm, 0, l335, 12u32, 1i32)?;
                        l334 = l335;
                        l336 = l244;
                        s_i32_0 = ops::i32_load(vm, 0, l336, 0u32)?;
                        l337 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l336, 4u32)?;
                        l338 = s_i32_0;
                        l339 = 0i32;
                        'blk_86: {
                            'blk_87: loop {
                                vm.deduct_1(host)?;
                                if ops::i32_ge_u(l339, l338) != 0 {
                                    break 'blk_86;
                                }
                                s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l337, ops::i32_mul(l339, 4i32)), 0u32)?;
                                l340 = s_i32_0;
                                'blk_88: {
                                    s_i32_0 = ops::i32_load8_u(vm, 0, l340, 18u32)?;
                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, s_i32_0, 0i32, host)?;
                                    'blk_89: {
                                        if s_i32_0 != 0 {
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l340, 17u32)?;
                                            'blk_90: {
                                                if s_i32_0 != 0 {
                                                    s_i32_0 = ops::i32_load(vm, 0, l340, 8u32)?;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, s_i32_0, host)?;
                                                    'blk_91: {
                                                        if ops::i32_eq(s_i32_0, 2192i32) != 0 {
                                                            s_i32_0 = ops::i32_load(vm, 0, l340, 12u32)?;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, s_i32_0, host)?;
                                                            s_i32_0 = ops::i32_eq(s_i32_0, 1927i32);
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
                                    'blk_92: {
                                        if s_i32_0 != 0 {
                                            l330 = 1i32;
                                            s_i32_0 = ops::i32_load8_u(vm, 0, l340, 19u32)?;
                                            l331 = s_i32_0;
                                            s_i32_0 = ops::i32_load(vm, 0, l340, 20u32)?;
                                            l332 = s_i32_0;
                                            s_i32_0 = ops::i32_load(vm, 0, l340, 24u32)?;
                                            l334 = s_i32_0;
                                            break 'blk_86;
                                        } else {
                                        }
                                    }
                                }
                                l339 = ops::i32_add(l339, 1i32);
                                continue 'blk_87;
                                break 'blk_87;
                            }
                        }
                        'blk_93: {
                            if ops::i32_eqz(l330) != 0 {
                                s_i32_0 = ops::i32_load(vm, 0, l246, 4u32)?;
                                'blk_94: {
                                    if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
                                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 38usize, l1, host)?;
                                        l341 = s_i32_0;
                                        s_i32_0 = ops::i32_load(vm, 0, l341, 0u32)?;
                                        l1 = s_i32_0;
                                        s_i32_0 = ops::i32_load8_u(vm, 0, l341, 4u32)?;
                                        'blk_95: {
                                            if ops::i32_eqz(s_i32_0) != 0 {
                                                l342 = 1i32;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                l343 = s_i32_0;
                                                ops::i32_store(vm, 0, l343, 0u32, ops::i32_add(l343, 16i32))?;
                                                ops::i32_store(vm, 0, l343, 4u32, 0i32)?;
                                                ops::i32_store(vm, 0, l343, 8u32, 0i32)?;
                                                ops::i32_store(vm, 0, l343, 12u32, 1i32)?;
                                                l344 = l343;
                                                vm.deduct_1(host)?;
                                                s_i32_0 = ops::i32_load(vm, 0, l341, 12u32)?;
                                                l345 = s_i32_0;
                                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                                                l346 = s_i32_0;
                                                ops::i32_store(vm, 0, l346, 0u32, l342)?;
                                                ops::i32_store(vm, 0, l346, 4u32, l344)?;
                                                ops::i32_store(vm, 0, l346, 8u32, l345)?;
                                                l347 = l346;
                                                return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l347));
                                            } else {
                                            }
                                        }
                                        s_i32_0 = ops::i32_load(vm, 0, l341, 8u32)?;
                                        l246 = s_i32_0;
                                    } else {
                                    }
                                }
                                l348 = l246;
                                s_i32_0 = ops::i32_load(vm, 0, l348, 0u32)?;
                                l349 = s_i32_0;
                                s_i32_0 = ops::i32_load(vm, 0, l348, 4u32)?;
                                l350 = s_i32_0;
                                l351 = 0i32;
                                'blk_96: {
                                    'blk_97: loop {
                                        vm.deduct_1(host)?;
                                        if ops::i32_ge_u(l351, l350) != 0 {
                                            break 'blk_96;
                                        }
                                        s_i32_0 = ops::i32_load(vm, 0, ops::i32_add(l349, ops::i32_mul(l351, 4i32)), 0u32)?;
                                        l352 = s_i32_0;
                                        'blk_98: {
                                            s_i32_0 = ops::i32_load(vm, 0, l352, 8u32)?;
                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, s_i32_0, host)?;
                                            'blk_99: {
                                                if ops::i32_eq(s_i32_0, 2192i32) != 0 {
                                                    s_i32_0 = ops::i32_load(vm, 0, l352, 12u32)?;
                                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 15usize, s_i32_0, host)?;
                                                    s_i32_0 = ops::i32_eq(s_i32_0, 1927i32);
                                                } else {
                                                    s_i32_0 = 0i32;
                                                }
                                            }
                                            'blk_100: {
                                                if s_i32_0 != 0 {
                                                    s_i32_1 = ops::i32_load(vm, 0, l352, 0u32)?;
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 32usize, l1, s_i32_1, host)?;
                                                    l353 = s_i32_0;
                                                    s_i32_0 = ops::i32_load(vm, 0, l353, 0u32)?;
                                                    l1 = s_i32_0;
                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l353, 4u32)?;
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, s_i32_0, 2i32, host)?;
                                                    'blk_101: {
                                                        if s_i32_0 != 0 {
                                                            l354 = 1i32;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                                            l355 = s_i32_0;
                                                            ops::i32_store(vm, 0, l355, 0u32, ops::i32_add(l355, 16i32))?;
                                                            ops::i32_store(vm, 0, l355, 4u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l355, 8u32, 0i32)?;
                                                            ops::i32_store(vm, 0, l355, 12u32, 1i32)?;
                                                            l356 = l355;
                                                            s_i32_0 = ops::i32_load(vm, 0, l353, 8u32)?;
                                                            l357 = s_i32_0;
                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                                                            l358 = s_i32_0;
                                                            ops::i32_store(vm, 0, l358, 0u32, l354)?;
                                                            ops::i32_store(vm, 0, l358, 4u32, l356)?;
                                                            ops::i32_store(vm, 0, l358, 8u32, l357)?;
                                                            l359 = l358;
                                                            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l359));
                                                        } else {
                                                        }
                                                    }
                                                    s_i32_0 = ops::i32_load8_u(vm, 0, l353, 4u32)?;
                                                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 11usize, s_i32_0, 1i32, host)?;
                                                    'blk_102: {
                                                        if s_i32_0 != 0 {
                                                            l330 = 1i32;
                                                            s_i32_0 = ops::i32_load8_u(vm, 0, l353, 5u32)?;
                                                            l331 = s_i32_0;
                                                            s_i32_0 = ops::i32_load(vm, 0, l353, 8u32)?;
                                                            l332 = s_i32_0;
                                                            s_i32_0 = ops::i32_load(vm, 0, l353, 12u32)?;
                                                            l334 = s_i32_0;
                                                            break 'blk_96;
                                                        } else {
                                                        }
                                                    }
                                                } else {
                                                }
                                            }
                                        }
                                        l351 = ops::i32_add(l351, 1i32);
                                        continue 'blk_97;
                                        break 'blk_97;
                                    }
                                }
                            } else {
                            }
                        }
                        'blk_103: {
                            if ops::i32_eqz(l330) != 0 {
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 81i32, host)?;
                                l360 = s_i32_0;
                                vm.deduct_1(host)?;
                                ops::i32_store(vm, 0, l360, 0u32, ops::i32_add(l360, 16i32))?;
                                ops::i32_store(vm, 0, l360, 4u32, 65i32)?;
                                ops::i32_store(vm, 0, l360, 8u32, 65i32)?;
                                ops::i32_store(vm, 0, l360, 12u32, 1i32)?;
                                ops::i64_store(vm, 0, l360, 16u32, 8532478939210215246i64)?;
                                ops::i64_store(vm, 0, l360, 24u32, 5504919787791392869i64)?;
                                ops::i64_store(vm, 0, l360, 32u32, 5571869006667674669i64)?;
                                ops::i64_store(vm, 0, l360, 40u32, 8390880615077995296i64)?;
                                ops::i64_store(vm, 0, l360, 48u32, 7236850772546187877i64)?;
                                ops::i64_store(vm, 0, l360, 56u32, 8391183928654719264i64)?;
                                ops::i64_store(vm, 0, l360, 64u32, 7525622121320443237i64)?;
                                ops::i64_store(vm, 0, l360, 72u32, 8027793262296068896i64)?;
                                ops::i32_store8(vm, 0, l360, 80u32, 116i32)?;
                                let __t10 = l360;
                                return dispatch.tail_step_p_i32_ret_i32(c_map, 4usize, __t10);
                            } else {
                            }
                        }
                        s_i32_0 = ops::i32_load(vm, 0, l294, 0u32)?;
                        s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 46usize, s_i32_0, host)?;
                        l361 = s_i32_0;
                        vm.deduct_1(host)?;
                        s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 42usize, l1, l361, 0i32, host)?;
                        l362 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l362, 0u32)?;
                        l1 = s_i32_0;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l362, 4u32)?;
                        'blk_104: {
                            if ops::i32_eqz(s_i32_0) != 0 {
                                l363 = 1i32;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                l364 = s_i32_0;
                                ops::i32_store(vm, 0, l364, 0u32, ops::i32_add(l364, 16i32))?;
                                ops::i32_store(vm, 0, l364, 4u32, 0i32)?;
                                ops::i32_store(vm, 0, l364, 8u32, 0i32)?;
                                ops::i32_store(vm, 0, l364, 12u32, 1i32)?;
                                l365 = l364;
                                s_i32_0 = ops::i32_load(vm, 0, l362, 8u32)?;
                                l366 = s_i32_0;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                                l367 = s_i32_0;
                                ops::i32_store(vm, 0, l367, 0u32, l363)?;
                                ops::i32_store(vm, 0, l367, 4u32, l365)?;
                                ops::i32_store(vm, 0, l367, 8u32, l366)?;
                                l368 = l367;
                                return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l368));
                            } else {
                            }
                        }
                        s_i32_1 = ops::i32_load(vm, 0, l362, 8u32)?;
                        s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 43usize, l1, s_i32_1, host)?;
                        l369 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l369, 0u32)?;
                        l1 = s_i32_0;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l369, 4u32)?;
                        'blk_105: {
                            if ops::i32_eqz(s_i32_0) != 0 {
                                l370 = 1i32;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                l371 = s_i32_0;
                                ops::i32_store(vm, 0, l371, 0u32, ops::i32_add(l371, 16i32))?;
                                ops::i32_store(vm, 0, l371, 4u32, 0i32)?;
                                ops::i32_store(vm, 0, l371, 8u32, 0i32)?;
                                ops::i32_store(vm, 0, l371, 12u32, 1i32)?;
                                l372 = l371;
                                s_i32_0 = ops::i32_load(vm, 0, l369, 8u32)?;
                                l373 = s_i32_0;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                                l374 = s_i32_0;
                                ops::i32_store(vm, 0, l374, 0u32, l370)?;
                                ops::i32_store(vm, 0, l374, 4u32, l372)?;
                                ops::i32_store(vm, 0, l374, 8u32, l373)?;
                                l375 = l374;
                                return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l375));
                            } else {
                            }
                        }
                        'blk_106: {
                            if l331 != 0 {
                                s_i32_2 = ops::i32_load(vm, 0, l369, 8u32)?;
                                s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 47usize, l1, l334, s_i32_2, host)?;
                            } else {
                                s_i32_2 = ops::i32_load(vm, 0, l369, 8u32)?;
                                s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 48usize, l1, l332, s_i32_2, host)?;
                            }
                        }
                        l376 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l376, 0u32)?;
                        l1 = s_i32_0;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l376, 4u32)?;
                        'blk_107: {
                            if ops::i32_eqz(s_i32_0) != 0 {
                                l377 = 1i32;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                l378 = s_i32_0;
                                ops::i32_store(vm, 0, l378, 0u32, ops::i32_add(l378, 16i32))?;
                                ops::i32_store(vm, 0, l378, 4u32, 0i32)?;
                                ops::i32_store(vm, 0, l378, 8u32, 0i32)?;
                                ops::i32_store(vm, 0, l378, 12u32, 1i32)?;
                                l379 = l378;
                                s_i32_0 = ops::i32_load(vm, 0, l376, 12u32)?;
                                l380 = s_i32_0;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                                l381 = s_i32_0;
                                ops::i32_store(vm, 0, l381, 0u32, l377)?;
                                ops::i32_store(vm, 0, l381, 4u32, l379)?;
                                ops::i32_store(vm, 0, l381, 8u32, l380)?;
                                l382 = l381;
                                return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l382));
                            } else {
                            }
                        }
                        s_i32_1 = ops::i32_load(vm, 0, l376, 8u32)?;
                        s_i32_0 = dispatch.call_p_i32_i32_i32_ret_i32(vm, c_map, 44usize, l1, s_i32_1, l301, host)?;
                        l383 = s_i32_0;
                        s_i32_0 = ops::i32_load(vm, 0, l383, 0u32)?;
                        l1 = s_i32_0;
                        s_i32_0 = ops::i32_load8_u(vm, 0, l383, 4u32)?;
                        'blk_108: {
                            if ops::i32_eqz(s_i32_0) != 0 {
                                l384 = 1i32;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                l385 = s_i32_0;
                                ops::i32_store(vm, 0, l385, 0u32, ops::i32_add(l385, 16i32))?;
                                ops::i32_store(vm, 0, l385, 4u32, 0i32)?;
                                ops::i32_store(vm, 0, l385, 8u32, 0i32)?;
                                ops::i32_store(vm, 0, l385, 12u32, 1i32)?;
                                l386 = l385;
                                s_i32_0 = ops::i32_load(vm, 0, l383, 8u32)?;
                                l387 = s_i32_0;
                                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                                l388 = s_i32_0;
                                ops::i32_store(vm, 0, l388, 0u32, l384)?;
                                ops::i32_store(vm, 0, l388, 4u32, l386)?;
                                ops::i32_store(vm, 0, l388, 8u32, l387)?;
                                l389 = l388;
                                return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l389));
                            } else {
                            }
                        }
                        s_i32_0 = ops::i32_load(vm, 0, l383, 8u32)?;
                        l289 = s_i32_0;
                    }
                }
            }
            l293 = ops::i32_add(l293, 1i32);
            continue 'blk_73;
            break 'blk_73;
        }
    }
    s_i32_0 = ops::i32_load(vm, 0, l289, 4u32)?;
    l390 = ops::i64_extend_i32_u(s_i32_0);
    'blk_109: {
        if ops::i64_ge_u(l390, 2i64) != 0 {
            l391 = 1114112i64;
            l392 = 0i64;
            s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l393 = s_i32_2;
            ops::i64_store(vm, 0, l393, 0u32, l391)?;
            ops::i64_store(vm, 0, l393, 8u32, l392)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 5usize, l289, 0i64, l393, host)?;
            l394 = 1116039i64;
            l395 = 0i64;
            s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l396 = s_i32_1;
            ops::i64_store(vm, 0, l396, 0u32, l394)?;
            ops::i64_store(vm, 0, l396, 8u32, l395)?;
            s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, l396, host)?;
            'blk_110: {
                if s_i32_0 != 0 {
                    l397 = 1114112i64;
                    l398 = 0i64;
                    s_i32_2 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l399 = s_i32_2;
                    ops::i64_store(vm, 0, l399, 0u32, l397)?;
                    ops::i64_store(vm, 0, l399, 8u32, l398)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 5usize, l289, ops::i64_sub(l390, 1i64), l399, host)?;
                    l400 = 1116040i64;
                    vm.deduct_1(host)?;
                    l401 = 0i64;
                    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l402 = s_i32_1;
                    ops::i64_store(vm, 0, l402, 0u32, l400)?;
                    ops::i64_store(vm, 0, l402, 8u32, l401)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 7usize, s_i32_0, l402, host)?;
                } else {
                    s_i32_0 = 0i32;
                }
            }
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_111: {
        if s_i32_0 != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 30usize, l289, host)?;
        }
    }
    l403 = s_i32_0;
    'blk_112: {
        if ops::i32_eqz(l403) != 0 {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 87i32, host)?;
            l404 = s_i32_0;
            ops::i32_store(vm, 0, l404, 0u32, ops::i32_add(l404, 16i32))?;
            ops::i32_store(vm, 0, l404, 4u32, 71i32)?;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l404, 8u32, 71i32)?;
            ops::i32_store(vm, 0, l404, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l404, 16u32, 7310593875233369923i64)?;
            ops::i64_store(vm, 0, l404, 24u32, 2336921123735937138i64)?;
            ops::i64_store(vm, 0, l404, 32u32, 2338616625292667236i64)?;
            ops::i64_store(vm, 0, l404, 40u32, 8511910087750151525i64)?;
            ops::i64_store(vm, 0, l404, 48u32, 3270532660315384929i64)?;
            ops::i64_store(vm, 0, l404, 56u32, 8030604369593581911i64)?;
            ops::i64_store(vm, 0, l404, 64u32, 7152886227910357607i64)?;
            ops::i64_store(vm, 0, l404, 72u32, 4912915058108477728i64)?;
            ops::i32_store8(vm, 0, l404, 80u32, 99i32)?;
            ops::i32_store8(vm, 0, l404, 81u32, 32i32)?;
            ops::i32_store8(vm, 0, l404, 82u32, 49i32)?;
            ops::i32_store8(vm, 0, l404, 83u32, 57i32)?;
            ops::i32_store8(vm, 0, l404, 84u32, 50i32)?;
            ops::i32_store8(vm, 0, l404, 85u32, 56i32)?;
            ops::i32_store8(vm, 0, l404, 86u32, 41i32)?;
            let __t11 = l404;
            return dispatch.tail_step_p_i32_ret_i32(c_map, 4usize, __t11);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 31usize, l1, l289, host)?;
    l405 = s_i32_0;
    s_i32_0 = ops::i32_load8_u(vm, 0, l405, 4u32)?;
    'blk_113: {
        if ops::i32_eqz(s_i32_0) != 0 {
            l406 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l407 = s_i32_0;
            vm.deduct_1(host)?;
            ops::i32_store(vm, 0, l407, 0u32, ops::i32_add(l407, 16i32))?;
            ops::i32_store(vm, 0, l407, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l407, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l407, 12u32, 1i32)?;
            l408 = l407;
            s_i32_0 = ops::i32_load(vm, 0, l405, 8u32)?;
            l409 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l410 = s_i32_0;
            ops::i32_store(vm, 0, l410, 0u32, l406)?;
            ops::i32_store(vm, 0, l410, 4u32, l408)?;
            ops::i32_store(vm, 0, l410, 8u32, l409)?;
            l411 = l410;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l411));
        } else {
        }
    }
    l412 = 0i32;
    s_i32_0 = ops::i32_load(vm, 0, l405, 8u32)?;
    l413 = s_i32_0;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l414 = s_i32_0;
    ops::i32_store(vm, 0, l414, 0u32, ops::i32_add(l414, 16i32))?;
    ops::i32_store(vm, 0, l414, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l414, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l414, 12u32, 1i32)?;
    l415 = l414;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
    l416 = s_i32_0;
    ops::i32_store(vm, 0, l416, 0u32, l412)?;
    ops::i32_store(vm, 0, l416, 4u32, l413)?;
    ops::i32_store(vm, 0, l416, 8u32, l415)?;
    l417 = l416;
    return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l417));
    }

    #[inline(never)]
    pub fn f_f5831a29d2f0(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_f5831a29d2f0_step(vm, dispatch, g_map, c_map, p0, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_ab09ab8e028e(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i64 = 0i64;
    let mut l9: i64 = 0i64;
    let mut l10: i32 = 0i32;
    let mut l11: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, ops::i64_add(ops::i64_extend_i32_u(s_i32_0), 4i64), host)?;
    l1 = s_i32_0;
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
                s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l6, host)?;
                l7 = s_i32_0;
                'blk_4: {
                    if ops::i32_eq(l7, 255i32) != 0 {
                        s_i32_0 = 1i32;
                    } else {
                        'blk_5: {
                            if ops::i32_eq(l7, 203i32) != 0 {
                                s_i32_0 = 1i32;
                            } else {
                                s_i32_0 = ops::i32_eq(l7, 204i32);
                            }
                        }
                    }
                }
                'blk_6: {
                    if s_i32_0 != 0 {
                        l8 = 1114367i64;
                        l9 = 0i64;
                        s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                        l10 = s_i32_1;
                        ops::i64_store(vm, 0, l10, 0u32, l8)?;
                        ops::i64_store(vm, 0, l10, 8u32, l9)?;
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l1, l10, host)?;
                    } else {
                    }
                }
                dispatch.call_p_i32_i32_ret_void(vm, c_map, 4usize, l1, l6, host)?;
            }
            l5 = ops::i32_add(l5, 1i32);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l1, host)?;
    l11 = s_i32_0;
    return Ok(l11);
    }

    #[inline(never)]
    pub fn f_5da9459ad39f(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i64 = 0i64;
    let mut l3: i64 = 0i64;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i64 = 0i64;
    let mut l7: i64 = 0i64;
    let mut l8: i32 = 0i32;
    let mut l9: i32 = 0i32;
    let mut l10: i64 = 0i64;
    let mut l11: i64 = 0i64;
    let mut l12: i32 = 0i32;
    let mut l13: i32 = 0i32;
    let mut l14: i32 = 0i32;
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
    let mut l43: i64 = 0i64;
    let mut l44: i64 = 0i64;
    let mut l45: i32 = 0i32;
    let mut l46: i64 = 0i64;
    let mut l47: i64 = 0i64;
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
    let mut l62: i64 = 0i64;
    let mut l63: i32 = 0i32;
    let mut l64: i64 = 0i64;
    let mut l65: i64 = 0i64;
    let mut l66: i32 = 0i32;
    let mut l67: i64 = 0i64;
    let mut l68: i64 = 0i64;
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
    let mut l80: i64 = 0i64;
    let mut l81: i32 = 0i32;
    let mut l82: i64 = 0i64;
    let mut l83: i64 = 0i64;
    let mut l84: i32 = 0i32;
    let mut l85: i64 = 0i64;
    let mut l86: i64 = 0i64;
    let mut l87: i32 = 0i32;
    let mut l88: i64 = 0i64;
    let mut l89: i64 = 0i64;
    let mut l90: i32 = 0i32;
    let mut l91: i64 = 0i64;
    let mut l92: i64 = 0i64;
    let mut l93: i32 = 0i32;
    let mut l94: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l0, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
    l1 = s_i32_0;
    s_i32_0 = ops::i32_load(vm, 0, l1, 4u32)?;
    'blk_1: {
        if ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64) != 0 {
            l2 = 1116039i64;
            l3 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l4 = s_i32_0;
            ops::i64_store(vm, 0, l4, 0u32, l2)?;
            ops::i64_store(vm, 0, l4, 8u32, l3)?;
            l5 = l4;
            l6 = 1114760i64;
            l7 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l8 = s_i32_0;
            ops::i64_store(vm, 0, l8, 0u32, l6)?;
            ops::i64_store(vm, 0, l8, 8u32, l7)?;
            l9 = l8;
            l10 = 1116040i64;
            l11 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l12 = s_i32_0;
            ops::i64_store(vm, 0, l12, 0u32, l10)?;
            ops::i64_store(vm, 0, l12, 8u32, l11)?;
            l13 = l12;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 28i32, host)?;
            l14 = s_i32_0;
            ops::i32_store(vm, 0, l14, 0u32, ops::i32_add(l14, 16i32))?;
            ops::i32_store(vm, 0, l14, 4u32, 3i32)?;
            ops::i32_store(vm, 0, l14, 8u32, 3i32)?;
            ops::i32_store(vm, 0, l14, 12u32, 1i32)?;
            ops::i32_store(vm, 0, l14, 16u32, l5)?;
            ops::i32_store(vm, 0, l14, 20u32, l9)?;
            ops::i32_store(vm, 0, l14, 24u32, l13)?;
            l15 = l14;
            return Ok(l15);
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 4usize, 96i64, host)?;
    l16 = s_i32_0;
    l17 = 1116039i64;
    l18 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l19 = s_i32_1;
    ops::i64_store(vm, 0, l19, 0u32, l17)?;
    ops::i64_store(vm, 0, l19, 8u32, l18)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l16, l19, host)?;
    l20 = 1114671i64;
    l21 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l22 = s_i32_1;
    ops::i64_store(vm, 0, l22, 0u32, l20)?;
    ops::i64_store(vm, 0, l22, 8u32, l21)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l16, l22, host)?;
    l23 = 1114376i64;
    l24 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l25 = s_i32_1;
    ops::i64_store(vm, 0, l25, 0u32, l23)?;
    ops::i64_store(vm, 0, l25, 8u32, l24)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l16, l25, host)?;
    l26 = 1114387i64;
    l27 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l28 = s_i32_1;
    ops::i64_store(vm, 0, l28, 0u32, l26)?;
    ops::i64_store(vm, 0, l28, 8u32, l27)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l16, l28, host)?;
    l29 = 1114626i64;
    l30 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l31 = s_i32_1;
    ops::i64_store(vm, 0, l31, 0u32, l29)?;
    ops::i64_store(vm, 0, l31, 8u32, l30)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l16, l31, host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 25i32, host)?;
    l32 = s_i32_1;
    ops::i32_store(vm, 0, l32, 0u32, ops::i32_add(l32, 16i32))?;
    ops::i32_store(vm, 0, l32, 4u32, 9i32)?;
    ops::i32_store(vm, 0, l32, 8u32, 9i32)?;
    ops::i32_store(vm, 0, l32, 12u32, 1i32)?;
    ops::i64_store(vm, 0, l32, 16u32, 8462087105527701343i64)?;
    ops::i32_store8(vm, 0, l32, 24u32, 116i32)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l32, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l16, s_i32_1, host)?;
    l33 = 1114424i64;
    l34 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l35 = s_i32_1;
    ops::i64_store(vm, 0, l35, 0u32, l33)?;
    ops::i64_store(vm, 0, l35, 8u32, l34)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l16, l35, host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l1, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l16, s_i32_1, host)?;
    l36 = 1114627i64;
    l37 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l38 = s_i32_1;
    ops::i64_store(vm, 0, l38, 0u32, l36)?;
    ops::i64_store(vm, 0, l38, 8u32, l37)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l16, l38, host)?;
    l39 = 1114626i64;
    l40 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l41 = s_i32_1;
    ops::i64_store(vm, 0, l41, 0u32, l39)?;
    ops::i64_store(vm, 0, l41, 8u32, l40)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l16, l41, host)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 20i32, host)?;
    l42 = s_i32_1;
    vm.deduct_1(host)?;
    ops::i32_store(vm, 0, l42, 0u32, ops::i32_add(l42, 16i32))?;
    ops::i32_store(vm, 0, l42, 4u32, 4i32)?;
    ops::i32_store(vm, 0, l42, 8u32, 4i32)?;
    ops::i32_store(vm, 0, l42, 12u32, 1i32)?;
    ops::i32_store8(vm, 0, l42, 16u32, 115i32)?;
    ops::i32_store8(vm, 0, l42, 17u32, 116i32)?;
    ops::i32_store8(vm, 0, l42, 18u32, 101i32)?;
    ops::i32_store8(vm, 0, l42, 19u32, 112i32)?;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 6usize, l42, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l16, s_i32_1, host)?;
    l43 = 1114424i64;
    l44 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l45 = s_i32_1;
    ops::i64_store(vm, 0, l45, 0u32, l43)?;
    ops::i64_store(vm, 0, l45, 8u32, l44)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l16, l45, host)?;
    l46 = 1114372i64;
    l47 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l48 = s_i32_1;
    ops::i64_store(vm, 0, l48, 0u32, l46)?;
    ops::i64_store(vm, 0, l48, 8u32, l47)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l16, l48, host)?;
    l49 = 1114374i64;
    l50 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l51 = s_i32_1;
    ops::i64_store(vm, 0, l51, 0u32, l49)?;
    ops::i64_store(vm, 0, l51, 8u32, l50)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l16, l51, host)?;
    l52 = 1114392i64;
    l53 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l54 = s_i32_1;
    ops::i64_store(vm, 0, l54, 0u32, l52)?;
    ops::i64_store(vm, 0, l54, 8u32, l53)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l16, l54, host)?;
    l55 = 2228432i64;
    l56 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l57 = s_i32_1;
    ops::i64_store(vm, 0, l57, 0u32, l55)?;
    ops::i64_store(vm, 0, l57, 8u32, l56)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l16, l57, host)?;
    l58 = 1114375i64;
    l59 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l60 = s_i32_1;
    ops::i64_store(vm, 0, l60, 0u32, l58)?;
    ops::i64_store(vm, 0, l60, 8u32, l59)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l16, l60, host)?;
    l61 = 1114824i64;
    l62 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l63 = s_i32_1;
    ops::i64_store(vm, 0, l63, 0u32, l61)?;
    ops::i64_store(vm, 0, l63, 8u32, l62)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l16, l63, host)?;
    s_i32_1 = dispatch.call_p_i64_ret_i32(vm, c_map, 9usize, 8i64, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l16, s_i32_1, host)?;
    l64 = 1114824i64;
    l65 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l66 = s_i32_1;
    ops::i64_store(vm, 0, l66, 0u32, l64)?;
    ops::i64_store(vm, 0, l66, 8u32, l65)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l16, l66, host)?;
    s_i32_1 = dispatch.call_p_i64_ret_i32(vm, c_map, 9usize, 32i64, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l16, s_i32_1, host)?;
    l67 = 1114813i64;
    l68 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l69 = s_i32_1;
    ops::i64_store(vm, 0, l69, 0u32, l67)?;
    ops::i64_store(vm, 0, l69, 8u32, l68)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l16, l69, host)?;
    s_i32_1 = dispatch.call_p_i64_ret_i32(vm, c_map, 9usize, 0i64, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l16, s_i32_1, host)?;
    s_i32_1 = dispatch.call_p_i64_ret_i32(vm, c_map, 9usize, 2i64, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l16, s_i32_1, host)?;
    s_i32_1 = dispatch.call_p_i64_ret_i32(vm, c_map, 9usize, 0i64, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l16, s_i32_1, host)?;
    l70 = 1114824i64;
    l71 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l72 = s_i32_1;
    ops::i64_store(vm, 0, l72, 0u32, l70)?;
    ops::i64_store(vm, 0, l72, 8u32, l71)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l16, l72, host)?;
    s_i32_1 = dispatch.call_p_i64_ret_i32(vm, c_map, 9usize, 12i64, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l16, s_i32_1, host)?;
    l73 = 1114824i64;
    l74 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l75 = s_i32_1;
    ops::i64_store(vm, 0, l75, 0u32, l73)?;
    ops::i64_store(vm, 0, l75, 8u32, l74)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l16, l75, host)?;
    s_i32_1 = ops::i32_load(vm, 0, l1, 4u32)?;
    s_i32_1 = dispatch.call_p_i64_ret_i32(vm, c_map, 9usize, ops::i64_extend_i32_u(s_i32_1), host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l16, s_i32_1, host)?;
    l76 = 1114813i64;
    l77 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l78 = s_i32_1;
    ops::i64_store(vm, 0, l78, 0u32, l76)?;
    ops::i64_store(vm, 0, l78, 8u32, l77)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l16, l78, host)?;
    s_i32_1 = dispatch.call_p_i64_ret_i32(vm, c_map, 9usize, 0i64, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l16, s_i32_1, host)?;
    s_i32_1 = dispatch.call_p_i64_ret_i32(vm, c_map, 9usize, 2i64, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l16, s_i32_1, host)?;
    vm.deduct_1(host)?;
    s_i32_1 = dispatch.call_p_i64_ret_i32(vm, c_map, 9usize, 0i64, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l16, s_i32_1, host)?;
    l79 = 1114824i64;
    l80 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l81 = s_i32_1;
    ops::i64_store(vm, 0, l81, 0u32, l79)?;
    ops::i64_store(vm, 0, l81, 8u32, l80)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l16, l81, host)?;
    s_i32_1 = dispatch.call_p_i64_ret_i32(vm, c_map, 9usize, 0i64, host)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l16, s_i32_1, host)?;
    l82 = 1114373i64;
    l83 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l84 = s_i32_1;
    ops::i64_store(vm, 0, l84, 0u32, l82)?;
    ops::i64_store(vm, 0, l84, 8u32, l83)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l16, l84, host)?;
    l85 = 1114627i64;
    l86 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l87 = s_i32_1;
    ops::i64_store(vm, 0, l87, 0u32, l85)?;
    ops::i64_store(vm, 0, l87, 8u32, l86)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l16, l87, host)?;
    l88 = 1114672i64;
    l89 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l90 = s_i32_1;
    ops::i64_store(vm, 0, l90, 0u32, l88)?;
    ops::i64_store(vm, 0, l90, 8u32, l89)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l16, l90, host)?;
    l91 = 1116040i64;
    l92 = 0i64;
    s_i32_1 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l93 = s_i32_1;
    ops::i64_store(vm, 0, l93, 0u32, l91)?;
    ops::i64_store(vm, 0, l93, 8u32, l92)?;
    dispatch.call_p_i32_i32_ret_void(vm, c_map, 5usize, l16, l93, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 10usize, l16, host)?;
    l94 = s_i32_0;
    return Ok(l94);
    }

    #[inline(never)]
    pub fn f_3d13ec515b6a(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = 0i32;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, l0, host)?;
    l1 = s_i32_0;
    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
    'blk_1: {
        if ops::i32_eq(l1, s_i32_1) != 0 {
            l2 = 0i32;
            return Ok(l2);
        } else {
        }
    }
    'blk_2: {
        if ops::i32_ge_u(l1, 2192i32) != 0 {
            s_i32_0 = ops::i32_le_u(l1, 2242i32);
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_3: {
        if s_i32_0 != 0 {
            l3 = ops::i32_ne(l1, 2215i32);
            return Ok(l3);
        } else {
        }
    }
    'blk_4: {
        if ops::i32_ge_u(l1, 2448i32) != 0 {
            s_i32_0 = ops::i32_le_u(l1, 2585i32);
        } else {
            s_i32_0 = 0i32;
        }
    }
    'blk_5: {
        if s_i32_0 != 0 {
            l4 = 1i32;
            return Ok(l4);
        } else {
        }
    }
    'blk_6: {
        if ops::i32_ge_u(l1, 2609i32) != 0 {
            s_i32_0 = ops::i32_le_u(l1, 2679i32);
        } else {
            s_i32_0 = 0i32;
        }
    }
    l5 = s_i32_0;
    return Ok(l5);
    }

    #[inline(never)]
    pub fn f_9cbf2fde2971_step(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<ctb_wasm_substitutes_dispatch::TailStep_i32, WasmTrap> {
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
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 1usize, l1, l2, host)?;
    'blk_1: {
        if s_i32_0 != 0 {
            l3 = l0;
            l4 = 1i32;
            l5 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l6 = s_i32_0;
            ops::i32_store(vm, 0, l6, 0u32, ops::i32_add(l6, 16i32))?;
            ops::i32_store(vm, 0, l6, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l6, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l6, 12u32, 1i32)?;
            l7 = l6;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l8 = s_i32_0;
            ops::i32_store(vm, 0, l8, 0u32, l3)?;
            ops::i32_store8(vm, 0, l8, 4u32, l4)?;
            ops::i32_store8(vm, 0, l8, 5u32, l5)?;
            ops::i32_store(vm, 0, l8, 8u32, l7)?;
            l9 = l8;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l9));
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 4usize, s_i32_0, s_i32_1, host)?;
    'blk_2: {
        if s_i32_0 != 0 {
            l10 = l0;
            l11 = 1i32;
            l12 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l13 = s_i32_0;
            ops::i32_store(vm, 0, l13, 0u32, ops::i32_add(l13, 16i32))?;
            ops::i32_store(vm, 0, l13, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l13, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l13, 12u32, 1i32)?;
            l14 = l13;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l15 = s_i32_0;
            ops::i32_store(vm, 0, l15, 0u32, l10)?;
            ops::i32_store8(vm, 0, l15, 4u32, l11)?;
            ops::i32_store8(vm, 0, l15, 5u32, l12)?;
            ops::i32_store(vm, 0, l15, 8u32, l14)?;
            l16 = l15;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l16));
        } else {
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l1, host)?;
    s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
    'blk_3: {
        if ops::i32_ne(s_i32_0, s_i32_1) != 0 {
            l17 = l0;
            l18 = 1i32;
            l19 = 0i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
            l20 = s_i32_0;
            ops::i32_store(vm, 0, l20, 0u32, ops::i32_add(l20, 16i32))?;
            ops::i32_store(vm, 0, l20, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l20, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l20, 12u32, 1i32)?;
            l21 = l20;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 12i32, host)?;
            l22 = s_i32_0;
            ops::i32_store(vm, 0, l22, 0u32, l17)?;
            ops::i32_store8(vm, 0, l22, 4u32, l18)?;
            ops::i32_store8(vm, 0, l22, 5u32, l19)?;
            ops::i32_store(vm, 0, l22, 8u32, l21)?;
            l23 = l22;
            return Ok(ctb_wasm_substitutes_dispatch::TailStep_i32::Done(l23));
        } else {
        }
    }
    let __t0 = l0;
    let __t1 = l1;
    let __t2 = l2;
    return dispatch.tail_step_p_i32_i32_i32_ret_i32(c_map, 6usize, __t0, __t1, __t2);
    }

    #[inline(never)]
    pub fn f_9cbf2fde2971(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, p2: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
        let step = Self::f_9cbf2fde2971_step(vm, dispatch, g_map, c_map, p0, p1, p2, host)?;
        dispatch.trampoline_i32(vm, step, host)
    }

    #[inline(never)]
    pub fn f_413c0a0d9362(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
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
    let mut l13: i64 = 0i64;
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
    let mut l41: i64 = 0i64;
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
    let mut l57: i64 = 0i64;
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
    let mut l79: i64 = 0i64;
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
    let mut l94: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_1: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    let mut s_i32_3: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l2 = ops::i64_extend_i32_u(s_i32_0);
    'blk_1: {
        if ops::i64_ge_u(l1, l2) != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_2 = vm.get_mapped_i32(g_map, 0usize)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 1usize, l0, l1, s_i32_2, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
            s_i32_0 = ops::i32_ne(s_i32_0, 270i32);
        }
    }
    'blk_2: {
        if s_i32_0 != 0 {
            l3 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l4 = s_i32_0;
            ops::i32_store(vm, 0, l4, 0u32, ops::i32_add(l4, 16i32))?;
            ops::i32_store(vm, 0, l4, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l4, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l4, 12u32, 1i32)?;
            l5 = l4;
            l6 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l7 = s_i32_0;
            ops::i32_store(vm, 0, l7, 0u32, l5)?;
            ops::i64_store(vm, 0, l7, 8u32, l6)?;
            l8 = l7;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 52i32, host)?;
            l9 = s_i32_0;
            ops::i32_store(vm, 0, l9, 0u32, ops::i32_add(l9, 16i32))?;
            ops::i32_store(vm, 0, l9, 4u32, 36i32)?;
            ops::i32_store(vm, 0, l9, 8u32, 36i32)?;
            ops::i32_store(vm, 0, l9, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l9, 16u32, 7234316346693023813i64)?;
            ops::i64_store(vm, 0, l9, 24u32, 2319414496527074336i64)?;
            ops::i64_store(vm, 0, l9, 32u32, 2334956330917654639i64)?;
            ops::i64_store(vm, 0, l9, 40u32, 7379557481919572315i64)?;
            ops::i32_store8(vm, 0, l9, 48u32, 105i32)?;
            ops::i32_store8(vm, 0, l9, 49u32, 101i32)?;
            ops::i32_store8(vm, 0, l9, 50u32, 114i32)?;
            ops::i32_store8(vm, 0, l9, 51u32, 93i32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l9, host)?;
            l10 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l11 = s_i32_0;
            ops::i32_store(vm, 0, l11, 0u32, l3)?;
            ops::i32_store(vm, 0, l11, 4u32, l8)?;
            ops::i32_store(vm, 0, l11, 8u32, l10)?;
            l12 = l11;
            return Ok(l12);
        } else {
        }
    }
    l13 = ops::i64_add(l1, 1i64);
    'blk_3: {
        if ops::i64_ge_u(l13, l2) != 0 {
            l14 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l15 = s_i32_0;
            ops::i32_store(vm, 0, l15, 0u32, ops::i32_add(l15, 16i32))?;
            ops::i32_store(vm, 0, l15, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l15, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l15, 12u32, 1i32)?;
            l16 = l15;
            l17 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            l18 = s_i32_0;
            ops::i32_store(vm, 0, l18, 0u32, l16)?;
            ops::i64_store(vm, 0, l18, 8u32, l17)?;
            l19 = l18;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 52i32, host)?;
            l20 = s_i32_0;
            ops::i32_store(vm, 0, l20, 0u32, ops::i32_add(l20, 16i32))?;
            ops::i32_store(vm, 0, l20, 4u32, 36i32)?;
            ops::i32_store(vm, 0, l20, 8u32, 36i32)?;
            ops::i32_store(vm, 0, l20, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l20, 16u32, 7234315298837589589i64)?;
            ops::i64_store(vm, 0, l20, 24u32, 3328220813058065440i64)?;
            ops::i64_store(vm, 0, l20, 32u32, 2319695971503785006i64)?;
            ops::i64_store(vm, 0, l20, 40u32, 7379557481919572315i64)?;
            ops::i32_store8(vm, 0, l20, 48u32, 105i32)?;
            ops::i32_store8(vm, 0, l20, 49u32, 101i32)?;
            ops::i32_store8(vm, 0, l20, 50u32, 114i32)?;
            ops::i32_store8(vm, 0, l20, 51u32, 93i32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l20, host)?;
            l21 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l22 = s_i32_0;
            ops::i32_store(vm, 0, l22, 0u32, l14)?;
            ops::i32_store(vm, 0, l22, 4u32, l19)?;
            ops::i32_store(vm, 0, l22, 8u32, l21)?;
            l23 = l22;
            return Ok(l23);
        } else {
        }
    }
    s_i32_2 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 1usize, l0, l13, s_i32_2, host)?;
    l24 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l24, host)?;
    'blk_4: {
        if ops::i32_eq(s_i32_0, 262i32) != 0 {
            l25 = 1i64;
            l13 = ops::i64_add(l13, 1i64);
            'blk_5: {
                'blk_6: loop {
                    vm.deduct_1(host)?;
                    'blk_7: {
                        if ops::i64_lt_u(l13, l2) != 0 {
                            s_i32_0 = ops::i64_gt_u(l25, 0i64);
                        } else {
                            s_i32_0 = 0i32;
                        }
                    }
                    if ops::i32_eqz(s_i32_0) != 0 {
                        break 'blk_5;
                    }
                    s_i32_2 = vm.get_mapped_i32(g_map, 0usize)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 1usize, l0, l13, s_i32_2, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, s_i32_0, host)?;
                    l26 = s_i32_0;
                    'blk_8: {
                        if ops::i32_eq(l26, 255i32) != 0 {
                            l13 = ops::i64_add(l13, 2i64);
                        } else {
                            'blk_9: {
                                if ops::i32_eq(l26, 262i32) != 0 {
                                    l25 = ops::i64_add(l25, 1i64);
                                } else {
                                    'blk_10: {
                                        if ops::i32_eq(l26, 263i32) != 0 {
                                            l25 = ops::i64_sub(l25, 1i64);
                                        } else {
                                        }
                                    }
                                }
                            }
                            l13 = ops::i64_add(l13, 1i64);
                        }
                    }
                    continue 'blk_6;
                    break 'blk_6;
                }
            }
            'blk_11: {
                if ops::i64_gt_u(l25, 0i64) != 0 {
                    l27 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l28 = s_i32_0;
                    ops::i32_store(vm, 0, l28, 0u32, ops::i32_add(l28, 16i32))?;
                    ops::i32_store(vm, 0, l28, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l28, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l28, 12u32, 1i32)?;
                    l29 = l28;
                    vm.deduct_1(host)?;
                    l30 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                    l31 = s_i32_0;
                    ops::i32_store(vm, 0, l31, 0u32, l29)?;
                    ops::i64_store(vm, 0, l31, 8u32, l30)?;
                    l32 = l31;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 71i32, host)?;
                    l33 = s_i32_0;
                    ops::i32_store(vm, 0, l33, 0u32, ops::i32_add(l33, 16i32))?;
                    ops::i32_store(vm, 0, l33, 4u32, 55i32)?;
                    ops::i32_store(vm, 0, l33, 8u32, 55i32)?;
                    ops::i32_store(vm, 0, l33, 12u32, 1i32)?;
                    ops::i64_store(vm, 0, l33, 16u32, 7234315298837589589i64)?;
                    ops::i64_store(vm, 0, l33, 24u32, 3328782663499858976i64)?;
                    ops::i64_store(vm, 0, l33, 32u32, 2320257821945578542i64)?;
                    ops::i64_store(vm, 0, l33, 40u32, 7018130082676898164i64)?;
                    ops::i64_store(vm, 0, l33, 48u32, 7598538394099148132i64)?;
                    ops::i64_store(vm, 0, l33, 56u32, 7954874720483042660i64)?;
                    ops::i32_store8(vm, 0, l33, 64u32, 116i32)?;
                    ops::i32_store8(vm, 0, l33, 65u32, 105i32)?;
                    ops::i32_store8(vm, 0, l33, 66u32, 102i32)?;
                    ops::i32_store8(vm, 0, l33, 67u32, 105i32)?;
                    ops::i32_store8(vm, 0, l33, 68u32, 101i32)?;
                    ops::i32_store8(vm, 0, l33, 69u32, 114i32)?;
                    ops::i32_store8(vm, 0, l33, 70u32, 93i32)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l33, host)?;
                    l34 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                    l35 = s_i32_0;
                    ops::i32_store(vm, 0, l35, 0u32, l27)?;
                    ops::i32_store(vm, 0, l35, 4u32, l32)?;
                    ops::i32_store(vm, 0, l35, 8u32, l34)?;
                    l36 = l35;
                    return Ok(l36);
                } else {
                }
            }
        } else {
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 5usize, l24, host)?;
            s_i32_1 = vm.get_mapped_i32(g_map, 1usize)?;
            'blk_12: {
                if ops::i32_ne(s_i32_0, s_i32_1) != 0 {
                    l13 = ops::i64_add(l13, 1i64);
                } else {
                }
            }
        }
    }
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 6usize, 16i64, host)?;
    l37 = s_i32_0;
    l38 = 0i32;
    'blk_13: {
        'blk_14: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_lt_u(l13, l2)) != 0 {
                break 'blk_13;
            }
            s_i32_2 = vm.get_mapped_i32(g_map, 0usize)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 1usize, l0, l13, s_i32_2, host)?;
            l39 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l39, host)?;
            l40 = s_i32_0;
            'blk_15: {
                if ops::i32_eq(l40, 271i32) != 0 {
                    l13 = ops::i64_add(l13, 1i64);
                    l38 = 1i32;
                    break 'blk_13;
                } else {
                }
            }
            'blk_16: {
                if ops::i32_eq(l40, 2239i32) != 0 {
                    l41 = ops::i64_add(l13, 1i64);
                    'blk_17: {
                        if ops::i64_ge_u(l41, l2) != 0 {
                            l42 = 1i32;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l43 = s_i32_0;
                            ops::i32_store(vm, 0, l43, 0u32, ops::i32_add(l43, 16i32))?;
                            ops::i32_store(vm, 0, l43, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l43, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l43, 12u32, 1i32)?;
                            l44 = l43;
                            l45 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                            l46 = s_i32_0;
                            ops::i32_store(vm, 0, l46, 0u32, l44)?;
                            ops::i64_store(vm, 0, l46, 8u32, l45)?;
                            l47 = l46;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 52i32, host)?;
                            l48 = s_i32_0;
                            ops::i32_store(vm, 0, l48, 0u32, ops::i32_add(l48, 16i32))?;
                            ops::i32_store(vm, 0, l48, 4u32, 36i32)?;
                            ops::i32_store(vm, 0, l48, 8u32, 36i32)?;
                            ops::i32_store(vm, 0, l48, 12u32, 1i32)?;
                            ops::i64_store(vm, 0, l48, 16u32, 7453010347657421124i64)?;
                            ops::i64_store(vm, 0, l48, 24u32, 4121693274847265824i64)?;
                            ops::i64_store(vm, 0, l48, 32u32, 2334382385932429600i64)?;
                            ops::i64_store(vm, 0, l48, 40u32, 7379557481919572315i64)?;
                            ops::i32_store8(vm, 0, l48, 48u32, 105i32)?;
                            ops::i32_store8(vm, 0, l48, 49u32, 101i32)?;
                            ops::i32_store8(vm, 0, l48, 50u32, 114i32)?;
                            ops::i32_store8(vm, 0, l48, 51u32, 93i32)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l48, host)?;
                            l49 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                            l50 = s_i32_0;
                            ops::i32_store(vm, 0, l50, 0u32, l42)?;
                            ops::i32_store(vm, 0, l50, 4u32, l47)?;
                            ops::i32_store(vm, 0, l50, 8u32, l49)?;
                            l51 = l50;
                            return Ok(l51);
                        } else {
                        }
                    }
                    s_i32_2 = vm.get_mapped_i32(g_map, 0usize)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 1usize, l0, l41, s_i32_2, host)?;
                    l52 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, l52, host)?;
                    'blk_18: {
                        if ops::i32_eq(s_i32_0, 255i32) != 0 {
                            l53 = ops::i64_add(l13, 2i64);
                            'blk_19: {
                                if ops::i64_ge_u(l53, l2) != 0 {
                                    l54 = 1i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l55 = s_i32_0;
                                    ops::i32_store(vm, 0, l55, 0u32, ops::i32_add(l55, 16i32))?;
                                    ops::i32_store(vm, 0, l55, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l55, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l55, 12u32, 1i32)?;
                                    l56 = l55;
                                    l57 = 0i64;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l58 = s_i32_0;
                                    ops::i32_store(vm, 0, l58, 0u32, l56)?;
                                    ops::i64_store(vm, 0, l58, 8u32, l57)?;
                                    l59 = l58;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 65i32, host)?;
                                    l60 = s_i32_0;
                                    ops::i32_store(vm, 0, l60, 0u32, ops::i32_add(l60, 16i32))?;
                                    ops::i32_store(vm, 0, l60, 4u32, 49i32)?;
                                    ops::i32_store(vm, 0, l60, 8u32, 49i32)?;
                                    ops::i32_store(vm, 0, l60, 12u32, 1i32)?;
                                    ops::i64_store(vm, 0, l60, 16u32, 7453010347657421124i64)?;
                                    ops::i64_store(vm, 0, l60, 24u32, 2320819672387372064i64)?;
                                    ops::i64_store(vm, 0, l60, 32u32, 7152877783871678049i64)?;
                                    ops::i64_store(vm, 0, l60, 40u32, 7955925646770844192i64)?;
                                    ops::i64_store(vm, 0, l60, 48u32, 7235414471045572979i64)?;
                                    ops::i64_store(vm, 0, l60, 56u32, 8243110581548379749i64)?;
                                    ops::i32_store8(vm, 0, l60, 64u32, 93i32)?;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l60, host)?;
                                    l61 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                                    l62 = s_i32_0;
                                    ops::i32_store(vm, 0, l62, 0u32, l54)?;
                                    ops::i32_store(vm, 0, l62, 4u32, l59)?;
                                    ops::i32_store(vm, 0, l62, 8u32, l61)?;
                                    l63 = l62;
                                    return Ok(l63);
                                } else {
                                }
                            }
                            s_i32_3 = vm.get_mapped_i32(g_map, 0usize)?;
                            s_i32_1 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 1usize, l0, l53, s_i32_3, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l37, s_i32_1, host)?;
                            l13 = ops::i64_add(l53, 1i64);
                        } else {
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l37, l52, host)?;
                            l13 = ops::i64_add(l41, 1i64);
                        }
                    }
                } else {
                    'blk_20: {
                        if ops::i32_eq(l40, 255i32) != 0 {
                            l64 = ops::i64_add(l13, 1i64);
                            'blk_21: {
                                if ops::i64_ge_u(l64, l2) != 0 {
                                    l65 = 1i32;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l66 = s_i32_0;
                                    ops::i32_store(vm, 0, l66, 0u32, ops::i32_add(l66, 16i32))?;
                                    ops::i32_store(vm, 0, l66, 4u32, 0i32)?;
                                    ops::i32_store(vm, 0, l66, 8u32, 0i32)?;
                                    ops::i32_store(vm, 0, l66, 12u32, 1i32)?;
                                    l67 = l66;
                                    l68 = 0i64;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
                                    l69 = s_i32_0;
                                    ops::i32_store(vm, 0, l69, 0u32, l67)?;
                                    ops::i64_store(vm, 0, l69, 8u32, l68)?;
                                    l70 = l69;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 51i32, host)?;
                                    l71 = s_i32_0;
                                    ops::i32_store(vm, 0, l71, 0u32, ops::i32_add(l71, 16i32))?;
                                    ops::i32_store(vm, 0, l71, 4u32, 35i32)?;
                                    ops::i32_store(vm, 0, l71, 8u32, 35i32)?;
                                    ops::i32_store(vm, 0, l71, 12u32, 1i32)?;
                                    ops::i64_store(vm, 0, l71, 16u32, 7453010347657421124i64)?;
                                    ops::i64_store(vm, 0, l71, 24u32, 2320819672387372064i64)?;
                                    ops::i64_store(vm, 0, l71, 32u32, 6566359738646490729i64)?;
                                    ops::i64_store(vm, 0, l71, 40u32, 7594873770396181609i64)?;
                                    ops::i32_store8(vm, 0, l71, 48u32, 101i32)?;
                                    ops::i32_store8(vm, 0, l71, 49u32, 114i32)?;
                                    ops::i32_store8(vm, 0, l71, 50u32, 93i32)?;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l71, host)?;
                                    l72 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
                                    l73 = s_i32_0;
                                    ops::i32_store(vm, 0, l73, 0u32, l65)?;
                                    ops::i32_store(vm, 0, l73, 4u32, l70)?;
                                    ops::i32_store(vm, 0, l73, 8u32, l72)?;
                                    l74 = l73;
                                    return Ok(l74);
                                } else {
                                }
                            }
                            s_i32_3 = vm.get_mapped_i32(g_map, 0usize)?;
                            s_i32_1 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 1usize, l0, l64, s_i32_3, host)?;
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l37, s_i32_1, host)?;
                            l13 = ops::i64_add(l64, 1i64);
                        } else {
                            dispatch.call_p_i32_i32_ret_void(vm, c_map, 7usize, l37, l39, host)?;
                            l13 = ops::i64_add(l13, 1i64);
                        }
                    }
                }
            }
            continue 'blk_14;
            break 'blk_14;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 8usize, l37, host)?;
    l75 = s_i32_0;
    'blk_22: {
        if ops::i32_eqz(l38) != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = ops::i32_load(vm, 0, l75, 4u32)?;
            s_i32_0 = ops::i64_eq(ops::i64_extend_i32_u(s_i32_0), 0i64);
        }
    }
    'blk_23: {
        if s_i32_0 != 0 {
            l76 = 1i32;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
            vm.deduct_1(host)?;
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
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 62i32, host)?;
            l82 = s_i32_0;
            ops::i32_store(vm, 0, l82, 0u32, ops::i32_add(l82, 16i32))?;
            ops::i32_store(vm, 0, l82, 4u32, 46i32)?;
            ops::i32_store(vm, 0, l82, 8u32, 46i32)?;
            ops::i32_store(vm, 0, l82, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l82, 16u32, 7308623593077498189i64)?;
            ops::i64_store(vm, 0, l82, 24u32, 8101242494742634596i64)?;
            ops::i64_store(vm, 0, l82, 32u32, 3977277031638399348i64)?;
            ops::i64_store(vm, 0, l82, 40u32, 3977277031639297584i64)?;
            ops::i64_store(vm, 0, l82, 48u32, 8389754637776527409i64)?;
            ops::i32_store8(vm, 0, l82, 56u32, 105i32)?;
            ops::i32_store8(vm, 0, l82, 57u32, 102i32)?;
            ops::i32_store8(vm, 0, l82, 58u32, 105i32)?;
            ops::i32_store8(vm, 0, l82, 59u32, 101i32)?;
            ops::i32_store8(vm, 0, l82, 60u32, 114i32)?;
            ops::i32_store8(vm, 0, l82, 61u32, 93i32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l82, host)?;
            l83 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
            l84 = s_i32_0;
            ops::i32_store(vm, 0, l84, 0u32, l76)?;
            ops::i32_store(vm, 0, l84, 4u32, l81)?;
            ops::i32_store(vm, 0, l84, 8u32, l83)?;
            l85 = l84;
            return Ok(l85);
        } else {
        }
    }
    l86 = 0i32;
    l87 = l75;
    vm.deduct_1(host)?;
    l88 = l13;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l89 = s_i32_0;
    ops::i32_store(vm, 0, l89, 0u32, l87)?;
    ops::i64_store(vm, 0, l89, 8u32, l88)?;
    l90 = l89;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 16i32, host)?;
    l91 = s_i32_0;
    ops::i32_store(vm, 0, l91, 0u32, ops::i32_add(l91, 16i32))?;
    ops::i32_store(vm, 0, l91, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l91, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l91, 12u32, 1i32)?;
    l92 = l91;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, 12i32, host)?;
    l93 = s_i32_0;
    ops::i32_store(vm, 0, l93, 0u32, l86)?;
    ops::i32_store(vm, 0, l93, 4u32, l90)?;
    ops::i32_store(vm, 0, l93, 8u32, l92)?;
    l94 = l93;
    return Ok(l94);
    }

    #[inline(never)]
    pub fn f_7734a6f3d3fe(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i32, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i32 = p1;
    let mut l2: i64 = 0i64;
    let mut l3: i32 = 0i32;
    let mut l4: i64 = 0i64;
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
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l2 = ops::i64_extend_i32_u(s_i32_0);
    'blk_1: {
        'blk_2: loop {
            vm.deduct_1(host)?;
            if ops::i32_eqz(ops::i64_gt_u(l2, 0i64)) != 0 {
                break 'blk_1;
            }
            l2 = ops::i64_sub(l2, 1i64);
            l3 = l0;
            l4 = l2;
            s_i32_1 = ops::i32_load(vm, 0, l3, 4u32)?;
            'blk_3: {
                if ops::i64_lt_u(l4, ops::i64_extend_i32_u(s_i32_1)) != 0 {
                    l5 = 1i32;
                    s_i32_0 = dispatch.call_p_i32_i64_ret_i32(vm, c_map, 1usize, l3, l4, host)?;
                    l6 = s_i32_0;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                    l7 = s_i32_0;
                    ops::i32_store8(vm, 0, l7, 0u32, l5)?;
                    ops::i32_store(vm, 0, l7, 4u32, l6)?;
                    s_i32_0 = l7;
                } else {
                    l8 = 0i32;
                    l9 = 0i64;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l10 = s_i32_0;
                    ops::i32_store(vm, 0, l10, 0u32, ops::i32_add(l10, 16i32))?;
                    ops::i32_store(vm, 0, l10, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l10, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l10, 12u32, 1i32)?;
                    l11 = l10;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l12 = s_i32_0;
                    ops::i32_store(vm, 0, l12, 0u32, ops::i32_add(l12, 16i32))?;
                    ops::i32_store(vm, 0, l12, 4u32, 0i32)?;
                    ops::i32_store(vm, 0, l12, 8u32, 0i32)?;
                    ops::i32_store(vm, 0, l12, 12u32, 1i32)?;
                    l13 = l12;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
                    l14 = s_i32_0;
                    ops::i64_store(vm, 0, l14, 0u32, l9)?;
                    ops::i32_store(vm, 0, l14, 8u32, l11)?;
                    ops::i32_store(vm, 0, l14, 12u32, l13)?;
                    l15 = l14;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                    l16 = s_i32_0;
                    ops::i32_store8(vm, 0, l16, 0u32, l8)?;
                    ops::i32_store(vm, 0, l16, 4u32, l15)?;
                    s_i32_0 = l16;
                }
            }
            l17 = s_i32_0;
            s_i32_0 = ops::i32_load8_u(vm, 0, l17, 0u32)?;
            'blk_4: {
                if s_i32_0 != 0 {
                    s_i32_0 = ops::i32_load(vm, 0, l17, 4u32)?;
                    l18 = s_i32_0;
                    s_i32_0 = ops::i32_load(vm, 0, l18, 8u32)?;
                    s_i32_0 = dispatch.call_p_i32_i32_ret_i32(vm, c_map, 3usize, s_i32_0, l1, host)?;
                    'blk_5: {
                        if s_i32_0 != 0 {
                            l19 = 1i32;
                            s_i32_0 = ops::i32_load(vm, 0, l18, 12u32)?;
                            l20 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
                            l21 = s_i32_0;
                            ops::i32_store8(vm, 0, l21, 0u32, l19)?;
                            ops::i32_store(vm, 0, l21, 4u32, l20)?;
                            l22 = l21;
                            return Ok(l22);
                        } else {
                        }
                    }
                } else {
                }
            }
            continue 'blk_2;
            break 'blk_2;
        }
    }
    l23 = 0i32;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 16i32, host)?;
    l24 = s_i32_0;
    ops::i32_store(vm, 0, l24, 0u32, ops::i32_add(l24, 16i32))?;
    ops::i32_store(vm, 0, l24, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l24, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l24, 12u32, 1i32)?;
    l25 = l24;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 2usize, 8i32, host)?;
    l26 = s_i32_0;
    ops::i32_store8(vm, 0, l26, 0u32, l23)?;
    ops::i32_store(vm, 0, l26, 4u32, l25)?;
    l27 = l26;
    return Ok(l27);
    }

    #[inline(never)]
    pub fn f_10080e617c5e(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i32 = 0i32;
    let mut l3: i32 = 0i32;
    let mut l4: i32 = 0i32;
    let mut l5: i32 = 0i32;
    let mut l6: i32 = 0i32;
    let mut l7: i32 = 0i32;
    let mut l8: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i64_0: i64 = 0i64;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    s_i32_0 = dispatch.call_p_i64_ret_i32(vm, c_map, 1usize, ops::i64_extend_i32_u(s_i32_0), host)?;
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
                s_i64_0 = ops::i64_load(vm, 0, l7, 0u32)?;
                'blk_4: {
                    if ops::i64_le_u(s_i64_0, l1) != 0 {
                        dispatch.call_p_i32_i32_ret_void(vm, c_map, 2usize, l2, l7, host)?;
                    } else {
                    }
                }
            }
            l6 = ops::i32_add(l6, 1i32);
            continue 'blk_2;
            break 'blk_2;
        }
    }
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l2, host)?;
    l8 = s_i32_0;
    return Ok(l8);
    }

    #[inline(never)]
    pub fn f_c6a762959ff0(vm: &mut SubstituteVm, dispatch: &'static ctb_wasm_substitutes_dispatch::ModuleDispatch, g_map: &'static [usize], c_map: &'static [usize], p0: i32, p1: i64, host: &mut dyn WasmSubstituteHost) -> std::result::Result<i32, WasmTrap> {
    let mut l0: i32 = p0;
    let mut l1: i64 = p1;
    let mut l2: i64 = 0i64;
    let mut l3: i32 = 0i32;
    let mut l4: i64 = 0i64;
    let mut l5: i64 = 0i64;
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
    let mut l19: i64 = 0i64;
    let mut l20: i32 = 0i32;
    let mut l21: i32 = 0i32;
    let mut l22: i64 = 0i64;
    let mut l23: i32 = 0i32;
    let mut l24: i32 = 0i32;
    let mut l25: i32 = 0i32;
    let mut l26: i32 = 0i32;
    let mut l27: i32 = 0i32;
    let mut l28: i32 = 0i32;
    let mut l29: i64 = 0i64;
    let mut l30: i32 = 0i32;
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
    let mut l43: i64 = 0i64;
    let mut l44: i64 = 0i64;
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
    let mut l56: i32 = 0i32;
    let mut l57: i64 = 0i64;
    let mut l58: i64 = 0i64;
    let mut l59: i32 = 0i32;
    let mut l60: i32 = 0i32;
    let mut l61: i64 = 0i64;
    let mut l62: i32 = 0i32;
    let mut l63: i32 = 0i32;
    let mut l64: i32 = 0i32;
    let mut l65: i32 = 0i32;
    let mut l66: i32 = 0i32;
    let mut l67: i32 = 0i32;
    let mut l68: i64 = 0i64;
    let mut l69: i64 = 0i64;
    let mut l70: i32 = 0i32;
    let mut l71: i64 = 0i64;
    let mut l72: i32 = 0i32;
    let mut l73: i64 = 0i64;
    let mut l74: i64 = 0i64;
    let mut l75: i32 = 0i32;
    let mut l76: i32 = 0i32;
    let mut l77: i64 = 0i64;
    let mut l78: i32 = 0i32;
    let mut l79: i32 = 0i32;
    let mut l80: i32 = 0i32;
    let mut l81: i32 = 0i32;
    let mut l82: i32 = 0i32;
    let mut l83: i32 = 0i32;
    let mut l84: i32 = 0i32;
    let mut l85: i64 = 0i64;
    let mut l86: i64 = 0i64;
    let mut l87: i32 = 0i32;
    let mut l88: i32 = 0i32;
    let mut l89: i64 = 0i64;
    let mut l90: i32 = 0i32;
    let mut l91: i32 = 0i32;
    let mut l92: i32 = 0i32;
    let mut l93: i32 = 0i32;
    let mut l94: i32 = 0i32;
    let mut l95: i32 = 0i32;
    let mut l96: i64 = 0i64;
    let mut l97: i32 = 0i32;
    let mut l98: i32 = 0i32;
    let mut l99: i32 = 0i32;
    let mut l100: i64 = 0i64;
    let mut l101: i64 = 0i64;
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
    let mut l113: i64 = 0i64;
    let mut l114: i32 = 0i32;
    let mut l115: i32 = 0i32;
    let mut l116: i64 = 0i64;
    let mut l117: i32 = 0i32;
    let mut l118: i32 = 0i32;
    let mut l119: i32 = 0i32;
    let mut l120: i32 = 0i32;
    let mut l121: i32 = 0i32;
    let mut l122: i32 = 0i32;
    let mut l123: i32 = 0i32;
    let mut l124: i64 = 0i64;
    let mut l125: i64 = 0i64;
    let mut l126: i32 = 0i32;
    let mut l127: i32 = 0i32;
    let mut l128: i64 = 0i64;
    let mut l129: i32 = 0i32;
    let mut l130: i32 = 0i32;
    let mut l131: i32 = 0i32;
    let mut l132: i32 = 0i32;
    let mut l133: i32 = 0i32;
    let mut l134: i32 = 0i32;
    let mut s_i32_0: i32 = 0i32;
    let mut s_i32_2: i32 = 0i32;
    vm.deduct_1(host)?;
    dispatch.call_p_unit_ret_void(vm, c_map, 0usize, host)?;
    s_i32_0 = ops::i32_load(vm, 0, l0, 4u32)?;
    l2 = ops::i64_extend_i32_u(s_i32_0);
    'blk_1: {
        if ops::i64_ge_u(l1, l2) != 0 {
            l3 = 1i32;
            l4 = 0i64;
            l5 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l6 = s_i32_0;
            ops::i64_store(vm, 0, l6, 0u32, l4)?;
            ops::i64_store(vm, 0, l6, 8u32, l5)?;
            l7 = l6;
            l8 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l9 = s_i32_0;
            ops::i32_store(vm, 0, l9, 0u32, l7)?;
            ops::i64_store(vm, 0, l9, 8u32, l8)?;
            l10 = l9;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l11 = s_i32_0;
            ops::i32_store(vm, 0, l11, 0u32, ops::i32_add(l11, 16i32))?;
            ops::i32_store(vm, 0, l11, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l11, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l11, 12u32, 1i32)?;
            l12 = l11;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
            l13 = s_i32_0;
            ops::i32_store(vm, 0, l13, 0u32, l3)?;
            ops::i32_store(vm, 0, l13, 4u32, l10)?;
            ops::i32_store(vm, 0, l13, 8u32, l12)?;
            l14 = l13;
            return Ok(l14);
        } else {
        }
    }
    s_i32_2 = vm.get_mapped_i32(g_map, 0usize)?;
    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l1, s_i32_2, host)?;
    l15 = s_i32_0;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, l15, host)?;
    l16 = s_i32_0;
    'blk_2: {
        if ops::i32_eq(l16, 517i32) != 0 {
            s_i32_0 = 1i32;
        } else {
            s_i32_0 = ops::i32_eq(l16, 518i32);
        }
    }
    'blk_3: {
        if s_i32_0 != 0 {
            l17 = 0i32;
            l18 = 0i64;
            l19 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l20 = s_i32_0;
            ops::i64_store(vm, 0, l20, 0u32, l18)?;
            ops::i64_store(vm, 0, l20, 8u32, l19)?;
            l21 = l20;
            l22 = ops::i64_add(l1, 1i64);
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l23 = s_i32_0;
            ops::i32_store(vm, 0, l23, 0u32, l21)?;
            ops::i64_store(vm, 0, l23, 8u32, l22)?;
            l24 = l23;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l25 = s_i32_0;
            ops::i32_store(vm, 0, l25, 0u32, ops::i32_add(l25, 16i32))?;
            ops::i32_store(vm, 0, l25, 4u32, 0i32)?;
            ops::i32_store(vm, 0, l25, 8u32, 0i32)?;
            ops::i32_store(vm, 0, l25, 12u32, 1i32)?;
            l26 = l25;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
            l27 = s_i32_0;
            ops::i32_store(vm, 0, l27, 0u32, l17)?;
            ops::i32_store(vm, 0, l27, 4u32, l24)?;
            ops::i32_store(vm, 0, l27, 8u32, l26)?;
            l28 = l27;
            return Ok(l28);
        } else {
        }
    }
    'blk_4: {
        if ops::i32_eq(l16, 203i32) != 0 {
            l29 = ops::i64_add(l1, 1i64);
            'blk_5: {
                'blk_6: loop {
                    vm.deduct_1(host)?;
                    if ops::i32_eqz(ops::i64_lt_u(l29, l2)) != 0 {
                        break 'blk_5;
                    }
                    s_i32_2 = vm.get_mapped_i32(g_map, 0usize)?;
                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l29, s_i32_2, host)?;
                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                    'blk_7: {
                        if ops::i32_eq(s_i32_0, 204i32) != 0 {
                            l30 = 0i32;
                            l31 = 0i64;
                            l32 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l33 = s_i32_0;
                            ops::i64_store(vm, 0, l33, 0u32, l31)?;
                            ops::i64_store(vm, 0, l33, 8u32, l32)?;
                            l34 = l33;
                            l35 = ops::i64_add(l29, 1i64);
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l36 = s_i32_0;
                            ops::i32_store(vm, 0, l36, 0u32, l34)?;
                            ops::i64_store(vm, 0, l36, 8u32, l35)?;
                            l37 = l36;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l38 = s_i32_0;
                            ops::i32_store(vm, 0, l38, 0u32, ops::i32_add(l38, 16i32))?;
                            ops::i32_store(vm, 0, l38, 4u32, 0i32)?;
                            ops::i32_store(vm, 0, l38, 8u32, 0i32)?;
                            ops::i32_store(vm, 0, l38, 12u32, 1i32)?;
                            l39 = l38;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                            l40 = s_i32_0;
                            ops::i32_store(vm, 0, l40, 0u32, l30)?;
                            ops::i32_store(vm, 0, l40, 4u32, l37)?;
                            ops::i32_store(vm, 0, l40, 8u32, l39)?;
                            l41 = l40;
                            return Ok(l41);
                        } else {
                        }
                    }
                    l29 = ops::i64_add(l29, 1i64);
                    continue 'blk_6;
                    break 'blk_6;
                }
            }
            l42 = 2i32;
            l43 = 0i64;
            l44 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l45 = s_i32_0;
            ops::i64_store(vm, 0, l45, 0u32, l43)?;
            ops::i64_store(vm, 0, l45, 8u32, l44)?;
            l46 = l45;
            l47 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l48 = s_i32_0;
            ops::i32_store(vm, 0, l48, 0u32, l46)?;
            ops::i64_store(vm, 0, l48, 8u32, l47)?;
            l49 = l48;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 57i32, host)?;
            l50 = s_i32_0;
            ops::i32_store(vm, 0, l50, 0u32, ops::i32_add(l50, 16i32))?;
            ops::i32_store(vm, 0, l50, 4u32, 41i32)?;
            ops::i32_store(vm, 0, l50, 8u32, 41i32)?;
            ops::i32_store(vm, 0, l50, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l50, 16u32, 7234315298837589589i64)?;
            ops::i64_store(vm, 0, l50, 24u32, 3329057541406802976i64)?;
            ops::i64_store(vm, 0, l50, 32u32, 2320532699852522542i64)?;
            ops::i64_store(vm, 0, l50, 40u32, 7214900135215393122i64)?;
            ops::i64_store(vm, 0, l50, 48u32, 7881706605830567009i64)?;
            ops::i32_store8(vm, 0, l50, 56u32, 101i32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l50, host)?;
            l51 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
            l52 = s_i32_0;
            ops::i32_store(vm, 0, l52, 0u32, l42)?;
            ops::i32_store(vm, 0, l52, 4u32, l49)?;
            ops::i32_store(vm, 0, l52, 8u32, l51)?;
            l53 = l52;
            return Ok(l53);
        } else {
        }
    }
    l54 = 0i32;
    l55 = 0i32;
    vm.deduct_1(host)?;
    'blk_8: {
        if ops::i32_eq(l16, 260i32) != 0 {
            l54 = 260i32;
            l55 = 261i32;
        } else {
            'blk_9: {
                if ops::i32_eq(l16, 6i32) != 0 {
                    l54 = 6i32;
                    l55 = 7i32;
                } else {
                    'blk_10: {
                        if ops::i32_eq(l16, 310i32) != 0 {
                            l54 = 310i32;
                            l55 = 311i32;
                        } else {
                            'blk_11: {
                                if ops::i32_eq(l16, 559i32) != 0 {
                                    l54 = 559i32;
                                    l55 = 560i32;
                                } else {
                                    'blk_12: {
                                        if ops::i32_eq(l16, 2215i32) != 0 {
                                            l54 = 2215i32;
                                            l55 = 2216i32;
                                        } else {
                                            'blk_13: {
                                                if ops::i32_eq(l16, 511i32) != 0 {
                                                    l54 = 511i32;
                                                    l55 = 512i32;
                                                } else {
                                                    'blk_14: {
                                                        if ops::i32_eq(l16, 390i32) != 0 {
                                                            l54 = 390i32;
                                                            l55 = 391i32;
                                                        } else {
                                                            'blk_15: {
                                                                if ops::i32_eq(l16, 393i32) != 0 {
                                                                    l54 = 393i32;
                                                                    l55 = 394i32;
                                                                } else {
                                                                    'blk_16: {
                                                                        if ops::i32_eq(l16, 395i32) != 0 {
                                                                            l54 = 395i32;
                                                                            l55 = 396i32;
                                                                        } else {
                                                                            l56 = 1i32;
                                                                            l57 = 0i64;
                                                                            l58 = 0i64;
                                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                                            l59 = s_i32_0;
                                                                            ops::i64_store(vm, 0, l59, 0u32, l57)?;
                                                                            ops::i64_store(vm, 0, l59, 8u32, l58)?;
                                                                            l60 = l59;
                                                                            l61 = 0i64;
                                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                                            l62 = s_i32_0;
                                                                            ops::i32_store(vm, 0, l62, 0u32, l60)?;
                                                                            ops::i64_store(vm, 0, l62, 8u32, l61)?;
                                                                            l63 = l62;
                                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                                                            l64 = s_i32_0;
                                                                            ops::i32_store(vm, 0, l64, 0u32, ops::i32_add(l64, 16i32))?;
                                                                            ops::i32_store(vm, 0, l64, 4u32, 0i32)?;
                                                                            ops::i32_store(vm, 0, l64, 8u32, 0i32)?;
                                                                            ops::i32_store(vm, 0, l64, 12u32, 1i32)?;
                                                                            l65 = l64;
                                                                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                                                                            l66 = s_i32_0;
                                                                            ops::i32_store(vm, 0, l66, 0u32, l56)?;
                                                                            ops::i32_store(vm, 0, l66, 4u32, l63)?;
                                                                            ops::i32_store(vm, 0, l66, 8u32, l65)?;
                                                                            l67 = l66;
                                                                            return Ok(l67);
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
    l68 = 1i64;
    l69 = ops::i64_add(l1, 1i64);
    'blk_17: {
        'blk_18: loop {
            vm.deduct_1(host)?;
            'blk_19: {
                if ops::i64_lt_u(l69, l2) != 0 {
                    s_i32_0 = ops::i64_gt_u(l68, 0i64);
                } else {
                    s_i32_0 = 0i32;
                }
            }
            if ops::i32_eqz(s_i32_0) != 0 {
                break 'blk_17;
            }
            s_i32_2 = vm.get_mapped_i32(g_map, 0usize)?;
            s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l69, s_i32_2, host)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
            l70 = s_i32_0;
            'blk_20: {
                if ops::i32_eq(l70, 255i32) != 0 {
                    s_i32_0 = 1i32;
                } else {
                    s_i32_0 = ops::i32_eq(l70, 2239i32);
                }
            }
            'blk_21: {
                if s_i32_0 != 0 {
                    l71 = ops::i64_add(l69, 1i64);
                    'blk_22: {
                        if ops::i32_eq(l70, 2239i32) != 0 {
                            'blk_23: {
                                if ops::i64_lt_u(l71, l2) != 0 {
                                    s_i32_2 = vm.get_mapped_i32(g_map, 0usize)?;
                                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l71, s_i32_2, host)?;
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
                    'blk_24: {
                        if s_i32_0 != 0 {
                            l69 = ops::i64_add(l69, 3i64);
                        } else {
                            l69 = ops::i64_add(l69, 2i64);
                        }
                    }
                    'blk_25: {
                        if ops::i64_gt_u(l69, l2) != 0 {
                            l72 = 2i32;
                            l73 = 0i64;
                            l74 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l75 = s_i32_0;
                            ops::i64_store(vm, 0, l75, 0u32, l73)?;
                            ops::i64_store(vm, 0, l75, 8u32, l74)?;
                            l76 = l75;
                            l77 = 0i64;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                            l78 = s_i32_0;
                            ops::i32_store(vm, 0, l78, 0u32, l76)?;
                            ops::i64_store(vm, 0, l78, 8u32, l77)?;
                            l79 = l78;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 51i32, host)?;
                            l80 = s_i32_0;
                            ops::i32_store(vm, 0, l80, 0u32, ops::i32_add(l80, 16i32))?;
                            ops::i32_store(vm, 0, l80, 4u32, 35i32)?;
                            ops::i32_store(vm, 0, l80, 8u32, 35i32)?;
                            ops::i32_store(vm, 0, l80, 12u32, 1i32)?;
                            ops::i64_store(vm, 0, l80, 16u32, 7453010347657421124i64)?;
                            ops::i64_store(vm, 0, l80, 24u32, 2334395545444115744i64)?;
                            ops::i64_store(vm, 0, l80, 32u32, 7358993273063698025i64)?;
                            ops::i64_store(vm, 0, l80, 40u32, 7022836284501352818i64)?;
                            ops::i32_store8(vm, 0, l80, 48u32, 108i32)?;
                            ops::i32_store8(vm, 0, l80, 49u32, 117i32)?;
                            ops::i32_store8(vm, 0, l80, 50u32, 101i32)?;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l80, host)?;
                            l81 = s_i32_0;
                            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                            l82 = s_i32_0;
                            ops::i32_store(vm, 0, l82, 0u32, l72)?;
                            ops::i32_store(vm, 0, l82, 4u32, l79)?;
                            ops::i32_store(vm, 0, l82, 8u32, l81)?;
                            l83 = l82;
                            return Ok(l83);
                        } else {
                        }
                    }
                } else {
                    'blk_26: {
                        if ops::i32_eq(l70, 260i32) != 0 {
                            'blk_27: {
                                if ops::i32_eq(l54, 260i32) != 0 {
                                    l84 = 2i32;
                                    l85 = 0i64;
                                    l86 = 0i64;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                    l87 = s_i32_0;
                                    ops::i64_store(vm, 0, l87, 0u32, l85)?;
                                    ops::i64_store(vm, 0, l87, 8u32, l86)?;
                                    l88 = l87;
                                    l89 = 0i64;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                    l90 = s_i32_0;
                                    ops::i32_store(vm, 0, l90, 0u32, l88)?;
                                    ops::i64_store(vm, 0, l90, 8u32, l89)?;
                                    l91 = l90;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 53i32, host)?;
                                    l92 = s_i32_0;
                                    ops::i32_store(vm, 0, l92, 0u32, ops::i32_add(l92, 16i32))?;
                                    ops::i32_store(vm, 0, l92, 4u32, 37i32)?;
                                    ops::i32_store(vm, 0, l92, 8u32, 37i32)?;
                                    ops::i32_store(vm, 0, l92, 12u32, 1i32)?;
                                    ops::i64_store(vm, 0, l92, 16u32, 7309449274987998805i64)?;
                                    ops::i64_store(vm, 0, l92, 24u32, 3474019277248667748i64)?;
                                    ops::i64_store(vm, 0, l92, 32u32, 2334382385932429600i64)?;
                                    ops::i64_store(vm, 0, l92, 40u32, 2336349450654738796i64)?;
                                    ops::i32_store8(vm, 0, l92, 48u32, 118i32)?;
                                    ops::i32_store8(vm, 0, l92, 49u32, 97i32)?;
                                    ops::i32_store8(vm, 0, l92, 50u32, 108i32)?;
                                    ops::i32_store8(vm, 0, l92, 51u32, 117i32)?;
                                    ops::i32_store8(vm, 0, l92, 52u32, 101i32)?;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l92, host)?;
                                    l93 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                                    l94 = s_i32_0;
                                    ops::i32_store(vm, 0, l94, 0u32, l84)?;
                                    ops::i32_store(vm, 0, l94, 4u32, l91)?;
                                    ops::i32_store(vm, 0, l94, 8u32, l93)?;
                                    l95 = l94;
                                    return Ok(l95);
                                } else {
                                }
                            }
                            l96 = ops::i64_add(l69, 1i64);
                            l97 = 0i32;
                            'blk_28: {
                                'blk_29: loop {
                                    vm.deduct_1(host)?;
                                    if ops::i32_eqz(ops::i64_lt_u(l96, l2)) != 0 {
                                        break 'blk_28;
                                    }
                                    s_i32_2 = vm.get_mapped_i32(g_map, 0usize)?;
                                    s_i32_0 = dispatch.call_p_i32_i64_i32_ret_i32(vm, c_map, 2usize, l0, l96, s_i32_2, host)?;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 3usize, s_i32_0, host)?;
                                    l98 = s_i32_0;
                                    'blk_30: {
                                        if ops::i32_eq(l98, 255i32) != 0 {
                                            l96 = ops::i64_add(l96, 2i64);
                                        } else {
                                            'blk_31: {
                                                if ops::i32_eq(l98, 261i32) != 0 {
                                                    l96 = ops::i64_add(l96, 1i64);
                                                    l97 = 1i32;
                                                    break 'blk_28;
                                                } else {
                                                    l96 = ops::i64_add(l96, 1i64);
                                                }
                                            }
                                        }
                                    }
                                    continue 'blk_29;
                                    break 'blk_29;
                                }
                            }
                            'blk_32: {
                                if ops::i32_eqz(l97) != 0 {
                                    l99 = 2i32;
                                    l100 = 0i64;
                                    l101 = 0i64;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                    l102 = s_i32_0;
                                    ops::i64_store(vm, 0, l102, 0u32, l100)?;
                                    ops::i64_store(vm, 0, l102, 8u32, l101)?;
                                    l103 = l102;
                                    l104 = 0i64;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
                                    l105 = s_i32_0;
                                    ops::i32_store(vm, 0, l105, 0u32, l103)?;
                                    ops::i64_store(vm, 0, l105, 8u32, l104)?;
                                    l106 = l105;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 54i32, host)?;
                                    l107 = s_i32_0;
                                    ops::i32_store(vm, 0, l107, 0u32, ops::i32_add(l107, 16i32))?;
                                    ops::i32_store(vm, 0, l107, 4u32, 38i32)?;
                                    ops::i32_store(vm, 0, l107, 8u32, 38i32)?;
                                    ops::i32_store(vm, 0, l107, 12u32, 1i32)?;
                                    ops::i64_store(vm, 0, l107, 16u32, 7234315298837589589i64)?;
                                    ops::i64_store(vm, 0, l107, 24u32, 2334102057711398432i64)?;
                                    ops::i64_store(vm, 0, l107, 32u32, 3327650184000725828i64)?;
                                    ops::i64_store(vm, 0, l107, 40u32, 7791281464189936452i64)?;
                                    ops::i32_store8(vm, 0, l107, 48u32, 105i32)?;
                                    ops::i32_store8(vm, 0, l107, 49u32, 116i32)?;
                                    ops::i32_store8(vm, 0, l107, 50u32, 101i32)?;
                                    ops::i32_store8(vm, 0, l107, 51u32, 114i32)?;
                                    ops::i32_store8(vm, 0, l107, 52u32, 97i32)?;
                                    ops::i32_store8(vm, 0, l107, 53u32, 108i32)?;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l107, host)?;
                                    l108 = s_i32_0;
                                    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
                                    l109 = s_i32_0;
                                    ops::i32_store(vm, 0, l109, 0u32, l99)?;
                                    ops::i32_store(vm, 0, l109, 4u32, l106)?;
                                    ops::i32_store(vm, 0, l109, 8u32, l108)?;
                                    l110 = l109;
                                    return Ok(l110);
                                } else {
                                }
                            }
                            l69 = l96;
                        } else {
                            'blk_33: {
                                if ops::i32_eq(l70, l54) != 0 {
                                    l68 = ops::i64_add(l68, 1i64);
                                } else {
                                    'blk_34: {
                                        if ops::i32_eq(l70, l55) != 0 {
                                            l68 = ops::i64_sub(l68, 1i64);
                                        } else {
                                        }
                                    }
                                }
                            }
                            l69 = ops::i64_add(l69, 1i64);
                        }
                    }
                }
            }
            continue 'blk_18;
            break 'blk_18;
        }
    }
    'blk_35: {
        if ops::i64_gt_u(l68, 0i64) != 0 {
            l111 = 2i32;
            l112 = 0i64;
            l113 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l114 = s_i32_0;
            ops::i64_store(vm, 0, l114, 0u32, l112)?;
            ops::i64_store(vm, 0, l114, 8u32, l113)?;
            l115 = l114;
            l116 = 0i64;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
            l117 = s_i32_0;
            ops::i32_store(vm, 0, l117, 0u32, l115)?;
            ops::i64_store(vm, 0, l117, 8u32, l116)?;
            l118 = l117;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 47i32, host)?;
            l119 = s_i32_0;
            ops::i32_store(vm, 0, l119, 0u32, ops::i32_add(l119, 16i32))?;
            ops::i32_store(vm, 0, l119, 4u32, 31i32)?;
            ops::i32_store(vm, 0, l119, 8u32, 31i32)?;
            ops::i32_store(vm, 0, l119, 12u32, 1i32)?;
            ops::i64_store(vm, 0, l119, 16u32, 7234315298837589589i64)?;
            ops::i64_store(vm, 0, l119, 24u32, 2334102027345487392i64)?;
            ops::i64_store(vm, 0, l119, 32u32, 8026294581038178678i64)?;
            ops::i32_store8(vm, 0, l119, 40u32, 110i32)?;
            ops::i32_store8(vm, 0, l119, 41u32, 116i32)?;
            ops::i32_store8(vm, 0, l119, 42u32, 97i32)?;
            ops::i32_store8(vm, 0, l119, 43u32, 105i32)?;
            ops::i32_store8(vm, 0, l119, 44u32, 110i32)?;
            ops::i32_store8(vm, 0, l119, 45u32, 101i32)?;
            ops::i32_store8(vm, 0, l119, 46u32, 114i32)?;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 4usize, l119, host)?;
            l120 = s_i32_0;
            s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
            l121 = s_i32_0;
            ops::i32_store(vm, 0, l121, 0u32, l111)?;
            ops::i32_store(vm, 0, l121, 4u32, l118)?;
            ops::i32_store(vm, 0, l121, 8u32, l120)?;
            l122 = l121;
            return Ok(l122);
        } else {
        }
    }
    l123 = 0i32;
    l124 = 0i64;
    l125 = 0i64;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l126 = s_i32_0;
    ops::i64_store(vm, 0, l126, 0u32, l124)?;
    ops::i64_store(vm, 0, l126, 8u32, l125)?;
    l127 = l126;
    l128 = l69;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l129 = s_i32_0;
    ops::i32_store(vm, 0, l129, 0u32, l127)?;
    ops::i64_store(vm, 0, l129, 8u32, l128)?;
    l130 = l129;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 16i32, host)?;
    l131 = s_i32_0;
    ops::i32_store(vm, 0, l131, 0u32, ops::i32_add(l131, 16i32))?;
    ops::i32_store(vm, 0, l131, 4u32, 0i32)?;
    ops::i32_store(vm, 0, l131, 8u32, 0i32)?;
    ops::i32_store(vm, 0, l131, 12u32, 1i32)?;
    l132 = l131;
    vm.deduct_1(host)?;
    s_i32_0 = dispatch.call_p_i32_ret_i32(vm, c_map, 1usize, 12i32, host)?;
    l133 = s_i32_0;
    ops::i32_store(vm, 0, l133, 0u32, l123)?;
    ops::i32_store(vm, 0, l133, 4u32, l130)?;
    ops::i32_store(vm, 0, l133, 8u32, l132)?;
    l134 = l133;
    return Ok(l134);
    }

}
